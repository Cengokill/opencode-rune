//! The rewrite of a draft prompt as an explicit state machine: asked, checked against its length
//! limit (and asked again when over), then undone or left behind by the next edit. Effects are
//! returned for the host to run.

use opencode_ui::prompt_history::Entry;

use crate::prompt::{self, Level};

/// The draft's shortest text (in characters, trimmed) that is worth a rewrite.
pub const MIN_CHARS: usize = 15;

/// Requests for one rewrite: the first, then two more when the answer is too long.
pub const TRIES: u8 = 3;

/// Whether the draft `text` can be rewritten: long enough, and not a command.
pub fn rewritable(text: &str) -> bool {
    // Stops at the last character needed: this runs on every toolbar pass, however long the draft.
    !text.trim_start().starts_with('/') && text.trim().chars().nth(MIN_CHARS - 1).is_some()
}

#[derive(Clone, Debug, Default)]
pub enum State {
    /// Nothing asked, or the rewrite was left behind.
    #[default]
    Idle,
    /// The model was asked about draft `key`; the answer awaited is `attempt`'s.
    Rewriting(Box<Pending>),
    /// The draft `key` shows the model's `shown`; `original` is what it was.
    Rewritten { key: String, shown: String, original: Entry, caret: usize },
}

#[derive(Clone, Debug)]
pub struct Pending {
    pub key: String,
    pub attempt: u64,
    /// Which request of [`TRIES`] is out.
    pub tried: u8,
    pub level: Level,
    pub history: String,
    /// What the composer holds while the model answers.
    pub before: String,
    /// The user's own draft, which `before` differs from when it is an earlier rewrite.
    pub original: Entry,
    pub caret: usize,
}

impl Pending {
    fn prompt(&self, over: Option<usize>) -> String {
        prompt::ask(&self.original.text, self.level, &self.history, over)
    }

    /// Where a rewrite that gave nothing leaves the draft: as it was before.
    fn given_up(self) -> State {
        if self.before == self.original.text {
            State::Idle
        } else {
            State::Rewritten { key: self.key, shown: self.before, original: self.original, caret: self.caret }
        }
    }
}

pub enum Event<'a> {
    /// A level was asked for on draft `key`, holding `entry` with the caret at `caret`.
    Start { key: String, entry: Entry, caret: usize, level: Level, history: String, attempt: u64 },
    /// The button was pressed while the model answers.
    Cancel,
    /// The button was pressed on a rewritten draft: give the original back.
    Restore,
    /// The model answered `attempt`; the shown draft's text is `now`, and `holds` says whether the
    /// rewrite's draft is still the one shown. `next` numbers a further request.
    Replied { attempt: u64, result: Result<String, String>, holds: bool, now: &'a str, next: u64 },
    /// What the composer shows: draft `key` (none when no draft is), holding `text`.
    Seen { key: Option<&'a str>, text: &'a str },
}

#[derive(Debug, PartialEq)]
pub enum Failure {
    /// Every answer was over the level's limit.
    TooLong(Level),
    /// The model answered with nothing.
    Empty,
    /// The server could not answer; the text says why.
    Server(String),
}

#[derive(Debug, PartialEq)]
pub enum Effect {
    /// Ask the model, as answer number `attempt`.
    Send { attempt: u64, prompt: String },
    /// Put the model's text in the shown draft, keeping the mentions of `original` it still holds.
    Apply { text: String, original: Entry },
    /// Put the original back in the shown draft.
    Restore { entry: Entry, caret: usize },
    Fail(Failure),
}

impl State {
    /// Whether a rewrite is out for the draft `key`.
    pub fn asks(&self, key: &str) -> bool {
        matches!(self, State::Rewriting(p) if p.key == key)
    }

    /// Whether `Seen` would end the rewrite: its draft was edited. Another draft on screen ends
    /// nothing, so the request and the way back are still there on return.
    pub fn stale(&self, key: Option<&str>, text: &str) -> bool {
        match self {
            State::Idle => false,
            State::Rewriting(p) => key == Some(p.key.as_str()) && p.before != text,
            State::Rewritten { key: k, shown, .. } => key == Some(k.as_str()) && shown != text,
        }
    }

    pub fn step(&mut self, event: Event<'_>) -> Option<Effect> {
        match (std::mem::take(self), event) {
            (state, Event::Start { key, entry, caret, level, history, attempt }) => {
                // Asked again from a rewrite of this draft: it starts over from the user's words.
                let before = entry.text.clone();
                let (original, caret) = match state {
                    State::Rewritten { key: k, shown, original, caret: c } if k == key && shown == before => (original, c),
                    State::Rewriting(p) if p.key == key => {
                        *self = State::Rewriting(p);
                        return None;
                    }
                    _ => (entry, caret),
                };
                if !rewritable(&original.text) {
                    return None;
                }
                let pending = Pending { key, attempt, tried: 1, level, history, before, original, caret };
                let prompt = pending.prompt(None);
                *self = State::Rewriting(Box::new(pending));
                Some(Effect::Send { attempt, prompt })
            }
            (State::Rewriting(p), Event::Cancel) => {
                *self = p.given_up();
                None
            }
            (State::Rewritten { original, caret, .. }, Event::Restore) => Some(Effect::Restore { entry: original, caret }),
            (State::Rewriting(mut p), Event::Replied { attempt, result, holds, now, next }) if attempt == p.attempt => {
                if !holds || now != p.before {
                    return None;
                }
                let text = match result {
                    Ok(text) => text.trim().to_owned(),
                    Err(why) => {
                        *self = p.given_up();
                        return Some(Effect::Fail(Failure::Server(why)));
                    }
                };
                if text.is_empty() {
                    *self = p.given_up();
                    return Some(Effect::Fail(Failure::Empty));
                }
                let got = prompt::length(&text);
                if got <= prompt::limit(&p.original.text, p.level) {
                    let original = p.original.clone();
                    *self = State::Rewritten { key: p.key, shown: text.clone(), original: p.original, caret: p.caret };
                    Some(Effect::Apply { text, original })
                } else if p.tried < TRIES {
                    p.tried += 1;
                    p.attempt = next;
                    let prompt = p.prompt(Some(got));
                    *self = State::Rewriting(p);
                    Some(Effect::Send { attempt: next, prompt })
                } else {
                    let level = p.level;
                    *self = p.given_up();
                    Some(Effect::Fail(Failure::TooLong(level)))
                }
            }
            (state, Event::Seen { key, text }) => {
                if !state.stale(key, text) {
                    *self = state;
                }
                None
            }
            (state, _) => {
                *self = state;
                None
            }
        }
    }
}

#[cfg(test)]
#[path = "machine_tests.rs"]
mod tests;
