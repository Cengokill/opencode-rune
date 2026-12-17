//! What the person does in the app, reported where it happens.

use opencode_feature_achievements::{Achievement, End, Now, Sent, Signal, all, find};
use opencode_i18n::{I18N, t};
use opencode_kit::prompt::Prompt;
use opencode_kit::quote::PromptComment;

use std::cell::RefCell;

use super::store;
use crate::App;

/// Seconds an achievement's toast shows.
const TOAST_SECS: f64 = 8.0;
/// Past this many at once, one toast says how many.
const TOASTS: usize = 3;

/// What happened where no window is at hand; the next tick counts it.
#[derive(Clone, Copy, Debug)]
pub enum Hint {
    Did(&'static str),
    SideQuestion,
}

impl Hint {
    pub(super) fn signal(self) -> Signal<'static> {
        match self {
            Self::Did(id) => Signal::Did(id),
            Self::SideQuestion => Signal::SideQuestion,
        }
    }
}

thread_local! {
    static HINTS: RefCell<Vec<Hint>> = const { RefCell::new(Vec::new()) };
}

/// Keeps `hint` for the next tick.
pub fn hint(hint: Hint) {
    HINTS.with_borrow_mut(|hints| {
        if hints.len() < 16 {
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

/// Announces the achievements earned, in the window the person is in.
pub fn announce(s: &mut App) -> bool {
    let earned = store::take_unsaid();
    let earned: Vec<_> = earned.iter().filter_map(|&at| all().get(at)).collect();
    tell(s, &earned)
}

/// Announces achievements `ids` without earning them, for a scene.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn say(s: &mut App, ids: &[&str]) {
    let earned: Vec<_> = ids.iter().filter_map(|id| find(id)).map(|at| &all()[at]).collect();
    tell(s, &earned);
}

fn tell(s: &mut App, earned: &[&'static Achievement]) -> bool {
    if earned.is_empty() {
        return false;
    }
    if earned.len() > TOASTS {
        let names: Vec<_> = earned.iter().map(|a| I18N.text(a.name)).collect();
        toast(s, t!("rune.achievements.severalEarned", total = earned.len()), names.join(" · "), super::TROPHY);
    } else {
        for a in earned {
            toast(s, I18N.text(a.grade.earned()).to_owned(), format!("{} · {}", I18N.text(a.name), I18N.text(a.how)), a.icon);
        }
    }
    if s.settings.sounds.interface {
        crate::sounds::play("yup-01");
    }
    true
}

fn toast(s: &mut App, title: String, description: String, icon: &'static rune::Icon) {
    let entry = opencode_ui::toast::Entry { icon: Some(icon), ..opencode_ui::toast::Entry::new(title, Some(description), false) };
    opencode_ui::toast::show(s, entry, Some(TOAST_SECS));
}
