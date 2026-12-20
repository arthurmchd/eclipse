use std::collections::HashSet;
use std::fs;

use eclipse::application::language::{localize, main_text, normalize_language, saved_language, DEFAULT_LANGUAGE, LANGUAGES, MESSAGES};
use regex::Regex;

#[test]
fn portuguese_is_the_default_and_only_portuguese_or_english_are_accepted() {
    assert_eq!(LANGUAGES, ["pt", "en"]);
    assert_eq!(DEFAULT_LANGUAGE, "pt");
    for value in [None, Some(""), Some("fr"), Some("EN"), Some("1")] {
        assert_eq!(normalize_language(value), "pt");
    }
    assert_eq!(normalize_language(Some("en")), "en");
}

#[test]
fn every_message_translates_both_ways_without_ambiguity() {
    let mut english = HashSet::new();
    let mut portuguese = HashSet::new();
    for (en, pt) in MESSAGES {
        assert!(!english.contains(en) && !portuguese.contains(en), "{en}");
        assert!(!portuguese.contains(pt) && !english.contains(pt), "{pt}");
        english.insert(*en);
        portuguese.insert(*pt);
        assert_eq!(localize(en, Some("pt")), *pt);
        assert_eq!(localize(pt, Some("en")), *en);
        assert_eq!(localize(en, Some("en")), *en);
        assert_eq!(localize(pt, Some("pt")), *pt);
    }
}

#[test]
fn riot_codes_never_become_screen_text_and_the_old_code_templates_are_gone() {
    for (en, pt) in MESSAGES {
        for code in ["authentication_error", "invalid_request", "input-failed", "invalid-credentials", "window-script-failed", "form-not-ready", "window-not-found"] {
            assert!(!en.contains(code) && !pt.contains(code), "{en}");
        }
        assert!(!en.contains("newer Riot Client") && !pt.contains("mais novo"), "{en}");
    }
    assert_eq!(localize("Riot sign-in error: invalid_session", Some("pt")), "Riot sign-in error: invalid_session");
    assert_eq!(localize("Riot refused the sign-in without saying why. Try again in a moment", Some("pt")), "A Riot recusou o login sem dizer o motivo. Tente de novo em instantes");
}

#[test]
fn unknown_texts_pass_through_unchanged() {
    assert_eq!(localize("Something new from Riot", Some("pt")), "Something new from Riot");
    assert_eq!(localize("Game opened", Some("xx")), "Jogo aberto");
}

#[test]
fn tray_and_dialog_texts_exist_in_both_languages() {
    assert_eq!(main_text(None).tray_quit, "Sair");
    assert_eq!(main_text(Some("en")).tray_quit, "Quit");
    assert!(main_text(Some("pt")).update_available.ends_with(main_text(Some("pt")).tray_update_to));
    assert!(main_text(Some("en")).update_available.ends_with(main_text(Some("en")).tray_update_to));
    for text in [main_text(Some("en")), main_text(Some("pt"))] {
        for value in [text.tray_accounts, text.tray_open_riot, text.tray_cancel, text.tray_start_with_windows, text.tray_quit, text.game_failed, text.needs_attention, text.sign_in_failed, text.riot_failed, text.open_failed, text.open_failed_detail, text.understood, text.old_eclipse_open, text.tray_update_checks, text.tray_update_to, text.update_title, text.update_available, text.update_busy, text.update_failed] {
            assert!(!value.is_empty());
        }
    }
}

#[test]
fn every_sign_in_status_and_error_of_the_rust_flow_is_written_in_english_and_translates() {
    let source = fs::read_to_string(eclipse::paths::project_root().join("src-tauri").join("src").join("riot").join("sign_in_flow.rs")).unwrap();
    let literal = Regex::new(r#""([A-Z][^"{}]* [^"{}]*)""#).unwrap();
    let log_only = ["Riot has not renewed the restored session yet"];
    let texts: Vec<String> = literal.captures_iter(&source).map(|found| found[1].to_string()).filter(|text| !log_only.contains(&text.as_str())).collect();
    assert!(texts.len() >= 20, "{texts:?}");
    for text in texts.iter().map(String::as_str).chain([eclipse::riot::CANCELLED]) {
        assert_ne!(localize(text, Some("pt")), text, "{text}");
        assert_eq!(localize(text, Some("en")), text, "{text}");
    }
}

#[test]
fn portuguese_texts_call_the_app_eclipse_and_no_dialog_tells_to_check_the_installation_for_any_reason() {
    for (en, pt) in MESSAGES {
        assert!(!pt.contains("gerenciador"), "{pt}");
        assert!(!en.contains("Set its path in Settings"), "{en}");
    }
    for text in [main_text(Some("pt")), main_text(Some("en"))] {
        for value in [text.open_failed, text.open_failed_detail, text.old_eclipse_open, text.update_busy, text.update_failed] {
            assert!(!value.contains("gerenciador") && !value.contains("installed") && !value.contains("instalado"), "{value}");
        }
    }
    assert_eq!(main_text(Some("pt")).sign_in_failed, "O login não foi concluído");
    assert_eq!(main_text(Some("en")).sign_in_failed, "Sign-in did not finish");
    assert_eq!(main_text(Some("pt")).riot_failed, "Não foi possível abrir a Riot");
    assert_eq!(localize("Eclipse could not open its data folder.", Some("pt")), "O Eclipse não conseguiu abrir a pasta onde guarda os dados.");
    assert_eq!(localize("The Riot Client did not accept the close request", Some("pt")), "O Riot Client não aceitou o pedido para fechar");
}

#[test]
fn the_startup_language_comes_from_the_saved_settings_and_falls_back_to_portuguese() {
    assert_eq!(saved_language(r#"{"accounts":[],"settings":{"language":"en"}}"#), "en");
    assert_eq!(saved_language(r#"{"accounts":[],"settings":{"language":"pt"}}"#), "pt");
    for data in ["", "not json", "{}", r#"{"settings":{}}"#, r#"{"settings":{"language":"fr"}}"#, r#"{"settings":{"language":1}}"#, "[]"] {
        assert_eq!(saved_language(data), "pt", "{data}");
    }
}
