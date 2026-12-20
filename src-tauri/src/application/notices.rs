use std::sync::Mutex;

use serde_json::Value;

use crate::application::language::{localize, main_text};
use crate::riot::sign_in_flow::{Attention, ATTENTION_REASONS};

pub const APP_NAME: &str = "Eclipse";
pub const MAX_CHARS: usize = 240;
pub const OPENING_BLOCKED: &str = "The game is opening. Wait or cancel from the tray.";
const SIGN_IN_STEPS: [&str; 3] = ["prepare", "sign_in", "verify"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogKind {
    Information,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialog {
    pub kind: DialogKind,
    pub text: String,
}

pub trait Notifier: Send + Sync {
    fn show(&self, notice: &Notice);
}

pub fn clip(text: &str) -> String {
    text.chars().take(MAX_CHARS).collect()
}

fn text_of(value: &Value) -> &str {
    value.get("text").and_then(Value::as_str).unwrap_or_default()
}

fn field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

pub fn certain_reason(value: &Value) -> Option<&'static str> {
    let reason = field(value, "attentionReason")?;
    ATTENTION_REASONS.iter().copied().find(|known| *known == reason && *known != Attention::Unconfirmed.code())
}

fn failure_title(operation: &Value, language: Option<&str>) -> &'static str {
    let text = main_text(language);
    if field(operation, "step").is_some_and(|step| SIGN_IN_STEPS.contains(&step)) {
        return text.sign_in_failed;
    }
    if field(operation, "game") == Some("riot") {
        return text.riot_failed;
    }
    text.game_failed
}

pub fn operation_notice(operation: &Value, language: Option<&str>) -> Option<Notice> {
    (field(operation, "status") == Some("failed")).then(|| Notice { title: failure_title(operation, language).to_string(), text: clip(text_of(operation)) })
}

pub fn status_notice(payload: &Value, language: Option<&str>) -> Option<Notice> {
    let wanted = payload.get("needsAttention") == Some(&Value::Bool(true)) && certain_reason(payload).is_some();
    wanted.then(|| Notice { title: main_text(language).needs_attention.to_string(), text: clip(text_of(payload)) })
}

pub fn error_notice(message: &str, language: Option<&str>) -> Notice {
    Notice { title: APP_NAME.to_string(), text: clip(&localize(message, language)) }
}

pub fn open_failure_dialog(reason: &str, language: Option<&str>) -> Dialog {
    if reason == OPENING_BLOCKED {
        return Dialog { kind: DialogKind::Information, text: localize(OPENING_BLOCKED, language) };
    }
    let text = main_text(language);
    Dialog { kind: DialogKind::Error, text: format!("{}\n\n{}\n\n{}", text.open_failed, localize(reason, language), text.open_failed_detail) }
}

#[derive(Default)]
struct Shown {
    operation: Option<String>,
    reasons: Vec<&'static str>,
}

#[derive(Default)]
pub struct AttentionNotices {
    shown: Mutex<Shown>,
}

impl AttentionNotices {
    pub fn status(&self, payload: &Value, language: Option<&str>) -> Option<Notice> {
        let notice = status_notice(payload, language)?;
        let reason = certain_reason(payload)?;
        let mut shown = self.shown.lock().unwrap();
        if shown.reasons.contains(&reason) {
            return None;
        }
        shown.reasons.push(reason);
        Some(notice)
    }

    pub fn operation(&self, operation: &Value, language: Option<&str>) -> Option<Notice> {
        let mut shown = self.shown.lock().unwrap();
        let id = field(operation, "id").map(str::to_string);
        if field(operation, "status") != Some("running") {
            *shown = Shown::default();
        } else if shown.operation.is_some() && shown.operation != id {
            *shown = Shown { operation: id, reasons: Vec::new() };
        } else {
            shown.operation = id;
        }
        drop(shown);
        operation_notice(operation, language)
    }
}
