use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use eclipse::application::companions::{companion_icons, Companions, COMPANIONS_URL, RETRY_MS};
use eclipse::application::rank_api::{HttpAnswer, HttpFailure, RankHttp};
use serde_json::{json, Value};

const ZED: &str = "0F7D0000-1111-2222-3333-444444444444";

struct Http {
    answers: Mutex<Vec<Result<HttpAnswer, HttpFailure>>>,
    urls: Mutex<Vec<String>>,
}

impl RankHttp for Http {
    fn get(&self, url: &str, _headers: &[(&str, &str)], _timeout_ms: u64) -> Result<HttpAnswer, HttpFailure> {
        self.urls.lock().unwrap().push(url.to_string());
        let mut answers = self.answers.lock().unwrap();
        if answers.is_empty() {
            Err(HttpFailure::Failed("offline".into()))
        } else {
            answers.remove(0)
        }
    }
}

fn list() -> Value {
    json!([
        { "contentId": ZED, "loadoutsIcon": "/lol-game-data/assets/ASSETS/Loadouts/Companions/Tooltip_ChibiZed_Base_Classic_Tier1.png" },
        { "contentId": "1e1e0000-1111-2222-3333-444444444444", "loadoutsIcon": "/lol-game-data/assets/ASSETS/Loadouts/Companions/Tooltip_TFT_Avatar_Blue.png" },
        { "contentId": "2a2a0000-1111-2222-3333-444444444444", "loadoutsIcon": "/lol-game-data/assets/ASSETS/Characters/PetChibiAurora/Tooltip_ChibiAurora_Base.CHIBI_Aurora_Base.png" },
        { "contentId": "../x", "loadoutsIcon": "/lol-game-data/assets/ASSETS/Loadouts/Companions/Tooltip_X.png" },
        { "loadoutsIcon": "/lol-game-data/assets/ASSETS/Loadouts/Companions/Tooltip_Y.png" },
    ])
}

fn ok(body: Value) -> Result<HttpAnswer, HttpFailure> {
    Ok(HttpAnswer { status: 200, retry_after: None, body: Some(body) })
}

fn catalog(answers: Vec<Result<HttpAnswer, HttpFailure>>) -> (Companions, Arc<Http>, Arc<AtomicI64>) {
    let http = Arc::new(Http { answers: Mutex::new(answers), urls: Mutex::new(Vec::new()) });
    let clock = Arc::new(AtomicI64::new(1_000_000));
    let now = clock.clone();
    (Companions::new(http.clone(), Box::new(move || now.load(Ordering::SeqCst))), http, clock)
}

#[test]
fn only_valid_content_ids_with_a_companion_icon_path_enter_the_catalog() {
    let icons = companion_icons(&list());
    assert_eq!(icons.len(), 2);
    assert_eq!(icons.get(&ZED.to_lowercase()).map(String::as_str), Some("tooltip_chibized_base_classic_tier1"));
    assert_eq!(icons.get("1e1e0000-1111-2222-3333-444444444444").map(String::as_str), Some("tooltip_tft_avatar_blue"));
    assert!(companion_icons(&json!({ "not": "a list" })).is_empty());
}

#[test]
fn the_list_is_downloaded_once_from_community_dragon_and_reused() {
    let (companions, http, _) = catalog(vec![ok(list())]);
    assert_eq!(companions.icon(ZED).as_deref(), Some("tooltip_chibized_base_classic_tier1"));
    assert_eq!(companions.icon(&ZED.to_lowercase()).as_deref(), Some("tooltip_chibized_base_classic_tier1"));
    assert_eq!(*http.urls.lock().unwrap(), [COMPANIONS_URL]);
}

#[test]
fn a_failed_download_or_an_unknown_little_legend_waits_thirty_minutes_before_asking_again() {
    let (companions, http, clock) = catalog(vec![Err(HttpFailure::TimedOut), ok(list()), ok(list())]);
    assert_eq!(companions.icon(ZED), None);
    assert_eq!(companions.icon(ZED), None);
    assert_eq!(http.urls.lock().unwrap().len(), 1);
    clock.fetch_add(RETRY_MS, Ordering::SeqCst);
    assert_eq!(companions.icon(ZED).as_deref(), Some("tooltip_chibized_base_classic_tier1"));
    assert_eq!(companions.icon("9f9f0000-1111-2222-3333-444444444444"), None);
    assert_eq!(http.urls.lock().unwrap().len(), 2);
    clock.fetch_add(RETRY_MS, Ordering::SeqCst);
    assert_eq!(companions.icon("9f9f0000-1111-2222-3333-444444444444"), None);
    assert_eq!(http.urls.lock().unwrap().len(), 3);
    assert_eq!(companions.icon(ZED).as_deref(), Some("tooltip_chibized_base_classic_tier1"));
}

#[test]
fn a_broken_answer_keeps_the_last_good_list() {
    let (companions, _, clock) = catalog(vec![ok(list()), Ok(HttpAnswer { status: 500, retry_after: None, body: None })]);
    assert_eq!(companions.icon(ZED).as_deref(), Some("tooltip_chibized_base_classic_tier1"));
    clock.fetch_add(RETRY_MS, Ordering::SeqCst);
    assert_eq!(companions.icon("9f9f0000-1111-2222-3333-444444444444"), None);
    assert_eq!(companions.icon(ZED).as_deref(), Some("tooltip_chibized_base_classic_tier1"));
}
