//! Rewrite the draft prompt: a button in the composer's toolbar asks a model, off the
//! conversation, to restate what the user typed so the agent understands it better, and puts the
//! answer in the composer before anything is sent. The same button then puts the original back.
//! It is grey while the draft is too short to be worth it, and the composer stays read-only while
//! the model answers.

#![forbid(unsafe_code)]

mod machine;
mod prompt;
mod view;

use opencode_ui::prompt_history::Entry;
use rune::{TextEdit, Tx};

pub use machine::{MIN_CHARS, State, long_enough};
pub use view::toolbar;
use machine::{Effect, Event};

/// A window's rewrite: where it stands, and the number of the next answer to ask for.
#[derive(Default)]
pub struct Rewrite {
    state: State,
    asked: u64,
}

impl Rewrite {
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Whether the shown draft is read-only: the model is answering about it.
    pub fn locks(&self, shown: Option<&str>) -> bool {
        shown.is_some_and(|key| self.state.asks(key))
    }

    /// Whether the shown draft left the rewrite behind (it was edited, or another draft shows).
    pub fn stale(&self, shown: Option<&str>, text: &str) -> bool {
        self.state.stale(shown, text)
    }
}

pub trait RewriteHost {
    fn rewrite(&self) -> &Rewrite;
    fn rewrite_mut(&mut self) -> &mut Rewrite;
    /// The key of the draft the composer shows, if it shows one.
    fn rewrite_key(&self) -> Option<String>;
    fn rewrite_draft(&self) -> &TextEdit;
    /// Asks a model for the rewrite and, when it answers, calls [`replied`] with `attempt`.
    fn rewrite_ask(&mut self, attempt: u64, prompt: String);
    /// Replaces the shown draft's text, keeping its undo history.
    fn rewrite_apply(&mut self, text: &str, tx: &mut Tx);
    /// Puts `entry` back in the shown draft.
    fn rewrite_put(&mut self, entry: &Entry, caret: usize, tx: &mut Tx);
    /// Says that the rewrite failed, with the reason.
    fn rewrite_fail(&mut self, why: &str);
}

/// The button was pressed: start a rewrite, or put the original back.
pub fn press(host: &mut dyn RewriteHost, tx: &mut Tx) {
    let Some(key) = host.rewrite_key() else { return };
    let draft = host.rewrite_draft();
    let (entry, caret) = (Entry::of(draft), draft.range().1.min(draft.text.len()));
    let attempt = host.rewrite().asked + 1;
    let effect = host.rewrite_mut().state.step(Event::Press { key, entry, caret, attempt });
    if matches!(effect, Some(Effect::Send { .. })) {
        host.rewrite_mut().asked = attempt;
    }
    run(host, effect, tx);
}

/// The model answered `attempt` with `result`.
pub fn replied(host: &mut dyn RewriteHost, attempt: u64, result: Result<String, String>, key: &str, tx: &mut Tx) {
    let holds = host.rewrite_key().as_deref() == Some(key);
    let now = host.rewrite_draft().text.clone();
    let effect = host.rewrite_mut().state.step(Event::Replied { attempt, result, holds, now: &now });
    run(host, effect, tx);
}

/// Once a frame: a rewrite ends when the draft it made is edited or left.
pub fn seen(host: &mut dyn RewriteHost) {
    let key = host.rewrite_key();
    if host.rewrite().stale(key.as_deref(), &host.rewrite_draft().text) {
        let text = host.rewrite_draft().text.clone();
        host.rewrite_mut().state.step(Event::Seen { key: key.as_deref(), text: &text });
    }
}

fn run(host: &mut dyn RewriteHost, effect: Option<Effect>, tx: &mut Tx) {
    match effect {
        Some(Effect::Send { attempt, prompt }) => host.rewrite_ask(attempt, prompt),
        Some(Effect::Apply(text)) => host.rewrite_apply(&text, tx),
        Some(Effect::Restore { entry, caret }) => host.rewrite_put(&entry, caret, tx),
        Some(Effect::Fail(why)) => host.rewrite_fail(&why),
        None => {}
    }
}
