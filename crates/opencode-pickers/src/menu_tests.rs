use super::{CloseReason, EntryFocus, Effect, Event, Gesture, SEARCH_KEY, State, step};
use crate::Kind;

fn rows() -> Vec<String> {
    ["build", "plan", "skill:review"].map(String::from).to_vec()
}

fn open(state: &mut State, searchable: bool) -> Effect {
    let items = rows();
    step(state, Event::Open { kind: Kind::Agent, gesture: Gesture::Keyboard(EntryFocus::First), items: &items, searchable })
}

#[test]
fn a_searchable_menu_keeps_the_focus_in_its_field() {
    let mut state = State::Closed;
    assert!(matches!(open(&mut state, true), Effect::Focus { key, .. } if key == SEARCH_KEY));
    let items = rows();
    assert_eq!(step(&mut state, Event::Step { step: 1, items: &items }), Effect::Scroll("plan".into()));
    assert_eq!(step(&mut state, Event::Hover("build".into())), Effect::None);
    assert_eq!(state.menu_active(), Some("build"));
}

#[test]
fn a_query_lights_its_first_row() {
    let mut state = State::Closed;
    open(&mut state, true);
    let items = vec!["skill:review".to_owned()];
    step(&mut state, Event::Query { text: "rev", items: &items });
    assert_eq!(state.menu_active(), Some("skill:review"));
    step(&mut state, Event::Query { text: "", items: &rows() });
    assert_eq!(state.menu_active(), None);
}

#[test]
fn an_inserted_pick_gives_the_composer_the_focus() {
    let mut state = State::Closed;
    open(&mut state, true);
    assert_eq!(step(&mut state, Event::Close(CloseReason::Inserted)), Effect::FocusComposer);
}

#[test]
fn a_plain_menu_focuses_its_rows() {
    let mut state = State::Closed;
    open(&mut state, false);
    let items = rows();
    assert!(matches!(step(&mut state, Event::Step { step: 1, items: &items }), Effect::Focus { .. }));
}
