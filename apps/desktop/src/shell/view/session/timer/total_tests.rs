#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

fn failed(state: &mut State, now: f64) {
    assert!(matches!(state.step(Event::Read { history: None, now }), Effect::None));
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
    state.step(Event::Read { history: Some(History { turns, compactions: Vec::new() }), now: 13.0 });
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

fn compaction(id: &str, at: i64) -> Compacted {
    Compacted { id: id.into(), at }
}

#[test]
fn the_loaded_transcript_adds_its_compactions_once() {
    let mut history = History {
        turns: vec![TurnTime { sent: 10, done: 20 }, TurnTime { sent: 30, done: 40 }],
        compactions: vec![compaction("a", 5), compaction("b", 35)],
    };
    let tail = Tail {
        lead: 0,
        turns: vec![TurnTime { sent: 30, done: 40 }],
        compactions: vec![compaction("a", 5), compaction("b", 35), compaction("c", 45)],
    };
    tail.merge_into(&mut history);
    assert_eq!(compacted(&history, i64::MAX), 3);
    // Under a staged revert, those after its boundary do not count.
    assert_eq!(compacted(&history, 30), 1);
}
