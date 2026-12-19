use super::riot_authentication::{AuthKind, AuthOutcome, AuthState, ChallengeSource, Credentials, SessionGroup};
use super::riot_state::{Look, RiotProbe, Services};
use super::riot_client::FORM_NOT_READY_CODE;
use super::{check, same_riot_id, AccountState, Cancel, Response, RiotError, RiotId, RiotResult};

pub const AUTOMATIC_CHECK_GRACE_MS: u64 = 12_000;
pub const AUTHORIZATION_TIMEOUT_MS: u64 = 180_000;
pub const STILL_WAITING_MS: u64 = 35_000;
pub const READ_TOLERANCE_MS: u64 = 10_000;
pub const TWO_FACTOR: &str = "Riot needs your 2FA code. Enter it in the Riot window";
pub const SECURITY_CHECK: &str = "Riot needs a security check. Complete it in the Riot window";
pub const UNCONFIRMED: &str = "Riot has not confirmed the sign-in yet. If its window asks for something, finish it there";
pub const STILL_WAITING: &str = "Still waiting for Riot to confirm the sign-in…";
pub const ACCOUNT_TERMS: &str = "Riot needs you to accept its terms for this account. Accept them in the Riot window";
pub const ACCOUNT_RIOT_ID: &str = "Riot needs you to confirm or choose the Riot ID of this account. Do it in the Riot window";
pub const ACCOUNT_REGION: &str = "Riot needs you to choose the region of this account. Choose it in the Riot window";
pub const ACCOUNT_VERIFICATION: &str = "Riot needs you to verify this account. Follow the steps in the Riot window";
pub const ACCOUNT_RESTRICTED: &str = "Riot says this account has a restriction. See the details in the Riot window";
pub const ACCOUNT_FINISH: &str = "Riot needs you to finish the sign-in in its window";
pub const WRONG_PASSWORD: &str = "Wrong username or password";
pub const TOO_MANY_ATTEMPTS: &str = "Too many attempts, wait a few minutes";
pub const SIGN_IN_REFUSED: &str = "Riot refused the sign-in without saying why. Try again in a moment";
pub const CLIENT_CLOSED: &str = "The Riot Client was closed during the sign-in";
pub const NOT_RESPONDING: &str = "Riot stopped responding during the sign-in. Try again";
pub const NOT_CONFIRMED: &str = "Riot did not confirm the sign-in within 3 minutes. Check the Riot window and try again";
pub const TWO_FACTOR_TIMEOUT: &str = "Riot asked for the 2FA code and the sign-in was not finished within 3 minutes. Enter the code in the Riot window and try again";
pub const SECURITY_CHECK_TIMEOUT: &str = "Riot asked for a security check and the sign-in was not finished within 3 minutes. Complete it in the Riot window and try again";
pub const ACCOUNT_ACTION_TIMEOUT: &str = "Riot asked for an action on this account and the sign-in was not finished within 3 minutes. Finish it in the Riot window and try again";
pub const GAME_NOT_OPENED: &str = "The game did not open within 3 minutes. Check the Riot window";
pub const GAME_NOT_OPENED_AFTER_ACCEPT: &str = "The game did not open within 3 minutes after Riot accepted the request. Check the Riot window";
pub const GAME_OPEN_TIMEOUT_MS: u64 = 180_000;
pub const GAME_UPDATE_TIMEOUT_MS: u64 = 1_200_000;
pub const RELAUNCH_INTERVAL_MS: u64 = 15_000;
pub const TERMS_GRACE_MS: u64 = 20_000;
pub const TERMS_RETRY_MS: u64 = 3_000;
pub const INPUT_METHODS: [&str; 2] = ["input:uia", "input:keys"];
pub const UIA_MISSES: [&str; 4] = ["uia-miss:process", "uia-miss:fields", "uia-miss:settle", "uia-miss:error"];
pub const GAMES: [&str; 6] = ["lol", "tft", "val", "2xko", "lor", "riot"];
pub const STEPS: [&str; 5] = ["prepare", "sign_in", "verify", "launch", "done"];
pub const SLOW_GAME: &str = "The game is taking longer to open or is updating…";
pub const GAME_TERMS: &str = "Riot needs you to accept the game terms. Click Play in the Riot window to read and accept them";
pub const LAUNCH_REFUSED: &str = "Riot refused to open the game. Check the Riot window";
const TERMS_NOT_ACCEPTED: &str = "Accept the game terms in the Riot Client, then try Play again";
pub const ATTENTION_REASONS: [&str; 6] = ["two_factor", "security_check", "account_action", "game_terms", "launch_refused", "unconfirmed"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attention {
    TwoFactor,
    SecurityCheck,
    AccountAction,
    GameTerms,
    LaunchRefused,
    Unconfirmed,
}

impl Attention {
    pub fn code(self) -> &'static str {
        ATTENTION_REASONS[self as usize]
    }

    pub fn certain(self) -> bool {
        self != Attention::Unconfirmed
    }
}

pub fn account_action_text(group: SessionGroup) -> &'static str {
    match group {
        SessionGroup::Terms => ACCOUNT_TERMS,
        SessionGroup::RiotId => ACCOUNT_RIOT_ID,
        SessionGroup::Region => ACCOUNT_REGION,
        SessionGroup::Verification => ACCOUNT_VERIFICATION,
        SessionGroup::Restricted => ACCOUNT_RESTRICTED,
        SessionGroup::Finish => ACCOUNT_FINISH,
    }
}

fn kind_name(kind: AuthKind) -> &'static str {
    match kind {
        AuthKind::Authenticated => "authenticated",
        AuthKind::Auth => "sign-in form",
        AuthKind::Multifactor => "multifactor",
        AuthKind::Challenge => "unconfirmed",
        AuthKind::Error => "error",
    }
}

fn describe_state(state: Option<AuthState>) -> String {
    let Some(state) = state else {
        return "no state".to_string();
    };
    let mut text = kind_name(state.kind).to_string();
    if let Some(error) = state.error {
        text.push_str(&format!(", {error}"));
    }
    if let Some(source) = state.source {
        text.push_str(&format!(", {}", source.describe()));
    }
    text
}

fn starting_status(game: &str) -> &'static str {
    match game {
        "val" => "Starting VALORANT in the background…",
        "tft" => "Starting Teamfight Tactics in the background…",
        "2xko" => "Starting 2XKO in the background…",
        "lor" => "Starting Legends of Runeterra in the background…",
        _ => "Starting League of Legends in the background…",
    }
}

fn updating_status(game: &str) -> &'static str {
    match game {
        "val" => "Waiting for the VALORANT update to finish…",
        "tft" => "Waiting for the Teamfight Tactics update to finish…",
        "2xko" => "Waiting for the 2XKO update to finish…",
        "lor" => "Waiting for the Legends of Runeterra update to finish…",
        _ => "Waiting for the League of Legends update to finish…",
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Closed {
    pub signed_in: bool,
    pub riot_id: Option<RiotId>,
    pub yaml: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchAnswer {
    pub status: u16,
    pub error_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRequest {
    pub username: String,
    pub password: String,
    pub remember: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Prepare,
    SignIn,
    Verify,
    Launch,
    Done,
}

impl Step {
    pub fn code(self) -> &'static str {
        match self {
            Step::Prepare => STEPS[0],
            Step::SignIn => STEPS[1],
            Step::Verify => STEPS[2],
            Step::Launch => STEPS[3],
            Step::Done => STEPS[4],
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatusDetails {
    pub needs_attention: bool,
    pub native_client: bool,
    pub signed_in: bool,
    pub step: Step,
    pub reason: Option<Attention>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SignInOutcome {
    pub riot_id: Option<RiotId>,
    pub game_started: bool,
    pub client_opened: bool,
    pub session: Option<String>,
    pub used_saved_session: bool,
    pub reused_current_session: bool,
    pub session_rejected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub username: String,
    pub password: String,
    pub riot_id: RiotId,
}

pub trait SignInIo: RiotProbe {
    fn detect_client_path(&self, override_path: &str) -> Option<String>;
    fn close_everything(&self, log: &dyn Fn(&str)) -> RiotResult<Closed>;
    fn read_settings_yaml(&self) -> Option<String>;
    fn write_settings_yaml(&self, text: &str) -> RiotResult<bool>;
    fn has_persisted_login(&self, yaml: Option<&str>) -> bool;
    fn strip_persisted_login(&self, yaml: &str) -> String;
    fn same_riot_id(&self, a: Option<&RiotId>, b: &RiotId) -> bool {
        same_riot_id(a, Some(b))
    }
    fn read_authentication_state(&self) -> RiotResult<Option<AuthState>> {
        self.session_state()
    }
    fn is_authorized(&self) -> RiotResult<bool>;
    fn active_riot_id(&self) -> RiotResult<Option<RiotId>>;
    fn local_api(&self, method: &str, path: &str) -> RiotResult<Response>;
    fn launch_product(&self, exe: &str, visible: bool) -> RiotResult<()>;
    fn request_launch(&self, game: &str, log: &dyn Fn(&str)) -> RiotResult<LaunchAnswer>;
    fn type_credentials(&self, request: &TypeRequest, cancel: Option<&Cancel>, log: &dyn Fn(&str)) -> RiotResult<Vec<String>>;
    fn authenticate(&self, account: &Credentials, cancel: Option<&Cancel>, remember: bool) -> RiotResult<Option<AuthOutcome>>;
    fn reveal(&self) -> RiotResult<()>;
    fn game_window(&self, game: &str) -> RiotResult<bool>;
    fn close_client_window(&self) -> RiotResult<()>;
    fn open_visible_interface(&self, exe: &str, cancel: Option<&Cancel>, log: &dyn Fn(&str)) -> RiotResult<()>;
    fn close_games(&self) -> RiotResult<()>;
    fn now(&self) -> u64;
    fn sleep(&self, ms: u64);
}

pub struct SignInRequest<'a> {
    pub account: Account,
    pub session: &'a dyn Fn() -> RiotResult<Option<String>>,
    pub has_saved_session: bool,
    pub game: String,
    pub client_path: String,
    pub remember: bool,
    pub status: &'a dyn Fn(&str, StatusDetails),
    pub log: &'a dyn Fn(&str) -> RiotResult<()>,
    pub on_closed: &'a dyn Fn(&Closed) -> RiotResult<()>,
    pub on_rejected: &'a dyn Fn() -> RiotResult<()>,
    pub cancel: Option<&'a Cancel>,
}

fn outdated(launch: &LaunchAnswer) -> bool {
    launch.status == 424 && launch.error_code.as_deref() == Some("launch_failed_product_not_up_to_date")
}

fn refused(launch: &LaunchAnswer) -> bool {
    launch.status >= 400 && launch.status != 423 && !outdated(launch)
}

fn accepted(launch: &LaunchAnswer) -> bool {
    (200..300).contains(&launch.status)
}

fn terms_missing(launch: &LaunchAnswer) -> bool {
    launch.error_code.as_deref() == Some("eula_not_accepted")
}

fn unfinished_login(state: Option<AuthState>) -> bool {
    matches!(state.map(|state| state.kind), Some(AuthKind::Multifactor) | Some(AuthKind::Error))
}

fn is_human_step(state: Option<AuthState>) -> bool {
    state.is_some_and(|state| state.kind == AuthKind::Multifactor || state.kind == AuthKind::Challenge || state.error == Some("captcha_not_allowed"))
}

fn pause(io: &dyn SignInIo, cancel: Option<&Cancel>, ms: u64) -> RiotResult<()> {
    check(cancel)?;
    let mut left = ms;
    while left > 0 {
        let step = left.min(100);
        io.sleep(step);
        check(cancel)?;
        left -= step;
    }
    Ok(())
}

fn wait<T>(io: &dyn SignInIo, cancel: Option<&Cancel>, mut probe: impl FnMut() -> RiotResult<Option<T>>, timeout_ms: u64, interval_ms: u64) -> RiotResult<Option<T>> {
    let end = io.now() + timeout_ms;
    while io.now() < end {
        check(cancel)?;
        let value = probe()?;
        check(cancel)?;
        if value.is_some() {
            return Ok(value);
        }
        pause(io, cancel, interval_ms)?;
    }
    Ok(None)
}

struct Flow<'a> {
    io: &'a dyn SignInIo,
    request: &'a SignInRequest<'a>,
    exe: String,
    result: SignInOutcome,
    manual_attention: bool,
    attention_text: String,
    native_form_used: bool,
    native_authentication_complete: bool,
    pending_attention: Option<Attention>,
    native_attention_revealed: bool,
    current_step: Option<Attention>,
    failing_since: Option<u64>,
    automatic_check_until: u64,
    restored_yaml: Option<String>,
    interface_open: bool,
    logged_challenge: Option<Option<ChallengeSource>>,
    riot_hidden: bool,
    game_requested: bool,
    account_signed_in: bool,
}

impl<'a> Flow<'a> {
    fn check(&self) -> RiotResult<()> {
        check(self.request.cancel)
    }

    fn log(&self, line: &str) -> RiotResult<()> {
        (self.request.log)(line)
    }

    fn quiet_log(&self) -> impl Fn(&str) + 'a {
        let log = self.request.log;
        move |line: &str| {
            let _ = log(line);
        }
    }

    fn status(&self, text: &str, details: StatusDetails) {
        (self.request.status)(text, details)
    }

    fn step_status(&self, text: &str, step: Step) {
        self.status(text, StatusDetails { step, ..StatusDetails::default() })
    }

    fn signed_in_status(&self, text: &str, step: Step) {
        self.status(text, StatusDetails { signed_in: true, step, ..StatusDetails::default() })
    }

    fn attention(&mut self, reason: Attention, text: &str) {
        self.manual_attention = true;
        if self.attention_text == text {
            return;
        }
        self.attention_text = text.to_string();
        self.status(text, StatusDetails { needs_attention: true, native_client: self.native_form_used, signed_in: false, step: Step::SignIn, reason: Some(reason) });
    }

    fn launch_refused(&mut self, launch: &LaunchAnswer) -> RiotResult<()> {
        let (reason, text) = if terms_missing(launch) { (Attention::GameTerms, GAME_TERMS) } else { (Attention::LaunchRefused, LAUNCH_REFUSED) };
        self.manual_attention = true;
        self.attention_text = text.to_string();
        self.status(text, StatusDetails { needs_attention: true, native_client: false, signed_in: true, step: Step::Launch, reason: Some(reason) });
        if !self.interface_open {
            self.io.open_visible_interface(&self.exe, self.request.cancel, &self.quiet_log())?;
            self.interface_open = true;
            self.riot_hidden = false;
        }
        self.io.reveal()
    }

    fn authentication_attention(&mut self, reason: Attention, text: &str) -> RiotResult<()> {
        self.attention(reason, text);
        if !self.native_form_used {
            return Ok(());
        }
        if reason.certain() {
            self.pending_attention = Some(reason);
        }
        if !self.native_attention_revealed {
            self.io.reveal()?;
            self.native_attention_revealed = true;
        }
        Ok(())
    }

    fn log_challenge(&mut self, source: Option<ChallengeSource>) -> RiotResult<()> {
        if self.logged_challenge == Some(source) {
            return Ok(());
        }
        self.logged_challenge = Some(source);
        let detail = source.map(ChallengeSource::describe).unwrap_or_else(|| "source unavailable".to_string());
        self.log(&format!("Riot reported an unfinished sign-in ({detail})"))
    }

    fn read_state(&mut self) -> RiotResult<Option<Option<AuthState>>> {
        match self.io.read_authentication_state() {
            Ok(state) => {
                self.failing_since = None;
                Ok(Some(state))
            }
            Err(error) if error.is_cancelled() => Err(error),
            Err(_) => {
                let now = self.io.now();
                let since = match self.failing_since {
                    Some(since) => since,
                    None => {
                        self.failing_since = Some(now);
                        self.log("could not read the Riot sign-in state; trying again")?;
                        now
                    }
                };
                if self.io.running_games().is_ok_and(|games| !games.client) {
                    self.log("the Riot Client closed during the sign-in")?;
                    return Err(RiotError::new(CLIENT_CLOSED));
                }
                if now.saturating_sub(since) >= READ_TOLERANCE_MS {
                    self.log("the Riot sign-in state stayed unreadable for 10 s")?;
                    return Err(RiotError::new(NOT_RESPONDING));
                }
                Ok(None)
            }
        }
    }

    fn classify(&mut self, state: Option<AuthState>) -> RiotResult<Option<AuthState>> {
        self.current_step = None;
        let Some(current) = state else {
            return Ok(state);
        };
        if current.kind == AuthKind::Multifactor {
            self.current_step = Some(Attention::TwoFactor);
            self.authentication_attention(Attention::TwoFactor, TWO_FACTOR)?;
            return Ok(state);
        }
        if current.kind == AuthKind::Challenge || current.error == Some("captcha_not_allowed") {
            if self.io.now() < self.automatic_check_until {
                return Ok(state);
            }
            let (reason, text) = if current.error == Some("captcha_not_allowed") {
                (Attention::SecurityCheck, SECURITY_CHECK)
            } else {
                self.log_challenge(current.source)?;
                match current.source.and_then(ChallengeSource::session_group) {
                    Some(group) => (Attention::AccountAction, account_action_text(group)),
                    None => (Attention::Unconfirmed, UNCONFIRMED),
                }
            };
            self.current_step = Some(reason).filter(|reason| reason.certain());
            self.authentication_attention(reason, text)?;
            return Ok(state);
        }
        if let Some(error) = current.error {
            return Err(RiotError::new(match error {
                "auth_failure" => WRONG_PASSWORD,
                "rate_limited" => TOO_MANY_ATTEMPTS,
                other => {
                    self.log(&format!("sign-in refused by Riot with code {other}"))?;
                    SIGN_IN_REFUSED
                }
            }));
        }
        Ok(state)
    }

    fn settled_state(&mut self) -> RiotResult<Option<AuthState>> {
        let (io, cancel) = (self.io, self.request.cancel);
        let read = wait(io, cancel, || self.read_state(), READ_TOLERANCE_MS * 2, 700)?;
        let Some(state) = read else {
            return Err(RiotError::new(NOT_RESPONDING));
        };
        self.classify(state)
    }

    fn await_authorization(&mut self, timeout_ms: u64) -> RiotResult<bool> {
        let (io, cancel) = (self.io, self.request.cancel);
        let began = io.now();
        let mut waiting = false;
        let found = wait(
            io,
            cancel,
            || {
                let Some(read) = self.read_state()? else {
                    return Ok(None);
                };
                let state = self.classify(read)?;
                let authorized = match io.is_authorized() {
                    Ok(authorized) => authorized,
                    Err(error) if error.is_cancelled() => return Err(error),
                    Err(_) => false,
                };
                if authorized && !is_human_step(state) {
                    return Ok(Some(()));
                }
                if !self.manual_attention && !waiting && io.now() - began > STILL_WAITING_MS {
                    waiting = true;
                    self.status(STILL_WAITING, StatusDetails { native_client: self.native_form_used, step: Step::SignIn, ..StatusDetails::default() });
                }
                Ok(None)
            },
            timeout_ms,
            700,
        )?;
        Ok(found.is_some())
    }

    fn timeout_text(&self) -> &'static str {
        match self.current_step {
            Some(Attention::TwoFactor) => TWO_FACTOR_TIMEOUT,
            Some(Attention::SecurityCheck) => SECURITY_CHECK_TIMEOUT,
            Some(Attention::AccountAction) => ACCOUNT_ACTION_TIMEOUT,
            _ => NOT_CONFIRMED,
        }
    }

    fn keep_session(&mut self, cancel: Option<&Cancel>) -> RiotResult<()> {
        let io = self.io;
        let restored = self.restored_yaml.clone();
        self.result.session = if self.request.remember {
            wait(
                io,
                cancel,
                || {
                    let yaml = io.read_settings_yaml();
                    Ok(yaml.filter(|yaml| io.has_persisted_login(Some(yaml)) && Some(yaml) != restored.as_ref()))
                },
                6000,
                500,
            )?
        } else {
            None
        };
        let line = if !self.request.remember {
            "stay signed in is off; no session was kept"
        } else if self.result.session.is_some() {
            "session available for next launch"
        } else if self.restored_yaml.is_some() {
            "Riot has not renewed the restored session yet"
        } else {
            "no remembered login was written"
        };
        self.log(line)?;
        check(cancel)
    }

    fn after_game_opened(&mut self) {
        if self.keep_session(None).is_err() {
            let _ = self.log("could not keep the session after the game opened");
        }
        if self.io.close_client_window().is_err() {
            let _ = self.log("could not close the Riot Client window after the game opened");
        }
    }

    fn close_riot(&mut self) -> RiotResult<()> {
        self.riot_hidden = true;
        let closed = self.io.close_everything(&self.quiet_log())?;
        self.check()?;
        (self.request.on_closed)(&closed)?;
        self.check()?;
        if let Some(yaml) = closed.yaml.as_deref().filter(|yaml| self.io.has_persisted_login(Some(yaml))) {
            self.io.write_settings_yaml(&self.io.strip_persisted_login(yaml))?;
        }
        Ok(())
    }

    fn leave_signed_in_account(&mut self) -> RiotResult<()> {
        self.close_riot()?;
        self.log("closed the other signed-in account without signing it out")
    }

    fn type_into_form(&mut self, typed: &TypeRequest) -> RiotResult<Vec<String>> {
        let io = self.io;
        match io.type_credentials(typed, self.request.cancel, &self.quiet_log()) {
            Err(error) if error.code.as_deref() == Some(FORM_NOT_READY_CODE) => {
                self.log("the Riot sign-in form was not ready; restarting the Riot Client once")?;
                self.interface_open = false;
                self.close_riot()?;
                self.prepare_visible_login(false, false, Step::SignIn)?;
                self.status("Signing in…", StatusDetails { native_client: true, step: Step::SignIn, ..StatusDetails::default() });
                io.type_credentials(typed, self.request.cancel, &self.quiet_log())
            }
            other => other,
        }
    }

    fn start_services(&mut self) -> RiotResult<()> {
        self.step_status("Starting Riot services in the background…", Step::Prepare);
        self.check()?;
        self.riot_hidden = true;
        self.io.launch_product(&self.exe, false)?;
        let io = self.io;
        if wait(io, self.request.cancel, || io.session_state(), 45_000, 500)?.is_none() {
            return Err(RiotError::new("The Riot Client did not start. Open it to see what happened"));
        }
        Ok(())
    }

    fn open_visible_form(&mut self) -> RiotResult<()> {
        let io = self.io;
        if io.session_state()?.is_none() {
            io.launch_product(&self.exe, true)?;
            if wait(io, self.request.cancel, || io.session_state(), 45_000, 500)?.is_none() {
                return Err(RiotError::new("The Riot Client did not start"));
            }
        }
        io.open_visible_interface(&self.exe, self.request.cancel, &self.quiet_log())?;
        self.interface_open = true;
        self.riot_hidden = false;
        Ok(())
    }

    fn prepare_visible_login(&mut self, games_open: bool, signed_in: bool, step: Step) -> RiotResult<()> {
        self.step_status("Preparing the Riot Client sign-in…", step);
        if !signed_in && self.io.is_authorized()? {
            self.leave_signed_in_account()?;
        } else if games_open {
            self.io.close_games()?;
        }
        self.open_visible_form()?;
        if signed_in {
            return Ok(());
        }
        let mut current = self.io.authorization()?;
        self.check()?;
        if current == AccountState::Yes {
            self.leave_signed_in_account()?;
            self.open_visible_form()?;
            current = self.io.authorization()?;
            self.check()?;
            if current == AccountState::Yes {
                return Err(RiotError::new("Could not sign out the previous account"));
            }
        }
        if current == AccountState::No && unfinished_login(self.io.session_state()?) {
            self.check()?;
            self.io.local_api("DELETE", "/rso-auth/v1/session")?;
            self.log("cleared an unfinished Riot sign-in")?;
        }
        Ok(())
    }

    fn launch_game(&mut self) -> RiotResult<()> {
        let request = self.request;
        let game = request.game.as_str();
        self.signed_in_status(starting_status(game), Step::Launch);
        let io = self.io;
        let is_game_ready = || -> RiotResult<bool> {
            Ok(io.running_games()?.game(game) && io.game_window(game)?)
        };
        let mut ready = is_game_ready()?;
        self.check()?;
        if !ready {
            let quiet = self.quiet_log();
            self.game_requested = true;
            let mut launch = io.request_launch(game, &quiet)?;
            let mut requested_at = io.now();
            let mut updating = false;
            let mut notified = false;
            let mut asked = false;
            let mut terms = false;
            let mut retried_at = requested_at;
            let began = io.now();
            loop {
                if !asked && refused(&launch) && terms_missing(&launch) && io.now() - began < TERMS_GRACE_MS {
                    terms = true;
                    if io.now() - retried_at >= TERMS_RETRY_MS {
                        launch = io.request_launch(game, &quiet)?;
                        retried_at = io.now();
                        if !refused(&launch) {
                            requested_at = retried_at;
                            terms = false;
                        }
                        self.check()?;
                    }
                } else if !asked && refused(&launch) {
                    asked = true;
                    terms = terms_missing(&launch);
                    self.launch_refused(&launch)?;
                    self.check()?;
                }
                let limit = if outdated(&launch) { began + GAME_UPDATE_TIMEOUT_MS } else { requested_at + GAME_OPEN_TIMEOUT_MS };
                if ready || io.now() >= limit {
                    break;
                }
                self.check()?;
                ready = is_game_ready()?;
                self.check()?;
                if ready {
                    break;
                }
                if outdated(&launch) {
                    if !updating {
                        updating = true;
                        self.signed_in_status(updating_status(game), Step::Launch);
                    }
                    if io.now() - requested_at >= RELAUNCH_INTERVAL_MS {
                        launch = io.request_launch(game, &quiet)?;
                        requested_at = io.now();
                        self.check()?;
                    }
                } else if !notified && !asked && !refused(&launch) && io.now() - requested_at > 40_000 {
                    notified = true;
                    self.signed_in_status(SLOW_GAME, Step::Launch);
                }
                pause(io, request.cancel, 1000)?;
            }
            if !ready && accepted(&launch) && io.running_games().is_ok_and(|games| games.game(game)) {
                self.log("the game process is running without a window Eclipse can see; treated as opened")?;
                ready = true;
            }
            if !ready && outdated(&launch) {
                return Err(RiotError::new("The game update did not finish in time. Open Riot Client to check the update"));
            }
            if !ready && terms && terms_missing(&launch) {
                return Err(RiotError::new(TERMS_NOT_ACCEPTED));
            }
            if !ready {
                return Err(RiotError::new(if accepted(&launch) { GAME_NOT_OPENED_AFTER_ACCEPT } else { GAME_NOT_OPENED }));
            }
        }
        self.check()?;
        self.signed_in_status("Game opened", Step::Done);
        self.result.game_started = true;
        self.after_game_opened();
        Ok(())
    }

    fn run(&mut self) -> RiotResult<()> {
        let (io, request) = (self.io, self.request);
        let account = &request.account;
        self.check()?;
        io.reveal()?;
        self.check()?;
        let mut signed_in = false;
        let mut restoring = false;
        let at_start = Look::new(io);
        let games_open = at_start.in_game()?;
        self.check()?;
        if !games_open {
            let ready = at_start.services()? == Services::Ready;
            self.check()?;
            if ready && at_start.signed_in()? {
                let identity = wait(io, request.cancel, || io.active_riot_id(), 8000, 500)?;
                if io.same_riot_id(identity.as_ref(), &account.riot_id) {
                    signed_in = true;
                    self.result.reused_current_session = true;
                    self.log("reused the verified current account")?;
                }
            }
            self.check()?;
        }

        let background_restore = request.remember && request.has_saved_session && !signed_in;
        if !background_restore {
            self.prepare_visible_login(games_open, signed_in, Step::Prepare)?;
        } else {
            self.step_status("Closing Riot Client in the background…", Step::Prepare);
            self.riot_hidden = true;
            let closed = io.close_everything(&self.quiet_log())?;
            self.check()?;
            (request.on_closed)(&closed)?;
            self.check()?;
            let saved = (request.session)()?;
            self.check()?;
            restoring = io.has_persisted_login(saved.as_deref());
            if let (true, Some(saved)) = (restoring, saved) {
                io.write_settings_yaml(&saved)?;
                self.restored_yaml = Some(saved);
                self.log("restored the saved session")?;
            } else if let Some(yaml) = closed.yaml.as_deref().filter(|yaml| io.has_persisted_login(Some(yaml))) {
                io.write_settings_yaml(&io.strip_persisted_login(yaml))?;
                self.log("cleared the previous remembered login")?;
            }
            self.start_services()?;
        }

        if restoring {
            self.step_status("Signing in with the saved session…", Step::SignIn);
            signed_in = wait(io, request.cancel, || Ok(io.is_authorized()?.then_some(())), 15_000, 500)?.is_some();
            if signed_in {
                let identity = wait(io, request.cancel, || io.active_riot_id(), 8000, 500)?;
                if !io.same_riot_id(identity.as_ref(), &account.riot_id) {
                    self.result.session_rejected = true;
                    self.log("saved session identity did not match the selected account")?;
                    (request.on_rejected)()?;
                    self.check()?;
                    signed_in = false;
                } else {
                    self.result.used_saved_session = true;
                    self.log("signed in with the saved session")?;
                }
            } else {
                self.result.session_rejected = true;
                self.log("saved session is no longer usable")?;
            }
        }
        if background_restore && !signed_in {
            self.prepare_visible_login(false, false, Step::SignIn)?;
        }

        if !signed_in {
            self.step_status("Signing in in the background…", Step::SignIn);
            let credentials = Credentials { username: &account.username, password: &account.password };
            let direct = io.authenticate(&credentials, request.cancel, request.remember)?;
            self.check()?;
            let direct = direct.ok_or_else(|| RiotError::new("The Riot background sign-in service returned an invalid response"))?;
            if !direct.supported || direct.requires_native_form {
                self.check()?;
                self.native_form_used = true;
                self.status("Signing in…", StatusDetails { native_client: true, step: Step::SignIn, ..StatusDetails::default() });
                let typed = TypeRequest { username: account.username.clone(), password: account.password.clone(), remember: request.remember };
                let lines = self.type_into_form(&typed)?;
                self.automatic_check_until = io.now() + AUTOMATIC_CHECK_GRACE_MS;
                let mut summary: Vec<&str> = lines.iter().map(String::as_str).find(|line| INPUT_METHODS.contains(line)).into_iter().collect();
                summary.extend(lines.iter().map(String::as_str).filter(|line| UIA_MISSES.contains(line)));
                let remembered: Vec<&str> = lines.iter().map(String::as_str).filter(|line| line.starts_with("remember:")).collect();
                if remembered.is_empty() { summary.push("remember state unavailable") } else { summary.extend(remembered) }
                self.log(&format!("credentials entered ({})", summary.join(", ")))?;
            } else {
                self.log("sign-in requested through the Riot background service")?;
                if direct.needs_attention {
                    let (reason, text) = match direct.reason {
                        Some("multifactor") => (Attention::TwoFactor, TWO_FACTOR),
                        Some("security_check") => (Attention::SecurityCheck, SECURITY_CHECK),
                        _ => (Attention::Unconfirmed, UNCONFIRMED),
                    };
                    self.current_step = Some(reason).filter(|reason| reason.certain());
                    self.attention(reason, text);
                }
            }
            self.check()?;
            if !self.await_authorization(AUTHORIZATION_TIMEOUT_MS)? {
                return Err(RiotError::new(self.timeout_text()));
            }
        }

        let state = self.settled_state()?;
        if is_human_step(state) && !self.await_authorization(AUTHORIZATION_TIMEOUT_MS)? {
            return Err(RiotError::new(self.timeout_text()));
        }

        self.native_authentication_complete = true;
        self.pending_attention = None;
        self.manual_attention = false;
        self.account_signed_in = true;
        self.signed_in_status("Signed in. Preparing the game…", Step::Verify);
        self.result.riot_id = wait(io, request.cancel, || io.active_riot_id(), 8000, 500)?;
        let Some(riot_id) = self.result.riot_id.clone() else {
            return Err(RiotError::new("Could not verify the signed-in account"));
        };
        if !io.same_riot_id(Some(&riot_id), &account.riot_id) {
            return Err(RiotError::new("The signed-in Riot ID does not match the selected account. Check the Riot ID saved in this app"));
        }
        if request.game == "riot" {
            self.check()?;
            self.keep_session(request.cancel)?;
            if !self.interface_open {
                io.open_visible_interface(&self.exe, request.cancel, &self.quiet_log())?;
                self.riot_hidden = false;
            }
            io.reveal()?;
            self.result.client_opened = true;
            self.signed_in_status("Riot Client opened", Step::Done);
            return Ok(());
        }
        self.launch_game()
    }

    fn recover(&mut self, error: &mut RiotError) {
        let cancelled = self.request.cancel.is_some_and(Cancel::is_cancelled);
        if self.native_form_used && !self.native_authentication_complete && !cancelled {
            match self.io.read_authentication_state() {
                Ok(state) => {
                    let _ = self.log(&format!("sign-in state after the failure: {}", describe_state(state)));
                }
                Err(read) if !read.is_cancelled() && read.message != error.message => {
                    let _ = self.log("could not read the Riot sign-in state after the failure");
                }
                Err(_) => {}
            }
        }
        if let Some(reason) = self.pending_attention.filter(|_| !cancelled) {
            error.needs_attention = true;
            error.native_client = true;
            error.attention = Some(reason.code());
        }
        error.session_rejected = self.result.session_rejected;
    }

    fn release_after_cancel(&mut self) -> RiotResult<()> {
        let quiet = self.quiet_log();
        let closed = self.io.close_everything(&quiet)?;
        (self.request.on_closed)(&closed)?;
        if let Some(yaml) = closed.yaml.as_deref().filter(|yaml| self.io.has_persisted_login(Some(yaml))) {
            self.io.write_settings_yaml(&self.io.strip_persisted_login(yaml))?;
        }
        self.riot_hidden = true;
        let io = self.io;
        io.launch_product(&self.exe, true)?;
        if wait(io, None, || io.session_state(), 45_000, 500)?.is_none() {
            return Err(RiotError::new("The Riot Client did not start"));
        }
        io.open_visible_interface(&self.exe, None, &quiet)?;
        self.riot_hidden = false;
        Ok(())
    }

    fn after_cancel(&mut self) {
        if self.game_requested {
            if self.io.close_games().is_ok() {
                let _ = self.log("closed the game that was starting");
            }
        } else if !self.riot_hidden {
            return;
        }
        if self.account_signed_in && self.io.is_authorized().unwrap_or(false) {
            match self.release_after_cancel() {
                Ok(()) => {
                    let _ = self.io.reveal();
                    let _ = self.log("kept the session and reopened the Riot at the sign-in screen after the cancel");
                    return;
                }
                Err(_) => {
                    let _ = self.log("could not release the signed-in account after the cancel");
                }
            }
        }
        if self.riot_hidden {
            if self.io.open_visible_interface(&self.exe, None, &self.quiet_log()).is_err() {
                let _ = self.log("could not show the Riot Client after the cancel");
                return;
            }
            self.riot_hidden = false;
        }
        let _ = self.io.reveal();
        let _ = self.log("left the Riot Client open after the cancel");
    }
}

pub fn sign_in(io: &dyn SignInIo, request: &SignInRequest) -> RiotResult<SignInOutcome> {
    if !GAMES.contains(&request.game.as_str()) {
        return Err(RiotError::new("Select a supported game"));
    }
    let exe = io.detect_client_path(&request.client_path).ok_or_else(|| RiotError::new(super::riot_client::CLIENT_NOT_FOUND))?;
    let mut flow = Flow {
        io,
        request,
        exe,
        result: SignInOutcome::default(),
        manual_attention: false,
        attention_text: String::new(),
        native_form_used: false,
        native_authentication_complete: false,
        pending_attention: None,
        native_attention_revealed: false,
        current_step: None,
        failing_since: None,
        automatic_check_until: 0,
        restored_yaml: None,
        interface_open: false,
        logged_challenge: None,
        riot_hidden: false,
        game_requested: false,
        account_signed_in: false,
    };
    match flow.run() {
        Ok(()) => Ok(flow.result),
        Err(mut error) => {
            flow.recover(&mut error);
            if request.cancel.is_some_and(Cancel::is_cancelled) {
                flow.after_cancel();
            }
            Err(error)
        }
    }
}
