use std::io::{self, Write};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use eclipse::platform::windows::login_form;
use eclipse::platform::windows::observer_thread::{self, NativeObserver};
use eclipse::platform::windows::riot_window_observer::{read_line, BadLine, request_line, valid_target, ObserverChild, ObserverHooks, ObserverSpawn, Output, RiotWindowObserver, Target, FOLLOW_FAILED, FOLLOW_RESTARTING, HEALTHY_MS, KILL_DELAY_MS, PANEL_POINT, RESTART_DELAYS_MS, STALE_CHECK_MS};
use serde_json::{json, Value};

use super::ManualTimers;

#[derive(Clone, Default)]
struct Input(Arc<Mutex<Vec<u8>>>);

impl Write for Input {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Default)]
struct Spawner {
    input: Input,
    output: Mutex<Option<Output>>,
    outputs: Mutex<Vec<Output>>,
    killed: Arc<Mutex<bool>>,
    kills: Arc<Mutex<usize>>,
    fail: bool,
    failures: Mutex<usize>,
}

impl Spawner {
    fn send(&self, text: &str) {
        let output = self.output.lock().unwrap().clone().unwrap();
        output(Some(text.as_bytes()));
    }

    fn close(&self) {
        let output = self.output.lock().unwrap().clone().unwrap();
        output(None);
    }

    fn written(&self) -> String {
        String::from_utf8(self.input.0.lock().unwrap().clone()).unwrap()
    }

    fn spawned(&self) -> usize {
        self.outputs.lock().unwrap().len()
    }

    fn old(&self, index: usize) -> Output {
        self.outputs.lock().unwrap()[index].clone()
    }
}

impl ObserverSpawn for Spawner {
    fn spawn(&self, output: Output) -> io::Result<ObserverChild> {
        let mut failures = self.failures.lock().unwrap();
        if self.fail || *failures > 0 {
            *failures = failures.saturating_sub(1);
            return Err(io::Error::other("synthetic spawn failure"));
        }
        *self.output.lock().unwrap() = Some(output.clone());
        self.outputs.lock().unwrap().push(output);
        let (killed, kills) = (self.killed.clone(), self.kills.clone());
        Ok(ObserverChild {
            input: Box::new(self.input.clone()),
            kill: Box::new(move || {
                *killed.lock().unwrap() = true;
                *kills.lock().unwrap() += 1;
            }),
        })
    }
}

struct Setup {
    observer: RiotWindowObserver,
    spawner: Arc<Spawner>,
    timers: Arc<ManualTimers>,
    states: Arc<Mutex<Vec<Option<Target>>>>,
    errors: Arc<Mutex<Vec<String>>>,
    logs: Arc<Mutex<Vec<String>>>,
    time: Arc<Mutex<f64>>,
}

fn setup(spawner: Spawner) -> Setup {
    let spawner = Arc::new(spawner);
    let timers = ManualTimers::new();
    let states: Arc<Mutex<Vec<Option<Target>>>> = Arc::default();
    let errors: Arc<Mutex<Vec<String>>> = Arc::default();
    let logs: Arc<Mutex<Vec<String>>> = Arc::default();
    let time = Arc::new(Mutex::new(0.0));
    let (seen, failed, logged, clock) = (states.clone(), errors.clone(), logs.clone(), time.clone());
    let hooks = ObserverHooks {
        on_state: Box::new(move |state| seen.lock().unwrap().push(state)),
        on_error: Box::new(move |error| failed.lock().unwrap().push(error.to_string())),
        log: Box::new(move |line| logged.lock().unwrap().push(line.to_string())),
        now: Box::new(move || *clock.lock().unwrap()),
    };
    let observer = RiotWindowObserver::new(spawner.clone(), 77, timers.clone(), hooks);
    Setup { observer, spawner, timers, states, errors, logs, time }
}

fn target(id: &str) -> Target {
    Target { id: id.into(), x: -100, y: 10, width: 1000, height: 800, corner: None, minimized: false, dimmed: false, form_hidden: false }
}

impl Setup {
    fn restart(&self, attempt: usize) {
        self.timers.next(Some(RESTART_DELAYS_MS[attempt]));
    }
}

#[test]
fn the_observer_reads_fragmented_lines_restarts_on_bad_metadata_hides_when_stale_and_ends_its_own_helper() {
    let setup = setup(Spawner::default());
    setup.observer.start("C:/Riot/RiotClientServices.exe", None);
    let message = json!({ "target": { "id": "123", "x": -100, "y": 10, "width": 1000, "height": 800 } }).to_string();
    setup.spawner.send(&message[..10]);
    assert!(setup.states.lock().unwrap().is_empty());
    setup.spawner.send(&format!("{}\r\n", &message[10..]));
    assert_eq!(*setup.states.lock().unwrap(), [Some(target("123"))]);
    setup.spawner.send("{\"target\":{\"width\":-10}}\n");
    assert_eq!(setup.states.lock().unwrap().last().unwrap(), &None);
    assert!(setup.errors.lock().unwrap().is_empty());
    assert_eq!(*setup.logs.lock().unwrap(), [FOLLOW_RESTARTING]);
    assert_eq!(*setup.spawner.kills.lock().unwrap(), 1);
    setup.spawner.send("{\"target\":null}\n");
    assert_eq!(setup.states.lock().unwrap().len(), 2);
    setup.timers.take(|timer| timer.ms == STALE_CHECK_MS);
    setup.restart(0);
    assert_eq!(setup.spawner.spawned(), 2);
    setup.spawner.send("{\"target\":null}\n");
    assert_eq!(setup.states.lock().unwrap().len(), 3);
    setup.observer.start("C:/Riot/RiotClientServices.exe", None);
    assert_eq!(setup.spawner.spawned(), 2);
    let stale = self::setup(Spawner::default());
    stale.observer.start("C:/Riot/RiotClientServices.exe", None);
    stale.spawner.send("{\"target\":null}\n");
    *stale.time.lock().unwrap() = 4000.0;
    stale.timers.next(Some(STALE_CHECK_MS));
    assert_eq!(*stale.states.lock().unwrap(), [None, None]);
    assert!(stale.timers.pending_with(STALE_CHECK_MS));
    stale.observer.stop();
    assert!(!*stale.spawner.killed.lock().unwrap());
    assert_eq!(stale.timers.delays(), [KILL_DELAY_MS]);
    stale.timers.next(Some(KILL_DELAY_MS));
    assert!(*stale.spawner.killed.lock().unwrap());
    stale.spawner.close();
    stale.spawner.send("{\"target\":null}\n");
    assert!(stale.errors.lock().unwrap().is_empty());
    assert_eq!(stale.states.lock().unwrap().len(), 2);
}

#[test]
fn an_error_line_and_the_end_that_follows_count_as_one_failure() {
    let setup = setup(Spawner::default());
    setup.observer.start("C:/Riot/RiotClientServices.exe", None);
    setup.spawner.send("{\"error\":\"observer-unavailable\"}\n");
    setup.spawner.close();
    assert_eq!(*setup.states.lock().unwrap(), [None]);
    assert_eq!(*setup.logs.lock().unwrap(), [FOLLOW_RESTARTING]);
    assert!(setup.errors.lock().unwrap().is_empty());
    assert_eq!(setup.timers.delays(), [STALE_CHECK_MS, RESTART_DELAYS_MS[0]]);
    setup.spawner.send("{\"target\":null}\n");
    assert_eq!(*setup.states.lock().unwrap(), [None]);
}

#[test]
fn a_helper_that_keeps_failing_is_restarted_a_few_times_and_reported_once() {
    for (name, spawner, fail) in [("ended", Spawner::default(), 0), ("flooded", Spawner::default(), 1), ("missing", Spawner { fail: true, ..Spawner::default() }, 2)] {
        let setup = setup(spawner);
        setup.observer.start("C:/Riot/RiotClientServices.exe", None);
        setup.timers.take(|timer| timer.ms == STALE_CHECK_MS);
        for attempt in 0..=RESTART_DELAYS_MS.len() {
            match fail {
                0 => setup.spawner.close(),
                1 => setup.spawner.send(&"x".repeat(20000)),
                _ => {}
            }
            if attempt < RESTART_DELAYS_MS.len() {
                assert!(setup.errors.lock().unwrap().is_empty(), "{name} {attempt}");
                assert_eq!(setup.timers.delays(), [RESTART_DELAYS_MS[attempt]], "{name}");
                setup.restart(attempt);
            }
        }
        assert_eq!(*setup.errors.lock().unwrap(), [FOLLOW_FAILED], "{name}");
        assert_eq!(setup.logs.lock().unwrap().len(), RESTART_DELAYS_MS.len(), "{name}");
        assert_eq!(setup.timers.pending(), 0, "{name}");
        assert!(setup.states.lock().unwrap().iter().all(Option::is_none), "{name}");
        assert!(!setup.observer.command("minimize"), "{name}");
        if fail != 2 {
            setup.spawner.close();
            for index in 0..setup.spawner.spawned() {
                setup.spawner.old(index)(None);
            }
        }
        assert_eq!(setup.errors.lock().unwrap().len(), 1, "{name}");
    }
    for line in ["{\"error\":\"observer-unavailable\"}", "{}", "not json", "{\"target\":{\"id\":\"1\"}}"] {
        assert_eq!(read_line(line.as_bytes()), Err(BadLine), "{line}");
    }
}

#[test]
fn a_restarted_helper_gets_the_same_request_and_follows_again_without_any_notice() {
    let setup = setup(Spawner::default());
    setup.observer.start("C:/Riot/RiotClientServices.exe", Some("4660"));
    setup.timers.take(|timer| timer.ms == STALE_CHECK_MS);
    let request = request_line(77, "C:/Riot/RiotClientServices.exe", Some("4660"));
    setup.spawner.close();
    setup.restart(0);
    assert_eq!(setup.spawner.written(), format!("{request}{request}"));
    let old = setup.spawner.old(0);
    old(Some(b"{\"target\":null}\n"));
    old(None);
    assert_eq!(setup.timers.pending(), 0);
    let message = json!({ "target": { "id": "123", "x": -100, "y": 10, "width": 1000, "height": 800 } }).to_string();
    setup.spawner.send(&format!("{message}\n"));
    assert_eq!(*setup.states.lock().unwrap(), [None, Some(target("123"))]);
    assert!(setup.observer.command("minimize"));
    assert!(setup.errors.lock().unwrap().is_empty());
}

#[test]
fn a_failure_long_after_the_last_restart_starts_a_new_round_of_retries() {
    let setup = setup(Spawner::default());
    setup.observer.start("C:/Riot/RiotClientServices.exe", None);
    setup.timers.take(|timer| timer.ms == STALE_CHECK_MS);
    setup.spawner.close();
    setup.restart(0);
    *setup.time.lock().unwrap() = 1000.0;
    setup.spawner.close();
    setup.restart(1);
    *setup.time.lock().unwrap() = 1000.0 + HEALTHY_MS - 1.0;
    setup.spawner.close();
    assert_eq!(setup.timers.delays(), [RESTART_DELAYS_MS[2]]);
    setup.restart(2);
    *setup.time.lock().unwrap() += HEALTHY_MS;
    setup.spawner.close();
    assert_eq!(setup.timers.delays(), [RESTART_DELAYS_MS[0]]);
    assert!(setup.errors.lock().unwrap().is_empty());
}

#[test]
fn stopping_while_a_restart_waits_cancels_it() {
    let setup = setup(Spawner { failures: Mutex::new(1), ..Spawner::default() });
    setup.observer.start("C:/Riot/RiotClientServices.exe", None);
    assert_eq!(setup.spawner.spawned(), 0);
    assert!(setup.timers.pending_with(RESTART_DELAYS_MS[0]));
    setup.observer.stop();
    assert_eq!(setup.timers.pending(), 0);
    assert_eq!(setup.spawner.spawned(), 0);
    assert!(setup.errors.lock().unwrap().is_empty());
}

#[test]
fn the_helper_gets_only_a_numeric_overlay_handle() {
    let requests: Vec<Value> = [Some("4660"), Some("12; rm"), Some(""), Some("123456789012345678901"), None].into_iter().map(|handle| serde_json::from_str(request_line(77, "C:/Riot/RiotClientServices.exe", handle).trim_end()).unwrap()).collect();
    let handles: Vec<&Value> = requests.iter().map(|request| &request["overlayWindow"]).collect();
    assert_eq!(handles, [&json!("4660"), &Value::Null, &Value::Null, &Value::Null, &Value::Null]);
    assert_eq!(requests[0], json!({ "ownerPid": 77, "clientPath": "C:/Riot/RiotClientServices.exe", "overlayWindow": "4660", "follow": true }));
    let follows: Vec<&Value> = requests.iter().map(|request| &request["follow"]).collect();
    assert_eq!(follows, [&json!(true), &json!(false), &json!(false), &json!(false), &json!(false)]);
    let setup = setup(Spawner::default());
    setup.observer.start("C:/Riot/RiotClientServices.exe", Some("4660"));
    assert_eq!(setup.spawner.written(), request_line(77, "C:/Riot/RiotClientServices.exe", Some("4660")));
    assert!(setup.spawner.written().ends_with('\n'));
}

#[test]
fn the_observer_forwards_only_minimize_and_close_one_line_each_and_only_while_running() {
    let setup = setup(Spawner::default());
    assert!(!setup.observer.command("minimize"));
    setup.observer.start("C:/Riot/RiotClientServices.exe", None);
    let request = setup.spawner.written();
    for name in ["minimize", "close"] {
        assert!(setup.observer.command(name));
    }
    for name in ["quit", "minimize\nclose", "", "Close"] {
        assert!(!setup.observer.command(name));
    }
    assert_eq!(&setup.spawner.written()[request.len()..], "minimize\nclose\n");
    setup.observer.start("C:/Riot/RiotClientServices.exe", None);
    assert_eq!(&setup.spawner.written()[request.len()..], "minimize\nclose\n");
    setup.observer.stop();
    assert!(!setup.observer.command("close"));
    assert_eq!(&setup.spawner.written()[request.len()..], "minimize\nclose\n");
}

#[test]
fn a_target_needs_a_numeric_id_a_real_size_and_explicit_flags() {
    let base = json!({ "id": "123", "x": 10, "y": 20, "width": 1000, "height": 800 });
    let with = |key: &str, value: Value| {
        let mut target = base.clone();
        target[key] = value;
        target
    };
    assert_eq!(valid_target(&base), Some(Target { x: 10, y: 20, ..target("123") }));
    for corner in [0, 8, 12, 64] {
        assert_eq!(valid_target(&with("corner", json!(corner))).unwrap().corner, Some(corner));
    }
    for corner in [json!(-1), json!(65), json!(7.5), json!("8"), Value::Null] {
        assert!(valid_target(&with("corner", corner.clone())).is_none(), "{corner}");
    }
    for key in ["minimized", "dimmed", "formHidden"] {
        assert!(valid_target(&with(key, json!(true))).is_some());
        for value in [json!(false), json!("true"), json!(1), Value::Null, json!({})] {
            assert!(valid_target(&with(key, value.clone())).is_none(), "{key} {value}");
        }
        assert!(valid_target(&json!({ "id": "123", key: true })).is_none());
    }
    let flagged = valid_target(&json!({ "id": "1", "x": 0, "y": 0, "width": 320, "height": 240, "minimized": true, "dimmed": true, "formHidden": true })).unwrap();
    assert!(flagged.minimized && flagged.dimmed && flagged.form_hidden);
    for (key, value) in [("id", json!(123)), ("id", json!("12a")), ("id", json!("123456789012345678901")), ("width", json!(319)), ("height", json!(239)), ("x", json!(100001)), ("y", json!(1.5)), ("x", json!("10"))] {
        assert!(valid_target(&with(key, value.clone())).is_none(), "{key} {value}");
    }
    assert_eq!(valid_target(&with("x", json!(-100000))).unwrap().x, -100000);
}

#[test]
fn the_panel_point_left_uncovered_is_the_one_the_observer_reads_and_the_box_matches_the_login_form() {
    assert_eq!(PANEL_POINT, (0.026, 0.5));
    assert_eq!(observer_thread::PANEL, PANEL_POINT);
    assert_eq!(login_form::PANEL, PANEL_POINT);
    assert_eq!(observer_thread::BOX, login_form::REMEMBER);
    assert_eq!(observer_thread::BOX, (0.0417, 0.5023));
}

#[test]
fn the_observer_self_test_passes_using_only_its_own_off_screen_windows() {
    let mut result = observer_thread::self_test();
    for _ in 1..3 {
        if result.is_ok() {
            break;
        }
        result = observer_thread::self_test();
    }
    assert_eq!(result, Ok(()));
}

#[test]
fn the_native_observer_ends_on_its_own_when_its_input_closes_and_reports_no_riot_window() {
    let missing = std::env::temp_dir().join("eclipse-no-riot").join("RiotClientServices.exe");
    let (sender, received) = mpsc::channel::<Option<Vec<u8>>>();
    let sender = Mutex::new(sender);
    let output: Output = Arc::new(move |chunk| {
        let _ = sender.lock().unwrap().send(chunk.map(<[u8]>::to_vec));
    });
    let mut child = NativeObserver.spawn(output).unwrap();
    child.input.write_all(request_line(std::process::id(), &missing.display().to_string(), None).as_bytes()).unwrap();
    let first = received.recv_timeout(Duration::from_secs(10)).unwrap().unwrap();
    drop(child.input);
    let mut text = String::from_utf8(first).unwrap();
    loop {
        match received.recv_timeout(Duration::from_secs(10)).unwrap() {
            Some(chunk) => text.push_str(&String::from_utf8(chunk).unwrap()),
            None => break,
        }
    }
    assert!(text.lines().count() >= 1);
    assert!(text.lines().all(|line| read_line(line.as_bytes()) == Ok(None)), "{text}");
}

#[test]
fn the_native_observer_refuses_a_bad_request_with_its_one_fixed_error() {
    for request in ["{}
", "{\"ownerPid\":0,\"clientPath\":\"C:/Riot/RiotClientServices.exe\"}
", "{\"ownerPid\":5,\"clientPath\":\"relative.exe\"}
", "{\"ownerPid\":5,\"clientPath\":\"C:/Riot/x.exe\",\"overlayWindow\":\"12a\"}
"] {
        let (sender, received) = mpsc::channel::<Option<Vec<u8>>>();
        let sender = Mutex::new(sender);
        let output: Output = Arc::new(move |chunk| {
            let _ = sender.lock().unwrap().send(chunk.map(<[u8]>::to_vec));
        });
        let mut child = NativeObserver.spawn(output).unwrap();
        child.input.write_all(request.as_bytes()).unwrap();
        let line = received.recv_timeout(Duration::from_secs(10)).unwrap().unwrap();
        assert_eq!(String::from_utf8(line).unwrap(), "{\"error\":\"observer-unavailable\"}
", "{request}");
        assert_eq!(read_line(b"{\"error\":\"observer-unavailable\"}"), Err(BadLine));
        assert_eq!(received.recv_timeout(Duration::from_secs(10)).unwrap(), None);
    }
}
