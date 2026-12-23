//! What a stream event adds to the live speed beside Working (Cengokill's fork). The estimate is
//! read from the streamed characters, on both ways an event is taken: the zero-DOM
//! `Incoming::Delta` frame of a live stream, and the generic `Incoming::Event`.

use opencode_kit::client::StreamDelta;
use serde_json::Value;

use super::Done;

/// The characters of reply text or thoughts in a generic event; none for any other event.
pub(super) fn streamed_chars(ty: &str, data: &Value) -> usize {
    if !matches!(ty, "session.text.delta" | "session.reasoning.delta") {
        return 0;
    }
    data["delta"].as_str().map_or(0, |delta| delta.chars().count())
}

impl Done {
    /// What a zero-DOM delta changed before the transcript takes it: the characters it streamed.
    pub(super) fn for_delta(delta: &StreamDelta) -> Done {
        Done { streamed_chars: delta.delta.chars().count(), ..Done::default() }
    }
}

#[cfg(test)]
#[path = "speed_tests.rs"]
mod tests;
