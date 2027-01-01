//! Rewrite the draft prompt: a split button in the composer asks a model, off the conversation, to
//! restate what the user typed at one of three levels, and puts the answer in the composer before
//! anything is sent. An answer over its level's length limit is asked again, then refused. The same
//! button cancels a request and puts the original back.

#![forbid(unsafe_code)]

mod level;
mod machine;
mod mentions;
pub mod prompt;
mod view;

use opencode_ui::prompt_history::Entry;
use rune::{TextEdit, Tx};

pub use level::Choice;
pub use machine::{Failure, MIN_CHARS, State, TRIES, rewritable};
pub use mentions::keep;
pub use prompt::{Level, Who};
pub use view::{WIDTH, toolbar};
use machine::{Effect, Event};

/// A window's rewrite: where it stands, the level asked for, and the number of the last request.
#[derive(Default)]
pub struct Rewrite {
    state: State,
    choice: Choice,
    asked: u64,
}

impl Rewrite {
    pub fn state(&self) -> &State {
        &self.state
    }

    /// The level a press of the button asks for.
    pub fn level(&self) -> Level {
        self.choice.level()
    }

    /// Whether the shown draft is read-only: the model is answering about it.
    pub fn locks(&self, shown: Option<&str>) -> bool {
        shown.is_some_and(|key| self.state.asks(key))
    }

    /// Whether a frame has something to do: the saved level to read, or an edited rewrite to end.
    pub fn due(&self, shown: Option<&str>, text: &str) -> bool {
        self.choice.unread() || self.state.stale(shown, text)
    }
}

pub trait RewriteHost {
    fn rewrite(&self) -> &Rewrite;
    fn rewrite_mut(&mut self) -> &mut Rewrite;
    /// The key of the draft the composer shows, if it shows one.
    fn rewrite_key(&self) -> Option<String>;
    fn rewrite_draft(&self) -> &TextEdit;
    /// The latest messages of the conversation the draft goes to, oldest first.
    fn rewrite_messages(&self) -> Vec<(Who, String)>;
    /// Whether what the user chooses is saved (not in a fixture).
    fn rewrite_persists(&self) -> bool;
    /// Asks a model for the rewrite and, when it answers, calls [`replied`] with `attempt`.
    fn rewrite_ask(&mut self, attempt: u64, prompt: String);
    /// Replaces the shown draft with `entry`, keeping its undo history.
    fn rewrite_apply(&mut self, entry: &Entry, tx: &mut Tx);
    /// Puts `entry` back in the shown draft, the caret at `caret`.
    fn rewrite_put(&mut self, entry: &Entry, caret: usize, tx: &mut Tx);
    /// Says that the rewrite failed.
    fn rewrite_fail(&mut self, failure: Failure);
    /// A rewrite reached the composer.
    fn rewrite_done(&mut self) {}
}

/// The main button was pressed: rewrite at the chosen level, cancel, or put the original back.
pub fn press(host: &mut dyn RewriteHost, tx: &mut Tx) {
    let Some(key) = host.rewrite_key() else { return };
    let event = match host.rewrite().state() {
        State::Rewriting(p) if p.key == key => Event::Cancel,
        State::Rewritten { key: k, .. } if *k == key => Event::Restore,
        _ => {
            let level = host.rewrite().level();
            return start(host, level, tx);
        }
    };
    let effect = host.rewrite_mut().state.step(event);
    run(host, effect, tx);
}

/// A level was picked in the menu: remember it, and rewrite at that level.
pub fn pick(host: &mut dyn RewriteHost, level: Level, tx: &mut Tx) {
    let persists = host.rewrite_persists();
    host.rewrite_mut().choice.set(level, persists);
    start(host, level, tx);
}

fn start(host: &mut dyn RewriteHost, level: Level, tx: &mut Tx) {
    let Some(key) = host.rewrite_key() else { return };
    let draft = host.rewrite_draft();
    let (entry, caret) = (Entry::of(draft), draft.range().1.min(draft.text.len()));
    let history = prompt::history(&host.rewrite_messages());
    let attempt = host.rewrite().asked + 1;
    let effect = host.rewrite_mut().state.step(Event::Start { key, entry, caret, level, history, attempt });
    run(host, effect, tx);
}

/// The model answered `attempt` with `result`, about the draft `key`.
pub fn replied(host: &mut dyn RewriteHost, attempt: u64, result: Result<String, String>, key: &str, tx: &mut Tx) {
    let holds = host.rewrite_key().as_deref() == Some(key);
    let now = host.rewrite_draft().text.clone();
    let next = host.rewrite().asked + 1;
    let effect = host.rewrite_mut().state.step(Event::Replied { attempt, result, holds, now: &now, next });
    run(host, effect, tx);
}

/// Once a frame, when [`Rewrite::due`], and before a send: reads the saved level, and ends a
/// rewrite whose draft was edited.
pub fn seen(host: &mut dyn RewriteHost) {
    let persists = host.rewrite_persists();
    let key = host.rewrite_key();
    let text = host.rewrite_draft().text.clone();
    let rewrite = host.rewrite_mut();
    rewrite.choice.hydrate(persists);
    if rewrite.state.stale(key.as_deref(), &text) {
        rewrite.state.step(Event::Seen { key: key.as_deref(), text: &text });
    }
}

fn run(host: &mut dyn RewriteHost, effect: Option<Effect>, tx: &mut Tx) {
    match effect {
        Some(Effect::Send { attempt, prompt }) => {
            host.rewrite_mut().asked = attempt;
            host.rewrite_ask(attempt, prompt);
        }
        Some(Effect::Apply { text, original }) => {
            host.rewrite_apply(&keep(&original, text), tx);
            host.rewrite_done();
        }
        Some(Effect::Restore { entry, caret }) => host.rewrite_put(&entry, caret, tx),
        Some(Effect::Fail(failure)) => host.rewrite_fail(failure),
        None => {}
    }
}
