//! What the person does in the app, reported where it happens.

use opencode_feature_achievements::{End, Now, Sent, Signal};
use opencode_kit::model::ModelRef;
use opencode_kit::prompt::Prompt;
use opencode_kit::quote::PromptComment;
use rune::{KeyEvent, Tx};

use std::cell::RefCell;

use super::store;
use crate::App;
use crate::pickers::PickerHost as _;

/// The server's agent for plan mode (`packages/core/src/plugin/plan.ts`).
const PLAN: &str = "plan";

/// What happened where no window is at hand; the next tick counts it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    Did(&'static str),
    SideQuestion,
    /// An MCP server connected, or no longer is.
    McpMoved,
}

thread_local! {
    static HINTS: RefCell<Vec<Hint>> = const { RefCell::new(Vec::new()) };
}

/// Keeps `hint` for the next tick.
pub fn hint(hint: Hint) {
    HINTS.with_borrow_mut(|hints| {
        if hints.len() < 16 && !hints.contains(&hint) {
            hints.push(hint);
        }
    });
}

/// A plugin asks the server for something: a side question (`plugins/btw`), a code to pair a
/// phone with (`plugins/pairing`).
pub fn requested(method: &str, path: &str) {
    if !method.eq_ignore_ascii_case("POST") {
        return;
    }
    if path.ends_with("/api/pair") {
        hint(Hint::Did("telephone"));
    } else if path.starts_with("/api/session/") && path.ends_with("/generate") {
        hint(Hint::SideQuestion);
    }
}

pub(super) fn take_hints() -> Vec<Hint> {
    HINTS.take()
}

/// Counts `signal`, in a window a person uses: fixtures, stories and headless runs count nothing.
pub fn signal(s: &App, signal: Signal<'_>) {
    if s.persists() && crate::storage::is_ready() {
        store::step(signal, Now::at(*s.now_ms));
    }
}

/// The condition of achievement `id` was met.
pub fn did(s: &App, id: &'static str) {
    signal(s, Signal::Did(id));
}

/// Another model or effort was picked where `from` was.
pub fn picked(s: &App, from: &ModelRef, to: &ModelRef) {
    if (&from.provider, &from.id) != (&to.provider, &to.id) {
        did(s, "modele");
    } else if from.variant != to.variant {
        did(s, "effort");
    }
}

/// A key ran something, in the window or in the message being written: a shortcut of the app or
/// of a plugin when it is held with a modifier (Enter and Escape alone are no shortcut).
pub fn shortcut(s: &App, ev: &KeyEvent, tx: &Tx) {
    if !(ev.mods.cmd || ev.mods.ctrl || ev.mods.alt) {
        return;
    }
    let bind = crate::keymap::hits(ev, tx).next().map(|bind| bind.id());
    if let Some(id) = bind.or_else(|| crate::plugin_host::commands::chord(s, ev, tx)) {
        signal(s, Signal::Shortcut(id));
    }
}

/// `prompt` goes out; `session` is empty for one a new session starts with.
pub fn sent(s: &App, session: &str, prompt: &Prompt) {
    if !s.persists() {
        return;
    }
    let directory = s.composer_directory();
    let (project, worktree) = place(s, &directory);
    let image = |mime: &str| mime.starts_with("image/");
    let attached = prompt.files.iter().filter(|f| f.mention.is_none()).filter_map(|f| f.inline.as_ref());
    let (images, files) = attached.map(|f| f.mime.as_str()).chain(prompt.attachments.iter().filter(|a| a.mentions.is_empty()).map(|a| a.mime.as_str())).fold(
        (0, 0),
        |(images, files), mime| if image(mime) { (images + 1, files) } else { (images, files + 1) },
    );
    let mentions = prompt.files.iter().filter(|f| f.mention.is_some()).count() + prompt.attachments.iter().filter(|a| !a.mentions.is_empty()).count();
    signal(
        s,
        Signal::Sent(Sent {
            session,
            text: prompt.display_text.as_deref().unwrap_or(&prompt.text),
            images,
            files,
            mentions,
            // The prompt names its agent only when that changes the session's.
            plans: prompt.agent.as_deref().unwrap_or(&s.selection().agent) == PLAN,
            quotes: prompt.comments.iter().any(|c| matches!(c, PromptComment::Quote(_))),
            line_comment: prompt.comments.iter().any(|c| c.file().is_some()),
            project: &project,
            worktree: worktree.as_deref(),
        }),
    );
    let server = crate::servers::runtime::current();
    if ["ssh:", "wsl:"].iter().any(|kind| server.as_str().starts_with(kind)) {
        did(s, "ssh");
    }
}

/// The main folder of the project `directory` is in, and `directory` when it is a worktree of it.
fn place(s: &App, directory: &str) -> (String, Option<String>) {
    use opencode_kit::path::{same, trim};
    let open = s.session_untracked(match &*s.route {
        crate::Route::Session { id, .. } => id,
        _ => "",
    });
    let project = open
        .and_then(|info| s.project_for_session(info))
        .or_else(|| s.projects.iter().find(|p| same(trim(&p.directory), trim(directory))));
    match project {
        Some(p) if !same(trim(&p.directory), trim(directory)) => (trim(&p.directory).to_owned(), Some(trim(directory).to_owned())),
        Some(p) => (trim(&p.directory).to_owned(), None),
        None => (trim(directory).to_owned(), None),
    }
}

/// A run ended, perhaps watched from start to end without a touch.
pub fn ended(s: &App, session: &str, end: End) {
    let watched_ms = super::glance::watched_ms(s, session);
    signal(s, Signal::Ended { session, end, watched_ms });
}
