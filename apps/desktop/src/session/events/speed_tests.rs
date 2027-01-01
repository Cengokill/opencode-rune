//! Both ways a delta is taken count its characters for the live speed beside Working.

use opencode_kit::client::{DeltaKind, StreamDelta};
use serde_json::json;

use super::*;

fn delta(kind: DeltaKind, text: &str) -> StreamDelta {
    StreamDelta {
        kind,
        session_id: "ses_a".to_owned(),
        assistant_message_id: "msg_a".to_owned(),
        ordinal: None,
        part_id: None,
        delta: text.to_owned(),
        location: None,
        hub_at_us: None,
    }
}

#[test]
fn a_zero_dom_delta_counts_its_text_and_thoughts() {
    // The live stream's path: the speed once read only the generic event, and showed nothing.
    assert_eq!(Done::for_delta(&delta(DeltaKind::Text, "Bonjour")).streamed_chars, 7);
    assert_eq!(Done::for_delta(&delta(DeltaKind::Reasoning, "réfléchi")).streamed_chars, 8);
}

#[test]
fn a_generic_event_counts_the_same() {
    let data = json!({ "sessionID": "ses_a", "delta": "réfléchi" });
    assert_eq!(streamed_chars("session.text.delta", &data), 8);
    assert_eq!(streamed_chars("session.reasoning.delta", &data), 8);
}

#[test]
fn other_events_count_nothing() {
    let data = json!({ "delta": "Bonjour" });
    assert_eq!(streamed_chars("session.tool.progress", &data), 0);
    assert_eq!(streamed_chars("session.step.streamed", &data), 0);
    assert_eq!(streamed_chars("session.text.delta", &json!({})), 0);
}
