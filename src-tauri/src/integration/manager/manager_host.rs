use serde_json::{json, Value};

use crate::application::app_ports::{OPEN_FAILED, UPDATING};
use crate::application::language::{localize, normalize_language, LINE_PREFIX};
use crate::application::manager_service::{ACCOUNT_BUSY, ACCOUNT_NOT_FOUND, BATCH_SIZE, CHOOSE_GAME, DUPLICATE, NEW_PASSWORD, SUPPORTED_GAME, SUPPORTED_REGION};
use crate::application::sign_in_service::{ALREADY_RUNNING, NO_CREDENTIALS};
use crate::application::store::LIST_CHANGED;
use crate::integration::asset_protocol::{served_url, CARDS_PAGE};

pub const COMMAND: &str = "manager";
pub const CARDS_LABEL: &str = "cards";
pub const METHODS: [&str; 15] = ["init", "saveAccount", "addAccounts", "pinAccount", "reorderAccounts", "deleteAccount", "refresh", "runningGames", "signIn", "cancelSignIn", "installUpdate", "saveSettings", "events", "operation", "openExternal"];
pub const WINDOW_ACTIONS: [&str; 3] = ["minimize", "close", "drag"];
pub const MAX_ARGS: usize = 4;
pub const MAX_BYTES: usize = 32768;
pub const UNTRUSTED: &str = "The account controls are only available in their embedded view";
pub const INVALID: &str = "Invalid account command";
pub const FAILED: &str = "Eclipse could not complete the action. Try again";
pub const SAFE_FAILURES: [&str; 13] = [ALREADY_RUNNING, NO_CREDENTIALS, UPDATING, OPEN_FAILED, ACCOUNT_BUSY, ACCOUNT_NOT_FOUND, SUPPORTED_GAME, DUPLICATE, CHOOSE_GAME, SUPPORTED_REGION, NEW_PASSWORD, BATCH_SIZE, LIST_CHANGED];

const PRELOAD: &str = include_str!("../../../../src/integration/manager/manager-preload.js");

pub struct Caller<'a> {
    pub label: &'a str,
    pub url: Option<&'a str>,
}

pub fn trusted(caller: &Caller) -> bool {
    caller.label == CARDS_LABEL && caller.url == Some(served_url(CARDS_PAGE).as_str())
}

pub type Request = Box<dyn Fn(&str, &[Value]) -> Result<Value, String> + Send + Sync>;
pub type WindowAction = Box<dyn Fn(&str) -> bool + Send + Sync>;
pub type Language = Box<dyn Fn() -> &'static str + Send + Sync>;

fn line_failure(message: &str) -> Option<(&str, &str)> {
    let (number, rest) = message.strip_prefix(LINE_PREFIX.0)?.split_once(": ")?;
    (!number.is_empty() && number.len() <= 3 && number.bytes().all(|byte| byte.is_ascii_digit())).then_some((number, rest))
}

pub fn public_failure(message: &str, language: Option<&str>) -> String {
    if SAFE_FAILURES.contains(&message) {
        return localize(message, language);
    }
    if let Some((number, rest)) = line_failure(message).filter(|(_, rest)| SAFE_FAILURES.contains(rest)) {
        let prefix = if normalize_language(language) == "en" { LINE_PREFIX.0 } else { LINE_PREFIX.1 };
        return format!("{prefix}{number}: {}", localize(rest, language));
    }
    localize(FAILED, language)
}

pub struct ManagerHost {
    request: Request,
    window_action: WindowAction,
    language: Language,
}

impl ManagerHost {
    pub fn new(request: Request, window_action: WindowAction, language: Language) -> Self {
        Self { request, window_action, language }
    }

    fn say(&self, text: &str) -> String {
        localize(text, Some((self.language)()))
    }

    pub fn invoke(&self, caller: &Caller, method: &str, args: &Value) -> Result<Value, String> {
        if !trusted(caller) {
            return Err(self.say(UNTRUSTED));
        }
        let list = args.as_array();
        if method == "windowAction" {
            if let Some([Value::String(action)]) = list.map(Vec::as_slice) {
                if WINDOW_ACTIONS.contains(&action.as_str()) {
                    return Ok(json!({ "ok": (self.window_action)(action) }));
                }
            }
        }
        let Some(list) = list.filter(|list| METHODS.contains(&method) && list.len() <= MAX_ARGS) else {
            return Err(self.say(INVALID));
        };
        if args.to_string().len() > MAX_BYTES {
            return Err(self.say(FAILED));
        }
        (self.request)(method, list).map_err(|message| public_failure(&message, Some((self.language)())))
    }

    pub fn open_external(&self, url: &str) {
        if url::Url::parse(url).is_ok_and(|parsed| parsed.scheme() == "https") {
            let _ = (self.request)("openExternal", &[Value::String(url.to_string())]);
        }
    }
}

pub fn bridge_script() -> String {
    format!(
        "(() => {{\nconst module = undefined;\n{PRELOAD}\nconst api = createManagerApi({{\n  ipcRenderer: {{ invoke: (_channel, method, args) => window.__TAURI_INTERNALS__.invoke('{COMMAND}', {{ method, args }}) }},\n  onUnload: (callback) => window.addEventListener('pagehide', callback, {{ once: true }}),\n  hidden: () => document.hidden,\n  onVisibility: (callback) => document.addEventListener('visibilitychange', callback),\n}});\nObject.defineProperty(window, 'api', {{ value: api, enumerable: true }});\n}})();\n"
    )
}
