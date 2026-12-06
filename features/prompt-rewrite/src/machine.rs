//! The rewrite of a draft prompt as an explicit state machine: asked once, answered once, then
//! undone or left behind by the next edit. Effects are returned for the host to run.

use opencode_ui::prompt_history::Entry;

use crate::prompt;

/// The draft's shortest text (in characters, trimmed) that is worth a rewrite.
pub const MIN_CHARS: usize = 15;

/// Whether `text` is long enough to rewrite.
pub fn long_enough(text: &str) -> bool {
    text.trim().chars().count() >= MIN_CHARS
}

#[derive(Clone, Debug, Default)]
pub enum State {
    /// Nothing asked, or the rewrite was left behind.
    #[default]
    Idle,
    /// The model was asked about `asked`, the text of draft `key`; its answer is `attempt`'s.
    Rewriting { key: String, attempt: u64, asked: String, original: Entry, caret: usize },
    /// The draft `key` shows the model's `shown`; `original` is what it was.
    Rewritten { key: String, shown: String, original: Entry, caret: usize },
}

pub enum Event<'a> {
    /// The button was pressed on draft `key`, holding `entry` with the caret at `caret`.
    Press { key: String, entry: Entry, caret: usize, attempt: u64 },
    /// The model answered `attempt`; the shown draft's text is `now`, and `holds` says whether
    /// draft `key` is still the one shown.
    Replied { attempt: u64, result: Result<String, String>, holds: bool, now: &'a str },
    /// What the composer shows: draft `key` (none when no draft is), holding `text`.
    Seen { key: Option<&'a str>, text: &'a str },
}

#[derive(Debug, PartialEq)]
pub enum Effect {
    /// Ask the model, as answer number `attempt`.
    Send { attempt: u64, prompt: String },
    /// Put the model's text in the shown draft.
    Apply(String),
    /// Put the original back in the shown draft.
    Restore { entry: Entry, caret: usize },
    /// The model could not answer; `why` says so.
    Fail(String),
}

impl State {
    /// Whether a rewrite is out for the draft `key`.
    pub fn asks(&self, key: &str) -> bool {
        matches!(self, State::Rewriting { key: k, .. } if k == key)
    }

    /// Whether `Seen` would end the rewrite: the draft it shows is no longer the model's.
    pub fn stale(&self, key: Option<&str>, text: &str) -> bool {
        matches!(self, State::Rewritten { key: k, shown, .. } if key != Some(k.as_str()) || shown != text)
    }

    pub fn step(&mut self, event: Event<'_>) -> Option<Effect> {
        match (std::mem::take(self), event) {
            (State::Idle, Event::Press { key, entry, caret, attempt }) => {
                if !long_enough(&entry.text) {
                    return None;
                }
                let prompt = prompt::ask(&entry.text);
                *self = State::Rewriting { key, attempt, asked: entry.text.clone(), original: entry, caret };
                Some(Effect::Send { attempt, prompt })
            }
            (State::Rewritten { original, caret, .. }, Event::Press { .. }) => Some(Effect::Restore { entry: original, caret }),
            (State::Rewriting { key, attempt, asked, original, caret }, Event::Replied { attempt: got, result, holds, now }) if got == attempt => {
                match result {
                    Ok(text) if holds && now == asked => {
                        *self = State::Rewritten { key, shown: text.clone(), original, caret };
                        Some(Effect::Apply(text))
                    }
                    Ok(_) => None,
                    Err(why) => Some(Effect::Fail(why)),
                }
            }
            (State::Rewritten { key, shown, original, caret }, Event::Seen { key: seen, text }) if seen == Some(key.as_str()) && text == shown => {
                *self = State::Rewritten { key, shown, original, caret };
                None
            }
            (State::Rewritten { .. }, Event::Seen { .. }) => None,
            (other, _) => {
                *self = other;
                None
            }
        }
    }
}
