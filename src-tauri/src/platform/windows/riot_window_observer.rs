use std::io::{self, Write};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use regex::Regex;
use serde_json::{json, Value};

use crate::application::timers::Timers;

pub const COMMANDS: [&str; 2] = ["minimize", "close"];
pub const PANEL_POINT: (f64, f64) = (0.026, 0.5);
pub const FOLLOW_FAILED: &str = "Could not follow the Riot window. Restart Eclipse.";
pub const FOLLOW_RESTARTING: &str = "riot window: the helper stopped, starting it again";
pub const RESTART_DELAYS_MS: [u64; 3] = [2000, 10000, 30000];
pub const HEALTHY_MS: f64 = 60000.0;
pub const STALE_MS: f64 = 3000.0;
pub const STALE_CHECK_MS: u64 = 1000;
pub const KILL_DELAY_MS: u64 = 1000;
const MAX_PARTIAL: usize = 16384;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub corner: Option<i32>,
    pub minimized: bool,
    pub dimmed: bool,
    pub form_hidden: bool,
}

fn integer(value: &Value) -> Option<i64> {
    value.as_i64().or_else(|| value.as_f64().filter(|number| number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_991.0).map(|number| number as i64))
}

fn flag(value: &Value, key: &str) -> Option<bool> {
    match value.get(key) {
        None => Some(false),
        Some(Value::Bool(true)) => Some(true),
        Some(_) => None,
    }
}

fn numeric_id(text: &str) -> bool {
    static ID: OnceLock<Regex> = OnceLock::new();
    ID.get_or_init(|| Regex::new(r"^\d{1,20}$").unwrap()).is_match(text)
}

pub fn valid_target(value: &Value) -> Option<Target> {
    let id = value.get("id")?.as_str().filter(|id| numeric_id(id))?;
    let mut numbers = [0i32; 4];
    for (slot, key) in numbers.iter_mut().zip(["x", "y", "width", "height"]) {
        let number = integer(value.get(key)?).filter(|number| number.abs() <= 100_000)?;
        *slot = number as i32;
    }
    let [x, y, width, height] = numbers;
    if width < 320 || height < 240 {
        return None;
    }
    let corner = match value.get("corner") {
        None => None,
        Some(corner) => Some(integer(corner).filter(|corner| (0..=64).contains(corner))? as i32),
    };
    Some(Target { id: id.to_string(), x, y, width, height, corner, minimized: flag(value, "minimized")?, dimmed: flag(value, "dimmed")?, form_hidden: flag(value, "formHidden")? })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadLine;

pub fn read_line(line: &[u8]) -> Result<Option<Target>, BadLine> {
    let data: Value = serde_json::from_slice(line).map_err(|_| BadLine)?;
    match data.get("target") {
        Some(Value::Null) => Ok(None),
        Some(target) => valid_target(target).map(Some).ok_or(BadLine),
        None => Err(BadLine),
    }
}

pub fn request_line(owner_pid: u32, client_path: &str, overlay_window: Option<&str>) -> String {
    let overlay = overlay_window.filter(|handle| numeric_id(handle));
    format!("{}\n", json!({ "ownerPid": owner_pid, "clientPath": client_path, "overlayWindow": overlay, "follow": overlay.is_some() }))
}

pub type Output = Arc<dyn Fn(Option<&[u8]>) + Send + Sync>;

pub struct ObserverChild {
    pub input: Box<dyn Write + Send>,
    pub kill: Box<dyn FnOnce() + Send>,
}

pub trait ObserverSpawn: Send + Sync {
    fn spawn(&self, output: Output) -> io::Result<ObserverChild>;
}

pub struct ObserverHooks {
    pub on_state: Box<dyn Fn(Option<Target>) + Send + Sync>,
    pub on_error: Box<dyn Fn(&str) + Send + Sync>,
    pub log: Box<dyn Fn(&str) + Send + Sync>,
    pub now: Box<dyn Fn() -> f64 + Send + Sync>,
}

#[derive(Default)]
struct State {
    disposed: bool,
    started: bool,
    request: Option<(String, Option<String>)>,
    generation: u64,
    broken: bool,
    attempts: usize,
    launched: f64,
    input: Option<Box<dyn Write + Send>>,
    kill: Option<Box<dyn FnOnce() + Send>>,
    partial: Vec<u8>,
    last: f64,
    timer: Option<u64>,
    restart: Option<u64>,
}

struct Inner {
    spawner: Arc<dyn ObserverSpawn>,
    owner_pid: u32,
    timers: Arc<dyn Timers>,
    hooks: ObserverHooks,
    state: Mutex<State>,
}

enum Event {
    State(Option<Target>),
    Failed,
}

impl Inner {
    fn emit(self: &Arc<Self>, events: Vec<Event>) {
        for event in events {
            match event {
                Event::State(target) => (self.hooks.on_state)(target),
                Event::Failed => {
                    self.fail();
                    return;
                }
            }
        }
    }

    fn fail(self: &Arc<Self>) {
        let (input, kill, retry) = {
            let mut state = self.state.lock().unwrap();
            if state.disposed || state.broken {
                return;
            }
            state.broken = true;
            state.partial.clear();
            if (self.hooks.now)() - state.launched >= HEALTHY_MS {
                state.attempts = 0;
            }
            let delay = RESTART_DELAYS_MS.get(state.attempts).copied();
            state.attempts += 1;
            if let Some(delay) = delay {
                let weak = Arc::downgrade(self);
                state.restart = Some(self.timers.later(delay, Box::new(move || {
                    if let Some(inner) = weak.upgrade() {
                        inner.launch();
                    }
                })));
            }
            (state.input.take(), state.kill.take(), delay.is_some())
        };
        drop(input);
        if let Some(kill) = kill {
            kill();
        }
        (self.hooks.on_state)(None);
        if retry {
            (self.hooks.log)(FOLLOW_RESTARTING);
        } else {
            (self.hooks.on_error)(FOLLOW_FAILED);
        }
    }

    fn launch(self: &Arc<Self>) {
        let (generation, request) = {
            let mut state = self.state.lock().unwrap();
            state.restart = None;
            let Some(request) = state.request.clone().filter(|_| !state.disposed) else {
                return;
            };
            state.generation += 1;
            state.broken = false;
            state.launched = (self.hooks.now)();
            state.partial.clear();
            (state.generation, request)
        };
        let weak: Weak<Inner> = Arc::downgrade(self);
        let output: Output = Arc::new(move |chunk| {
            if let Some(inner) = weak.upgrade() {
                inner.output(generation, chunk);
            }
        });
        match self.spawner.spawn(output) {
            Ok(mut child) => {
                let _ = child.input.write_all(request_line(self.owner_pid, &request.0, request.1.as_deref()).as_bytes());
                let _ = child.input.flush();
                let mut state = self.state.lock().unwrap();
                if state.disposed || state.broken || state.generation != generation {
                    drop(state);
                    drop(child.input);
                    (child.kill)();
                    return;
                }
                state.input = Some(child.input);
                state.kill = Some(child.kill);
            }
            Err(_) => self.fail(),
        }
    }

    fn output(self: &Arc<Self>, generation: u64, chunk: Option<&[u8]>) {
        let mut events = Vec::new();
        {
            let mut state = self.state.lock().unwrap();
            if state.disposed || state.broken || state.generation != generation {
                return;
            }
            match chunk {
                None => events.push(Event::Failed),
                Some(bytes) => {
                    state.partial.extend_from_slice(bytes);
                    if state.partial.len() > MAX_PARTIAL {
                        state.partial.clear();
                        events.push(Event::Failed);
                    } else {
                        while let Some(end) = state.partial.iter().position(|byte| *byte == b'\n') {
                            let mut line: Vec<u8> = state.partial.drain(..=end).collect();
                            line.pop();
                            if line.last() == Some(&b'\r') {
                                line.pop();
                            }
                            match read_line(&line) {
                                Ok(target) => {
                                    state.last = (self.hooks.now)();
                                    events.push(Event::State(target));
                                }
                                Err(BadLine) => {
                                    events.push(Event::Failed);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        self.emit(events);
    }

    fn schedule(self: &Arc<Self>) {
        let weak = Arc::downgrade(self);
        let id = self.timers.later(STALE_CHECK_MS, Box::new(move || {
            if let Some(inner) = weak.upgrade() {
                inner.check_stale();
            }
        }));
        self.state.lock().unwrap().timer = Some(id);
    }

    fn check_stale(self: &Arc<Self>) {
        let stale = {
            let state = self.state.lock().unwrap();
            if state.disposed {
                return;
            }
            (self.hooks.now)() - state.last > STALE_MS
        };
        if stale {
            (self.hooks.on_state)(None);
        }
        self.schedule();
    }
}

pub struct RiotWindowObserver {
    inner: Arc<Inner>,
}

impl RiotWindowObserver {
    pub fn new(spawner: Arc<dyn ObserverSpawn>, owner_pid: u32, timers: Arc<dyn Timers>, hooks: ObserverHooks) -> Self {
        Self { inner: Arc::new(Inner { spawner, owner_pid, timers, hooks, state: Mutex::new(State::default()) }) }
    }

    pub fn start(&self, client_path: &str, overlay_window: Option<&str>) {
        {
            let mut state = self.inner.state.lock().unwrap();
            if state.disposed || state.started {
                return;
            }
            state.started = true;
            state.request = Some((client_path.to_string(), overlay_window.map(str::to_string)));
            state.last = (self.inner.hooks.now)();
        }
        self.inner.launch();
        self.inner.schedule();
    }

    pub fn command(&self, name: &str) -> bool {
        if !COMMANDS.contains(&name) {
            return false;
        }
        let mut state = self.inner.state.lock().unwrap();
        if state.disposed {
            return false;
        }
        let Some(input) = state.input.as_mut() else {
            return false;
        };
        input.write_all(format!("{name}\n").as_bytes()).and_then(|()| input.flush()).is_ok()
    }

    pub fn stop(&self) {
        let (timers, input, kill) = {
            let mut state = self.inner.state.lock().unwrap();
            state.disposed = true;
            (state.timer.take().into_iter().chain(state.restart.take()).collect::<Vec<_>>(), state.input.take(), state.kill.take())
        };
        for id in timers {
            self.inner.timers.cancel(id);
        }
        drop(input);
        if let Some(kill) = kill {
            self.inner.timers.later(KILL_DELAY_MS, kill);
        }
    }
}
