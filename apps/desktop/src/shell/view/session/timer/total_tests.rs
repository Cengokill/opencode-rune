#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

fn failed(state: &mut State, now: f64) {
    assert!(matches!(state.step(Event::Read { turns: None, now }), Effect::None));
}

#[test]
fn a_failed_read_is_tried_again_while_the_session_stays_shown() {
    let mut state = State::Reading { failures: 0 };
    failed(&mut state, 10.0);
    assert!(matches!(state.step(Event::Tick { now: 10.5 }), Effect::None));
    assert!(matches!(state.step(Event::Tick { now: 11.0 }), Effect::Read));
    // The wait doubles with each failure.
    failed(&mut state, 11.0);
    assert!(matches!(state.step(Event::Tick { now: 12.5 }), Effect::None));
    assert!(matches!(state.step(Event::Tick { now: 13.0 }), Effect::Read));
    let turns = vec![TurnTime { sent: 1, done: 2 }];
    state.step(Event::Read { turns: Some(turns), now: 13.0 });
    assert!(matches!(state, State::Known { .. }));
    assert!(matches!(state.step(Event::Tick { now: 99.0 }), Effect::None));
}

#[test]
fn showing_the_session_again_reads_at_once_and_the_wait_is_capped() {
    let mut state = State::Reading { failures: 40 };
    failed(&mut state, 0.0);
    assert!(matches!(state, State::Failed { retry_at, .. } if retry_at == 30.0));
    assert!(matches!(state.step(Event::Reshown), Effect::Read));
    assert!(matches!(state, State::Reading { failures: 0 }));
}
