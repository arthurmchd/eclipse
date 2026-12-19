use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::Value;

use super::rank_api::{RankHttp, UreqHttp};
use crate::riot::game_ranks::companion_icon;

pub const COMPANIONS_URL: &str = "https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/companions.json";
pub const RETRY_MS: i64 = 30 * 60_000;
pub const TIMEOUT_MS: u64 = 20_000;

pub fn companion_icons(list: &Value) -> HashMap<String, String> {
    list.as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = item.get("contentId")?.as_str()?;
                    let valid = id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
                    let icon = companion_icon(item.get("loadoutsIcon")?.as_str()?)?;
                    valid.then(|| (id.to_lowercase(), icon))
                })
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Default)]
struct Catalog {
    icons: HashMap<String, String>,
    checked_at: Option<i64>,
}

pub struct Companions {
    http: Arc<dyn RankHttp>,
    now: Box<dyn Fn() -> i64 + Send + Sync>,
    catalog: Mutex<Catalog>,
}

impl Companions {
    pub fn new(http: Arc<dyn RankHttp>, now: Box<dyn Fn() -> i64 + Send + Sync>) -> Self {
        Self { http, now, catalog: Mutex::new(Catalog::default()) }
    }

    pub fn live() -> Self {
        Self::new(Arc::new(UreqHttp), Box::new(|| chrono::Utc::now().timestamp_millis()))
    }

    pub fn icon(&self, content_id: &str) -> Option<String> {
        let id = content_id.to_lowercase();
        let mut catalog = self.catalog.lock().unwrap();
        if let Some(icon) = catalog.icons.get(&id) {
            return Some(icon.clone());
        }
        let now = (self.now)();
        if catalog.checked_at.is_some_and(|at| now - at < RETRY_MS) {
            return None;
        }
        catalog.checked_at = Some(now);
        let fresh = self.http.get(COMPANIONS_URL, &[], TIMEOUT_MS).ok().filter(|answer| answer.status == 200).and_then(|answer| answer.body).map(|list| companion_icons(&list)).unwrap_or_default();
        if !fresh.is_empty() {
            catalog.icons = fresh;
        }
        catalog.icons.get(&id).cloned()
    }
}
