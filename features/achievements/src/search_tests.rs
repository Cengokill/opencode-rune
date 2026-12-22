#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{Search, SearchEffect, SearchEvent, search};
use crate::catalog::{Achievement, all, find};
use crate::record::Record;
use crate::tree::{Seen, seen};

fn words(a: &Achievement) -> (&'static str, &'static str) {
    match a.id {
        "hello" => ("Première ligne", "Envoyer un message."),
        "image" => ("Mille mots", "Envoyer une image."),
        _ if a.secret => ("Secret gardé", "Chut."),
        _ => ("", ""),
    }
}

fn ids(found: Vec<usize>) -> Vec<&'static str> {
    found.into_iter().map(|at| all()[at].id).collect()
}

#[test]
fn case_and_accents_are_ignored() {
    let record = Record::default();
    assert_eq!(ids(search(&record, "  PREMIERE ", words)), ["hello"]);
    assert_eq!(ids(search(&record, "envoyer", words)), ["hello"]);
    let record = Record::sample(&["hello"], &[], 1);
    assert_eq!(ids(search(&record, "envoyer", words)), ["hello", "image"]);
}

#[test]
fn an_empty_query_finds_nothing() {
    assert!(search(&Record::default(), "  ", words).is_empty());
}

#[test]
fn a_secret_is_found_only_once_earned() {
    assert!(search(&Record::default(), "secret", words).is_empty());
    let secret = all().iter().find(|a| a.secret).unwrap().id;
    let record = Record::sample(&[secret], &[], 1);
    assert_eq!(search(&record, "secret", words), [find(secret).unwrap()]);
}

#[test]
fn typing_moving_and_submitting() {
    let mut state = Search::default();
    state.step(SearchEvent::Typed("a"));
    let results = [3, 5];
    assert_eq!(state.step(SearchEvent::Move { by: -1, results: &results }), SearchEffect::Show(5));
    assert_eq!(state.step(SearchEvent::Move { by: 1, results: &results }), SearchEffect::Show(3));
    assert_eq!(state.step(SearchEvent::Submit { results: &results }), SearchEffect::Open(3));
    assert_eq!(state, Search::Idle);
}

#[test]
fn clearing_and_empty_results() {
    let mut state = Search::default();
    assert_eq!(state.step(SearchEvent::Clear), SearchEffect::Empty);
    state.step(SearchEvent::Typed("zz"));
    assert_eq!(state.step(SearchEvent::Submit { results: &[] }), SearchEffect::None);
    assert_eq!(state.step(SearchEvent::Clear), SearchEffect::Empty);
    state.step(SearchEvent::Typed("a"));
    state.step(SearchEvent::Typed(" "));
    assert_eq!(state, Search::Idle);
    // The field still holds the spaces: clearing must empty it.
    assert_eq!(state.step(SearchEvent::Clear), SearchEffect::Empty);
}

#[test]
fn only_what_the_page_names_is_found() {
    let record = Record::default();
    let everything = |_: &Achievement| ("x", "");
    let found = search(&record, "x", everything);
    let drawn: Vec<usize> = (0..all().len()).filter(|&at| seen(&record, at).named()).collect();
    assert_eq!(found, drawn);
    assert!((0..all().len()).any(|at| seen(&record, at) == Seen::Glimpse && !found.contains(&at)));
}
