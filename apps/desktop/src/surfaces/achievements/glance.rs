//! What no event tells: each tick compares a few cheap facts about the window with the last
//! ones and reports what changed. Nothing here walks a transcript or wakes the app by itself.

use opencode_feature_achievements::Signal;
use opencode_kernel::Slot;
use rune::time::Instant;
use rune::{Tracked, Tx};

use super::report::{self, Hint, did, signal};
use super::store;
use opencode_feature_mcp::McpHost as _;
use crate::panels::SessionPane;
use crate::switcher::SwitcherMode;
use crate::{App, Route};

/// Seconds between two reports that the app is open, for the achievements a date earns.
const HERE_SECS: f64 = 3_600.0;
/// Away at least this long before coming back says anything.
const AWAY_MS: i64 = 60_000;

/// One window, as last seen.
#[derive(Default)]
pub struct Glance {
    /// When to say again that the app is open (window clock).
    here_at: f64,
    input: Option<Instant>,
    look: Look,
    /// The session on screen in a focused window, and since when (window clock).
    watched: Option<(Box<str>, f64)>,
    settings: (u64, u64),
    theme: Option<Box<str>>,
    scheme: Option<crate::settings::Scheme>,
    panes: (u64, u64, u64),
    folds: (u64, usize),
    #[cfg(not(target_arch = "wasm32"))]
    egg: Egg,
}

/// The facts compared as a whole.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Look {
    settings: bool,
    palette: bool,
    context: bool,
    tabs: usize,
    mcp: usize,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Egg {
    out: bool,
    home: bool,
    playing: bool,
    won: bool,
    score: u32,
    combo: u32,
}

pub(super) static GLANCE: Slot<Glance> = Slot::new_untracked_mut();

pub(super) fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    if !s.persists() || !crate::storage::is_ready() {
        return false;
    }
    let Some(mut last) = s.kernel.slots.try_get_mut_untracked(&GLANCE).map(std::mem::take) else { return false };
    look(s, &mut last, now);
    if let Some(slot) = s.kernel.slots.try_get_mut_untracked(&GLANCE) {
        *slot = last;
    }
    for hint in report::take_hints() {
        match hint {
            Hint::Did(id) => did(s, id),
            Hint::SideQuestion => signal(s, Signal::SideQuestion),
            Hint::McpMoved => {
                let folder = s.active_directory();
                s.sync_mcp(&folder);
            }
        }
    }
    if let Some(secs) = store::save_due(*s.now_ms) {
        tx.wake_at(now + secs);
    }
    // An achievement earned while the person is elsewhere waits for them.
    !s.plugins.window_blurred.get() && store::has_unsaid() && super::announce::earned(s)
}

fn look(s: &App, last: &mut Glance, now: f64) {
    if now >= last.here_at {
        last.here_at = now + HERE_SECS;
        signal(s, Signal::Here);
    }

    let input = rune::last_input();
    if input != last.input {
        if let (Some(was), Some(is)) = (last.input, input) {
            let away_ms = is.saturating_duration_since(was).as_millis() as i64;
            if away_ms >= AWAY_MS {
                signal(s, Signal::Back { away_ms });
            }
        }
        last.input = input;
    }

    let palette = s.kernel.slots.untracked(&crate::switcher::SWITCHER);
    let look = Look {
        settings: s.settings_open(),
        palette: palette.is_open() && matches!(palette.mode, SwitcherMode::All | SwitcherMode::Commands),
        context: Tracked::untracked(&s.plugins).overlay.popover_open("context", "usage"),
        tabs: s.tabs.len(),
        mcp: s.kernel.slots.untracked(&crate::mcp::MCP).most_connected(),
    };
    if look != last.look {
        if look.settings {
            did(s, "reglages");
        }
        if look.palette {
            did(s, "palette");
        }
        if look.context {
            did(s, "jauge");
        }
        if look.tabs > last.look.tabs {
            signal(s, Signal::Tabs(look.tabs as u64));
        }
        if look.mcp > last.look.mcp {
            signal(s, Signal::McpServers(look.mcp as u64));
        }
        last.look = look;
    }

    watch(s, last, now);
    preferences(s, last);
    panes(s, last);
    thoughts(s, last);
    #[cfg(not(target_arch = "wasm32"))]
    egg(s, &mut last.egg);
}

/// Keeps since when the person has the session on screen before them.
fn watch(s: &App, last: &mut Glance, now: f64) {
    let shown = match Tracked::untracked(&s.route) {
        Route::Session { id, .. } if !s.plugins.window_blurred.get() && !s.settings_open() => Some(id.as_str()),
        _ => None,
    };
    if shown != last.watched.as_ref().map(|(id, _)| &**id) {
        if let Some(session) = shown {
            signal(s, Signal::Visited { session });
            // The folder's servers may have connected before this window listened.
            if s.mcp_servers(&s.active_directory()).is_none() {
                report::hint(Hint::McpMoved);
            }
        }
        last.watched = shown.map(|id| (id.into(), now));
    }
}

/// How long the person has watched `session` without touching anything.
pub(super) fn watched_ms(s: &App, session: &str) -> i64 {
    let Some((_, since)) = s.kernel.slots.untracked(&GLANCE).watched.as_ref().filter(|(id, _)| &**id == session) else {
        return 0;
    };
    let shown_ms = ((*s.clock - since) * 1_000.0) as i64;
    rune::last_input().map_or(shown_ms, |at| shown_ms.min(at.elapsed().as_millis() as i64))
}

/// Themes, sounds and shortcuts, read again only when a setting changed.
fn preferences(s: &App, last: &mut Glance) {
    let stamp = (Tracked::id(&s.settings), Tracked::version(&s.settings));
    if stamp == last.settings {
        return;
    }
    last.settings = stamp;
    let settings = Tracked::untracked(&s.settings);
    if last.theme.as_deref() != Some(settings.theme.as_str()) {
        let all = crate::themes::all();
        if all.iter().any(|t| t.provided() && t.id == settings.theme) {
            let provided = all.iter().filter(|t| t.provided()).count() as u64;
            signal(s, Signal::Theme { id: &settings.theme, provided });
        }
        if last.theme.is_some() {
            did(s, "theme");
        }
        last.theme = Some(settings.theme.as_str().into());
    }
    if last.scheme != Some(settings.scheme) {
        if last.scheme.is_some() {
            did(s, "cameleon");
        }
        last.scheme = Some(settings.scheme);
    }
    if settings.sounds.personal() {
        did(s, "dj");
    }
    if !settings.keybinds.is_empty() {
        did(s, "touche");
    }
}

/// The tabs open beside a session, read again only when the panels or the route changed.
fn panes(s: &App, last: &mut Glance) {
    let side = &crate::panels::SIDE;
    let stamp = (s.kernel.slots.cell_id(side), s.kernel.slots.version(side), Tracked::version(&s.route));
    if stamp == last.panes {
        return;
    }
    last.panes = stamp;
    if !matches!(Tracked::untracked(&s.route), Route::Session { .. }) {
        return;
    }
    for pane in [SessionPane::Side, SessionPane::Split, SessionPane::Bottom] {
        let Some(key) = s.pane_shown_tab(pane) else { continue };
        if !s.side_tab_visible(&key) {
            continue;
        }
        match key.split(':').next() {
            Some("context") => did(s, "jauge"),
            Some("review") => did(s, "revue"),
            Some("terminal") => did(s, "terminal"),
            Some("browser") => did(s, "web"),
            _ => {}
        }
    }
}

/// The agent's reasoning opened (`r-…`, `session_view::timeline`) while it reasons.
fn thoughts(s: &App, last: &mut Glance) {
    let stamp = Tracked::version(&s.timeline_fx.expanded);
    if stamp == last.folds.0 {
        return;
    }
    let open = Tracked::untracked(&s.timeline_fx.expanded).iter().filter(|key| key.starts_with("r-")).count();
    if open > last.folds.1
        && let Route::Session { id, .. } = Tracked::untracked(&s.route)
        && session_view::working::thinking(s, id)
    {
        did(s, "pensees");
    }
    last.folds = (stamp, open);
}

/// What lives in the new-session page's wordmark.
#[cfg(not(target_arch = "wasm32"))]
fn egg(s: &App, last: &mut Egg) {
    use crate::surfaces::egg::{brick, wordmark::State};

    let Some(live) = s.kernel.slots.untracked(&crate::surfaces::egg::EGG).live.as_deref() else { return };
    let game = live.game.as_deref();
    let now = Egg {
        out: matches!(live.state, State::Show { .. } | State::Idle { .. } | State::Hop { .. } | State::Carry { .. }),
        home: matches!(live.state, State::Return { .. } | State::Pack { .. }),
        playing: game.is_some_and(|g| matches!(g.state, brick::machine::State::Play { .. })),
        won: game.is_some_and(|g| matches!(g.state, brick::machine::State::Exit { kind: brick::machine::Exit::Win, .. })),
        score: game.map_or(0, |g| g.score),
        combo: game.map_or(0, brick::Game::combo),
    };
    if now == *last {
        return;
    }
    let met = [
        (now.out && !last.out, "logo"),
        (now.home && !last.home, "nuit"),
        (now.playing && !last.playing, "briques"),
        (now.won && !last.won, "mur"),
    ];
    for (_, id) in met.into_iter().filter(|(met, _)| *met) {
        did(s, id);
    }
    if now.score > last.score {
        signal(s, Signal::BrickScore(u64::from(now.score)));
    }
    if now.combo > last.combo {
        signal(s, Signal::Combo(u64::from(now.combo)));
    }
    *last = now;
}
