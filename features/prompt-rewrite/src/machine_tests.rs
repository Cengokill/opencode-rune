#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;

const DRAFT: &str = "répare le bouton";

fn entry(text: &str) -> Entry {
    Entry { text: text.to_owned(), pills: Vec::new() }
}

fn start(state: &mut State, text: &str, level: Level, attempt: u64) -> Option<Effect> {
    state.step(Event::Start { key: "a".to_owned(), entry: entry(text), caret: 0, level, history: String::new(), attempt })
}

fn reply(state: &mut State, attempt: u64, result: Result<&str, &str>, now: &str) -> Option<Effect> {
    let result = result.map(str::to_owned).map_err(str::to_owned);
    state.step(Event::Replied { attempt, result, holds: true, now, next: attempt + 1 })
}

#[test]
fn a_short_draft_or_a_command_is_not_sent() {
    assert!(!rewritable("trop court"));
    assert!(!rewritable("/compact avec des mots en plus"));
    let mut state = State::Idle;
    assert_eq!(start(&mut state, "trop court", Level::Medium, 1), None);
    assert!(matches!(state, State::Idle));
}

#[test]
fn an_answer_within_the_limit_is_applied_and_can_be_undone() {
    let mut state = State::Idle;
    assert!(matches!(start(&mut state, DRAFT, Level::Low, 1), Some(Effect::Send { attempt: 1, .. })));
    assert!(state.asks("a"));
    let applied = reply(&mut state, 1, Ok("  Répare le bouton.  "), DRAFT);
    assert_eq!(applied, Some(Effect::Apply { text: "Répare le bouton.".to_owned(), original: entry(DRAFT) }));
    assert_eq!(state.step(Event::Restore), Some(Effect::Restore { entry: entry(DRAFT), caret: 0 }));
    assert!(matches!(state, State::Idle));
}

#[test]
fn a_too_long_answer_is_asked_again_twice_then_refused() {
    let long = "x".repeat(prompt::limit(DRAFT, Level::Low) + 1);
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Low, 1);
    for attempt in 1..TRIES as u64 {
        let again = reply(&mut state, attempt, Ok(&long), DRAFT);
        assert!(matches!(again, Some(Effect::Send { attempt: a, .. }) if a == attempt + 1));
    }
    assert_eq!(reply(&mut state, TRIES as u64, Ok(&long), DRAFT), Some(Effect::Fail(Failure::TooLong(Level::Low))));
    assert!(matches!(state, State::Idle));
}

#[test]
fn an_answer_of_exactly_the_limit_is_accepted() {
    let exact = "x".repeat(prompt::limit(DRAFT, Level::Low));
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Low, 1);
    assert!(matches!(reply(&mut state, 1, Ok(&exact), DRAFT), Some(Effect::Apply { .. })));
}

#[test]
fn a_blank_answer_is_refused_and_the_draft_kept() {
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Low, 1);
    assert_eq!(reply(&mut state, 1, Ok("  "), DRAFT), Some(Effect::Fail(Failure::Empty)));
    assert!(matches!(state, State::Idle));
}

#[test]
fn a_server_error_is_not_retried() {
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Medium, 1);
    assert_eq!(reply(&mut state, 1, Err("boom"), DRAFT), Some(Effect::Fail(Failure::Server("boom".to_owned()))));
    assert!(matches!(state, State::Idle));
}

#[test]
fn a_cancelled_or_outdated_answer_is_ignored() {
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Medium, 1);
    assert_eq!(state.step(Event::Cancel), None);
    assert_eq!(reply(&mut state, 1, Ok("Répare-le."), DRAFT), None);
    start(&mut state, DRAFT, Level::Medium, 2);
    assert_eq!(reply(&mut state, 1, Ok("Répare-le."), DRAFT), None);
    assert!(state.asks("a"));
    assert_eq!(reply(&mut state, 2, Ok("Répare-le."), "un autre texte"), None);
    assert!(matches!(state, State::Idle));
}

#[test]
fn another_level_starts_over_from_the_users_words() {
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Low, 1);
    reply(&mut state, 1, Ok("Répare le bouton."), DRAFT);
    let Some(Effect::Send { prompt, .. }) = start(&mut state, "Répare le bouton.", Level::High, 2) else { panic!("not sent") };
    assert!(prompt.contains(&format!("<draft>\n{DRAFT}\n</draft>")));
    // Cancelled: the earlier rewrite still shows, and still leads back to the original.
    state.step(Event::Cancel);
    assert_eq!(state.step(Event::Restore), Some(Effect::Restore { entry: entry(DRAFT), caret: 0 }));
}

#[test]
fn an_edit_leaves_the_rewrite_behind() {
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Low, 1);
    reply(&mut state, 1, Ok("Répare le bouton."), DRAFT);
    assert!(!state.stale(Some("a"), "Répare le bouton."));
    assert!(state.stale(Some("a"), "Répare le bouton !"));
    state.step(Event::Seen { key: Some("a"), text: "Répare le bouton !" });
    assert!(matches!(state, State::Idle));
}

#[test]
fn an_edit_during_the_request_ends_it_at_once() {
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Low, 1);
    assert!(!state.stale(Some("a"), DRAFT));
    state.step(Event::Seen { key: Some("a"), text: "répare le bouton\n" });
    assert!(matches!(state, State::Idle));
}

#[test]
fn another_draft_on_screen_keeps_the_request_and_the_way_back() {
    let mut state = State::Idle;
    start(&mut state, DRAFT, Level::Low, 1);
    state.step(Event::Seen { key: Some("b"), text: "autre" });
    assert!(state.asks("a"));
    reply(&mut state, 1, Ok("Répare le bouton."), DRAFT);
    state.step(Event::Seen { key: Some("b"), text: "autre" });
    state.step(Event::Seen { key: None, text: "" });
    assert_eq!(state.step(Event::Restore), Some(Effect::Restore { entry: entry(DRAFT), caret: 0 }));
}
