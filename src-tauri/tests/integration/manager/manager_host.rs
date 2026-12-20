use std::sync::{Arc, Mutex};

use eclipse::application::app_ports::UPDATING;
use eclipse::application::language::localize;
use eclipse::application::manager_service::{arity, ACCOUNT_BUSY, DUPLICATE};
use eclipse::application::sign_in_service::ALREADY_RUNNING;
use eclipse::integration::manager::manager_host::{bridge_script, public_failure, trusted, Caller, ManagerHost, COMMAND, FAILED, INVALID, METHODS, SAFE_FAILURES, UNTRUSTED};
use regex::Regex;
use serde_json::{json, Value};

type Calls = Arc<Mutex<Vec<(String, Vec<Value>)>>>;

fn host(answer: Result<Value, String>) -> (ManagerHost, Calls, Arc<Mutex<Vec<String>>>) {
    host_in(answer, "en")
}

fn host_in(answer: Result<Value, String>, language: &'static str) -> (ManagerHost, Calls, Arc<Mutex<Vec<String>>>) {
    let calls: Calls = Arc::default();
    let actions: Arc<Mutex<Vec<String>>> = Arc::default();
    let (recorded, done) = (calls.clone(), actions.clone());
    let host = ManagerHost::new(
        Box::new(move |method, args| {
            recorded.lock().unwrap().push((method.to_string(), args.to_vec()));
            answer.clone()
        }),
        Box::new(move |action| {
            done.lock().unwrap().push(action.to_string());
            action == "minimize"
        }),
        Box::new(move || language),
    );
    (host, calls, actions)
}

const CARDS: Caller = Caller { label: "cards", url: Some("http://eclipse.localhost/src/renderer/cards.html") };

#[test]
fn commands_are_only_taken_from_the_cards_webview_at_the_exact_cards_page() {
    let (host, calls, actions) = host(Ok(json!({ "saved": true })));
    assert!(trusted(&CARDS));
    let input = json!([{ "gameName": "Example", "password": "synthetic-only" }]);
    assert_eq!(host.invoke(&CARDS, "saveAccount", &input), Ok(json!({ "saved": true })));
    for caller in [
        Caller { label: "toggle", url: CARDS.url },
        Caller { label: "cover", url: CARDS.url },
        Caller { label: "cards", url: Some("http://eclipse.localhost/src/integration/overlay/toggle.html") },
        Caller { label: "cards", url: Some("http://127.0.0.1:1234/index.html") },
        Caller { label: "cards", url: Some("https://eclipse.localhost/src/renderer/cards.html") },
        Caller { label: "cards", url: None },
    ] {
        assert_eq!(host.invoke(&caller, "init", &json!([])), Err(UNTRUSTED.to_string()));
        assert_eq!(host.invoke(&caller, "windowAction", &json!(["minimize"])), Err(UNTRUSTED.to_string()));
    }
    assert_eq!(*calls.lock().unwrap(), [("saveAccount".to_string(), input.as_array().unwrap().clone())]);
    assert!(actions.lock().unwrap().is_empty());
}

#[test]
fn invalid_commands_and_oversized_payloads_never_reach_the_credential_service() {
    let (host, calls, _) = host(Ok(json!(true)));
    for method in ["readPassword", "closeManager", "copy", "patchAccount", "forgetSession", "showRiotClient", "pickClientPath", "openDataFolder", "setModal"] {
        assert_eq!(host.invoke(&CARDS, method, &json!([])), Err(INVALID.to_string()));
    }
    assert_eq!(host.invoke(&CARDS, "init", &json!({})), Err(INVALID.to_string()));
    assert_eq!(host.invoke(&CARDS, "init", &json!([1, 2, 3, 4, 5])), Err(INVALID.to_string()));
    assert_eq!(host.invoke(&CARDS, "saveAccount", &json!([{ "note": "x".repeat(33000) }])), Err(FAILED.to_string()));
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(host.invoke(&CARDS, "init", &json!([1, 2, 3, 4])), Ok(json!(true)));
}

#[test]
fn the_cards_ask_for_riot_window_actions_locally_and_only_from_a_fixed_list() {
    let (host, calls, actions) = host(Ok(json!(true)));
    assert_eq!(host.invoke(&CARDS, "windowAction", &json!(["minimize"])), Ok(json!({ "ok": true })));
    assert_eq!(host.invoke(&CARDS, "windowAction", &json!(["close"])), Ok(json!({ "ok": false })));
    assert!(host.invoke(&CARDS, "windowAction", &json!(["drag"])).is_ok());
    for args in [json!(["quit"]), json!(["reveal"]), json!([]), json!(["minimize", "close"]), json!(["drag", 10, 20]), json!([1]), json!([{ "action": "close" }]), json!("minimize")] {
        assert_eq!(host.invoke(&CARDS, "windowAction", &args), Err(INVALID.to_string()));
    }
    assert_eq!(*actions.lock().unwrap(), ["minimize", "close", "drag"]);
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn service_failures_are_generic_and_cannot_echo_credentials_into_the_page() {
    let (host, _, _) = host(Err("synthetic-private-token".into()));
    let error = host.invoke(&CARDS, "init", &json!([])).unwrap_err();
    assert_eq!(error, FAILED);
    assert!(!error.contains("synthetic-private-token"));
    for unknown in ["Access is denied. (os error 5)", "Line 2: synthetic-private-token", "Line x: This account is already in Eclipse", "Line 1234: This account is already in Eclipse", "Invalid setting", "Unknown account command", &format!("{ALREADY_RUNNING} synthetic-user"), ""] {
        let (host, _, _) = host_in(Err(unknown.to_string()), "pt");
        let error = host.invoke(&CARDS, "init", &json!([])).unwrap_err();
        assert_eq!(error, "O Eclipse não conseguiu concluir a ação. Tente de novo", "{unknown}");
    }
}

#[test]
fn known_service_failures_pass_through_in_the_user_language() {
    let (host, _, _) = host_in(Err(ACCOUNT_BUSY.into()), "pt");
    assert_eq!(host.invoke(&CARDS, "saveAccount", &json!([{}])), Err("Espere o login terminar para mudar esta conta".to_string()));
    let (host, _, _) = host_in(Err(ACCOUNT_BUSY.into()), "en");
    assert_eq!(host.invoke(&CARDS, "saveAccount", &json!([{}])), Err(ACCOUNT_BUSY.to_string()));
    let (host, _, _) = host_in(Err(format!("Line 3: {DUPLICATE}")), "pt");
    assert_eq!(host.invoke(&CARDS, "addAccounts", &json!([[]])), Err("Linha 3: Esta conta já está no Eclipse".to_string()));
    let (host, _, _) = host_in(Err(format!("Line 3: {DUPLICATE}")), "en");
    assert_eq!(host.invoke(&CARDS, "addAccounts", &json!([[]])), Err(format!("Line 3: {DUPLICATE}")));
    for message in SAFE_FAILURES {
        let portuguese = public_failure(message, Some("pt"));
        assert_ne!(portuguese, message, "{message}");
        assert_eq!(portuguese, localize(message, Some("pt")));
        assert_eq!(public_failure(message, Some("en")), message);
        assert!(message.len() < 80 && !message.contains('{') && !message.contains(':'), "{message}");
    }
    assert!(SAFE_FAILURES.contains(&UPDATING) && SAFE_FAILURES.contains(&ALREADY_RUNNING));
    let (host, _, _) = host_in(Ok(json!(true)), "pt");
    assert_eq!(host.invoke(&CARDS, "readPassword", &json!([])), Err(localize(INVALID, Some("pt"))));
    assert_ne!(localize(INVALID, Some("pt")), INVALID);
    assert_ne!(localize(UNTRUSTED, Some("pt")), UNTRUSTED);
    assert_ne!(localize(FAILED, Some("pt")), FAILED);
}

#[test]
fn every_method_the_cards_preload_calls_is_allowed_by_the_host_and_known_by_the_service() {
    let preload = include_str!("../../../../src/integration/manager/manager-preload.js");
    let called: Vec<String> = Regex::new(r"invoke\('([A-Za-z]+)'").unwrap().captures_iter(preload).map(|found| found[1].to_string()).collect();
    assert!(called.len() >= 15, "{called:?}");
    assert!(called.iter().any(|method| method == "installUpdate"));
    for method in &called {
        assert!(method == "windowAction" || METHODS.contains(&method.as_str()), "{method}");
    }
    let (host, calls, _) = host(Ok(json!({ "ok": true })));
    assert_eq!(host.invoke(&CARDS, "installUpdate", &json!([])), Ok(json!({ "ok": true })));
    assert_eq!(*calls.lock().unwrap(), [("installUpdate".to_string(), Vec::new())]);
    for method in METHODS {
        assert!(arity(method).is_some(), "{method}");
    }
}

#[test]
fn only_https_links_from_the_cards_open_outside() {
    let (host, calls, _) = host(Ok(json!(true)));
    for url in ["https://developer.riotgames.com", "file:///private-data", "http://example.invalid", "not a link"] {
        host.open_external(url);
    }
    assert_eq!(*calls.lock().unwrap(), [("openExternal".to_string(), vec![json!("https://developer.riotgames.com")])]);
}

#[test]
fn the_bridge_reuses_the_manager_preload_over_the_single_manager_command() {
    let script = bridge_script();
    assert_eq!(COMMAND, "manager");
    assert!(script.contains(include_str!("../../../../src/integration/manager/manager-preload.js")));
    assert!(script.contains("window.__TAURI_INTERNALS__.invoke('manager', { method, args })"));
    assert!(script.contains("Object.defineProperty(window, 'api', { value: api, enumerable: true })"));
    assert!(script.contains("  hidden: () => document.hidden,\n  onVisibility: (callback) => document.addEventListener('visibilitychange', callback),\n"));
    assert!(script.starts_with("(() => {\nconst module = undefined;\n"));
    assert!(!script.contains("electron") && !script.contains("require("));
}

#[test]
fn the_bridge_cleans_up_on_pagehide_because_webview2_refuses_unload_listeners() {
    let script = bridge_script();
    assert!(script.contains("  onUnload: (callback) => window.addEventListener('pagehide', callback, { once: true }),\n"));
    assert!(!script.contains("'unload'"));
}
