use eclipse::application::language::localize;
use eclipse::application::notices::{certain_reason, clip, error_notice, open_failure_dialog, operation_notice, status_notice, AttentionNotices, Dialog, DialogKind, Notice, APP_NAME, MAX_CHARS, OPENING_BLOCKED};
use eclipse::riot::riot_client::CLIENT_NOT_FOUND;
use eclipse::riot::sign_in_flow::ATTENTION_REASONS;
use serde_json::json;

#[test]
fn a_failed_operation_becomes_a_notice_with_the_translated_title_and_its_own_text() {
    let failed = json!({ "status": "failed", "text": "O jogo não abriu", "step": "launch", "game": "lol" });
    assert_eq!(operation_notice(&failed, Some("pt")), Some(Notice { title: "Não foi possível abrir o jogo".into(), text: "O jogo não abriu".into() }));
    assert_eq!(operation_notice(&failed, Some("en")).unwrap().title, "Could not open the game");
    for other in [json!({ "status": "running", "text": "x" }), json!({ "status": "done", "text": "x" }), json!({}), json!(null)] {
        assert_eq!(operation_notice(&other, Some("pt")), None, "{other}");
    }
    assert_eq!(operation_notice(&json!({ "status": "failed" }), Some("pt")).unwrap().text, "");
}

#[test]
fn the_failure_title_says_whether_the_sign_in_the_game_or_riot_failed() {
    for step in ["prepare", "sign_in", "verify"] {
        for game in ["lol", "val", "riot"] {
            let failed = json!({ "status": "failed", "text": "Usuário ou senha incorretos", "step": step, "game": game });
            assert_eq!(operation_notice(&failed, Some("pt")).unwrap().title, "O login não foi concluído", "{step} {game}");
            assert_eq!(operation_notice(&failed, Some("en")).unwrap().title, "Sign-in did not finish", "{step} {game}");
        }
    }
    let launch = json!({ "status": "failed", "text": "x", "step": "launch", "game": "val" });
    assert_eq!(operation_notice(&launch, Some("pt")).unwrap().title, "Não foi possível abrir o jogo");
    let riot = json!({ "status": "failed", "text": "x", "step": "launch", "game": "riot" });
    assert_eq!(operation_notice(&riot, Some("pt")).unwrap().title, "Não foi possível abrir a Riot");
    assert_eq!(operation_notice(&riot, Some("en")).unwrap().title, "Could not open Riot");
    assert_eq!(operation_notice(&json!({ "status": "failed", "text": "x", "game": "riot" }), Some("pt")).unwrap().title, "Não foi possível abrir a Riot");
    assert_eq!(operation_notice(&json!({ "status": "failed", "text": "x" }), Some("pt")).unwrap().title, "Não foi possível abrir o jogo");
}

#[test]
fn only_a_status_with_a_certain_reason_becomes_a_notice() {
    let attention = json!({ "needsAttention": true, "attentionReason": "two_factor", "text": "Digite o código de 2FA" });
    assert_eq!(status_notice(&attention, Some("pt")), Some(Notice { title: "O login precisa de sua atenção".into(), text: "Digite o código de 2FA".into() }));
    for reason in ["two_factor", "security_check", "account_action", "game_terms", "launch_refused"] {
        assert!(ATTENTION_REASONS.contains(&reason));
        assert!(status_notice(&json!({ "needsAttention": true, "attentionReason": reason, "text": "x" }), Some("pt")).is_some(), "{reason}");
        assert_eq!(certain_reason(&json!({ "attentionReason": reason })), Some(reason));
    }
    for other in [
        json!({ "needsAttention": true, "attentionReason": "unconfirmed", "text": "A Riot ainda não confirmou o login" }),
        json!({ "needsAttention": true, "text": "x" }),
        json!({ "needsAttention": true, "attentionReason": null, "text": "x" }),
        json!({ "needsAttention": true, "attentionReason": "something_new", "text": "x" }),
        json!({ "needsAttention": false, "attentionReason": "two_factor", "text": "x" }),
        json!({ "needsAttention": "true", "attentionReason": "two_factor", "text": "x" }),
        json!({ "text": "Ainda esperando a Riot confirmar o login…" }),
    ] {
        assert_eq!(status_notice(&other, Some("pt")), None, "{other}");
    }
}

#[test]
fn the_same_certain_reason_notifies_once_per_operation_even_with_another_text() {
    let notices = AttentionNotices::default();
    let running = |id: &str| json!({ "id": id, "status": "running", "text": "x" });
    assert_eq!(notices.operation(&running("first"), Some("pt")), None);
    let first = json!({ "needsAttention": true, "attentionReason": "account_action", "text": "Aceite os termos" });
    let again = json!({ "needsAttention": true, "attentionReason": "account_action", "text": "Escolha a região" });
    let other = json!({ "needsAttention": true, "attentionReason": "two_factor", "text": "Digite o código" });
    assert!(notices.status(&first, Some("pt")).is_some());
    assert_eq!(notices.status(&first, Some("pt")), None);
    assert_eq!(notices.status(&again, Some("pt")), None);
    assert!(notices.status(&other, Some("pt")).is_some());
    assert_eq!(notices.status(&other, Some("pt")), None);
    assert_eq!(notices.status(&json!({ "needsAttention": true, "attentionReason": "unconfirmed", "text": "x" }), Some("pt")), None);
    assert_eq!(notices.operation(&running("first"), Some("pt")), None);
    assert_eq!(notices.status(&first, Some("pt")), None);
    let failed = json!({ "id": "first", "status": "failed", "step": "sign_in", "text": "Usuário ou senha incorretos" });
    assert_eq!(notices.operation(&failed, Some("pt")).unwrap().title, "O login não foi concluído");
    assert_eq!(notices.operation(&running("second"), Some("pt")), None);
    assert!(notices.status(&first, Some("pt")).is_some());
    assert_eq!(notices.operation(&running("third"), Some("pt")), None);
    assert!(notices.status(&first, Some("pt")).is_some());
}

#[test]
fn opening_during_a_sign_in_is_information_and_other_reasons_are_errors_with_the_real_reason() {
    let busy = open_failure_dialog(OPENING_BLOCKED, Some("pt"));
    assert_eq!(busy, Dialog { kind: DialogKind::Information, text: "O jogo está sendo aberto. Aguarde ou cancele pela bandeja.".into() });
    assert_eq!(open_failure_dialog(OPENING_BLOCKED, Some("en")).text, OPENING_BLOCKED);
    assert!(!busy.text.contains("instalado"));
    let missing = open_failure_dialog(CLIENT_NOT_FOUND, Some("pt"));
    assert_eq!(missing.kind, DialogKind::Error);
    assert_eq!(missing.text, "Não foi possível abrir as contas no Riot.\n\nRiot Client não encontrado. Instale o Riot Client e abra o Eclipse de novo\n\nTente de novo pelo ícone da bandeja.");
    let english = open_failure_dialog("Could not close the Riot Client", Some("en"));
    assert_eq!(english.text, "Could not open the accounts in Riot.\n\nCould not close the Riot Client\n\nTry again from the tray icon.");
    assert_ne!(localize(OPENING_BLOCKED, Some("pt")), OPENING_BLOCKED);
}

#[test]
fn an_error_carries_the_app_name_and_the_message_in_the_chosen_language() {
    let message = "Could not follow the Riot window. Restart Eclipse.";
    assert_eq!(error_notice(message, Some("pt")), Notice { title: APP_NAME.into(), text: "Não foi possível acompanhar a janela da Riot. Reinicie o Eclipse.".into() });
    assert_eq!(error_notice(message, Some("en")).text, message);
}

#[test]
fn every_text_is_cut_at_240_characters_without_breaking_a_character() {
    let long = "é".repeat(300);
    assert_eq!(clip(&long).chars().count(), MAX_CHARS);
    assert_eq!(operation_notice(&json!({ "status": "failed", "text": long }), None).unwrap().text.chars().count(), MAX_CHARS);
    assert_eq!(status_notice(&json!({ "needsAttention": true, "attentionReason": "two_factor", "text": long }), None).unwrap().text.chars().count(), MAX_CHARS);
    assert_eq!(error_notice(&long, None).text.chars().count(), MAX_CHARS);
    assert_eq!(clip("curto"), "curto");
}
