//! Desktop's sound effects (`shell/notifications/sound.ts`, `@opencode/ui/assets/audio`): the
//! sound Settings › Notifications › Sound effects picks for each event, played when the agent
//! finishes or fails in a session with an open tab (or a listed session in list-based navigation layouts), or asks
//! a permission or a question, and as
//! a preview when picked. The clips ship as 44.1 kHz mono WAV (`assets/sounds`, converted from
//! Desktop's MP3s); the achievements' are this fork's (`scripts/achievement-sounds.mjs`). Only a
//! window with a person at it plays (`App::persists`), and alerts for the session already on screen
//! in the focused window stay quiet. In a browser the
//! clips aren't in the module: the page plays them from `sounds/` beside it (`scripts/web.ps1`).
//! Native builds decode losslessly compressed clips on demand from `opencode-platform`
//! (embedded on Windows/Linux/unbundled macOS, or from `sounds.pack` in `bundle` on packaged
//! macOS): at most one buffer on Windows, evicted on sweeps/rest; transient disk cache elsewhere.

use std::collections::HashSet;

use crate::App;

// Cengokill's fork: volume and the achievements' clips.
mod fork;
pub use fork::{play_at, play_variant_at};

#[cfg(not(target_arch = "wasm32"))]
mod packed;

/// A sound to play and the volume of its event, in percent (Cengokill's fork).
pub type Alert<'a> = (&'a str, u8);

/// The clip `event` plays and at what volume; `None` when its sound is off.
pub fn alert<'a>(sounds: &'a crate::settings::Sounds, event: &str) -> Option<Alert<'a>> {
    Some((clip_for(sounds, event)?, sounds.percent(event)))
}

/// Evicts the single retained decoded Windows playback buffer (packed clips, or a custom WAV of
/// at most `custom::MAX_CUSTOM_WAV_BYTES` plus the 128 KiB silence tail).
#[cfg(target_os = "windows")]
pub(crate) fn trim_decoded(force: bool) { platform::trim(force); }

/// Heap bytes currently retained by the single active decoded Windows playback buffer.
#[cfg(all(target_os = "windows", feature = "perf-monitor"))]
pub(crate) fn estimated_decoded_bytes() -> usize { platform::estimated_bytes() }

/// Bounded claim set for sounds already played this run (`MAX_CLAIMED` in
/// `packages/app/src/shell/notifications/coordinator.ts:9`).
const MAX_CLAIMED: usize = 500;

thread_local! {
    static CLAIMED: std::cell::RefCell<std::collections::VecDeque<String>> =
        const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

fn claim_key(key: &str) -> bool {
    CLAIMED.with_borrow_mut(|claimed| {
        if claimed.iter().any(|k| k == key) {
            return false;
        }
        if claimed.len() >= MAX_CLAIMED {
            claimed.pop_front();
        }
        claimed.push_back(key.to_owned());
        true
    })
}

/// The sound event `e` calls for, when its event's sound is on (from `App::react`): each
/// window with the session's tab decides, and the sound plays once for the event.
/// Matches `packages/app/src/shell/notifications/notification.tsx` (`handleSessionIdle`,
/// `handleSessionError`, `handleRequest`) and `coordinator.ts` (`coordinator.sound`).
fn completion_turn_key(server: &opencode_kit::servers::ServerKey, ty: &str, sid: &str, idle_ms: i64) -> String {
    format!("{}\0turn:{ty}:{sid}:{idle_ms}", server.as_str())
}

fn form_kind_sound<'a>(sounds: &'a crate::settings::Sounds, kind: &str) -> Option<Alert<'a>> {
    match kind {
        "question" | "mcp-elicitation" => alert(sounds, "questions"),
        "websearch.provider" => alert(sounds, "permissions"),
        _ => None,
    }
}

fn request_sound_key(server: &opencode_kit::servers::ServerKey, kind: &str, req_id: &str) -> String {
    format!("{}\0{kind}:{req_id}", server.as_str())
}

pub fn event(app: &App, e: &crate::events::StreamEvent, sid: &str) {
    if !app.persists() {
        return;
    }
    let ty = e.ty.as_ref();
    let Some((id, dedup_key, alert_session)) = decide(app, ty, &e.data, sid, e.done.running_child) else {
        return;
    };
    if !crate::events::StreamEvent::take(&e.sound, true) {
        return;
    }
    let turn_key = matches!(ty, "session.execution.succeeded" | "session.execution.failed")
        .then(|| {
            let idle = e.data["eventCreated"]
                .as_i64()
                .or_else(|| app.session(sid).and_then(|s| s.idle.get()))?;
            Some(completion_turn_key(crate::servers::runtime::active(app), ty, sid, idle))
        })
        .flatten();
    let fresh_exec = dedup_key.as_deref().is_none_or(claim_key);
    let fresh_turn = turn_key.as_deref().is_none_or(claim_key);
    if !fresh_exec || !fresh_turn || crate::windows::focused_window_shows_session(app, &alert_session) {
        return;
    }
    if let Some(event) = crate::settings::Sounds::custom_id_event(id.0) {
        play_event(&app.settings.sounds, event);
    } else {
        play_at(id.0, id.1);
    }
}

/// Priority ordering when settling multiple alerts after a sleep/unfocus resync
/// (`Permission`/`Question` > `Error` > `Agent`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResyncSoundPriority {
    Agent = 1,
    Error = 2,
    Request = 3,
}

/// Candidate alert settled after a gap resync.
#[derive(Clone, Copy)]
pub enum ResyncSoundKind<'a> {
    Session { sid: &'a str, failed: bool, stamp: i64 },
    Pending(&'a opencode_kit::model::Pending),
}

fn is_pending<'a>(
    app: &'a App,
    req_id: &str,
    slice: &mut Option<&'a [opencode_kit::model::Pending]>,
    ids: &mut Option<HashSet<&'a str>>,
    lookups: &mut usize,
) -> bool {
    let pending = *slice.get_or_insert_with(|| app.pending.as_slice());
    *lookups += 1;
    if *lookups == crate::session::meta::status::PENDING_INDEX_LOOKUP
        && pending.len() > crate::session::meta::status::PENDING_INDEX_MIN
    {
        *ids = Some(pending.iter().map(opencode_kit::model::Pending::id).collect());
    }
    match ids.as_ref() {
        Some(set) => set.contains(req_id),
        None => pending.iter().any(|p| p.id() == req_id),
    }
}

/// Decides whether `kind` should sound using the same rules as [`decide`] and claims its dedup
/// key via [`claim_key`] (sharing the live completion turn key so the same finished turn never
/// triggers both a live sound and a reconciled sound).
pub fn claim_and_decide_resync<'a>(
    app: &'a App,
    kind: ResyncSoundKind<'_>,
) -> Option<(ResyncSoundPriority, Alert<'a>)> {
    claim_and_decide_resync_with(app, kind, &mut None, &mut None, &mut 0)
}

fn claim_and_decide_resync_with<'a>(
    app: &'a App,
    kind: ResyncSoundKind<'_>,
    pending_slice: &mut Option<&'a [opencode_kit::model::Pending]>,
    pending_ids: &mut Option<HashSet<&'a str>>,
    pending_lookups: &mut usize,
) -> Option<(ResyncSoundPriority, Alert<'a>)> {
    if !app.persists() {
        return None;
    }
    let server = crate::servers::runtime::active(app);
    if crate::servers::registry::is_hidden(app, server) {
        return None;
    }
    match kind {
        ResyncSoundKind::Session { sid, failed, stamp } => {
            let ty = if failed { "session.execution.failed" } else { "session.execution.succeeded" };
            let (clip, _, alert_session) = decide(app, ty, &serde_json::Value::Null, sid, false)?;
            if crate::windows::focused_window_shows_session(app, &alert_session) { return None; }
            let key = completion_turn_key(server, ty, sid, stamp);
            if !claim_key(&key) {
                return None;
            }
            let prio = if failed { ResyncSoundPriority::Error } else { ResyncSoundPriority::Agent };
            Some((prio, clip))
        }
        ResyncSoundKind::Pending(pending) => {
            let sounds = &app.settings.sounds;
            let (kind_tag, asker, req_id, clip) = match pending {
                opencode_kit::model::Pending::Permission { id, session, required, .. } => {
                    if !*required && app.auto_accepts(session) {
                        return None;
                    }
                    ("permission", session.as_str(), id.as_str(), alert(sounds, "permissions")?)
                }
                opencode_kit::model::Pending::Form { id, session, kind, .. } => {
                    let kind = kind.as_deref()?;
                    (kind, session.as_str(), id.as_str(), form_kind_sound(sounds, kind)?)
                }
            };
            if req_id.is_empty()
                || crate::session_menu::preferences::silenced(app, server, asker)
                || !(app.session_alert_title(asker).is_some()
                    || app.session_alert_title(app.root_of(asker)).is_some())
                || !is_pending(app, req_id, pending_slice, pending_ids, pending_lookups)
                || crate::windows::focused_window_shows_session(app, asker)
            {
                return None;
            }
            let key = request_sound_key(server, kind_tag, req_id);
            if !claim_key(&key) {
                return None;
            }
            Some((ResyncSoundPriority::Request, clip))
        }
    }
}

/// Claims dedup keys for every settled candidate and returns the highest-priority clip
/// (`Permission`/`Question` > `Error` > `Agent`) so callers can coalesce across servers per tick.
pub fn pick_resync_alert<'a>(
    app: &'a App,
    candidates: &[ResyncSoundKind<'_>],
) -> Option<(ResyncSoundPriority, Alert<'a>)> {
    if let [cand] = candidates {
        return claim_and_decide_resync(app, *cand);
    }
    let mut best: Option<(ResyncSoundPriority, Alert<'a>)> = None;
    let (mut pending_slice, mut pending_ids, mut pending_lookups) = (None, None, 0);
    for &cand in candidates {
        if let Some((prio, clip)) = claim_and_decide_resync_with(
            app,
            cand,
            &mut pending_slice,
            &mut pending_ids,
            &mut pending_lookups,
        ) && best.is_none_or(|(cur, _)| prio > cur)
        {
            best = Some((prio, clip));
        }
    }
    best
}

/// Claims dedup keys for every settled candidate and plays at most one audio clip.
#[allow(dead_code)]
pub fn play_resync_alert(app: &App, candidates: &[ResyncSoundKind<'_>]) -> bool {
    let Some((_, clip)) = pick_resync_alert(app, candidates) else { return false };
    play_at(clip.0, clip.1);
    true
}

fn decide<'a>(app: &'a App, ty: &str, data: &serde_json::Value, sid: &str, running_child: bool) -> Option<(Alert<'a>, Option<String>, String)> {
    let sounds = &app.settings.sounds;
    // A tab (or listed session in list-based navigation layouts) on the event's server: the window is checked out
    // on it while it reacts.
    let server = crate::servers::runtime::active(app);
    if crate::servers::registry::is_hidden(app, server) {
        return None;
    }
    let eligible = |id: &str| app.session_alert_title(id).is_some();
    let silenced = |id: &str| crate::session_menu::preferences::silenced(app, server, id);
    let exec_key = || {
        data["executionEventID"]
            .as_str()
            .or_else(|| data["eventID"].as_str())
            .filter(|id| !id.is_empty())
            .map(|id| format!("{}\0{id}", server.as_str()))
    };
    match ty {
        // `handleSessionIdle` (`packages/app/src/shell/notifications/notification.tsx:275-289`):
        // skip while any direct child subagent was running at event time, while the session still
        // shows its working indicator (background jobs, resuming inbox, running family), for
        // unknown or child sessions (`if (!session || session.parentID) return`), when muted, or
        // when untracked (no open tab in tabbed layouts, or not listed in list-based navigation layouts).
        "session.execution.succeeded" => {
            let known_root = app
                .session(sid)
                .or_else(|| app.inbox_archived().iter().find(|a| a.id == sid))
                .is_some_and(|s| s.parent.is_none());
            if running_child || silenced(sid) || !known_root || !eligible(sid) || app.marks(sid).busy {
                return None;
            }
            Some((alert(sounds, "agent")?, exec_key(), sid.to_owned()))
        }
        // `handleSessionError` (`packages/app/src/shell/notifications/notification.tsx:304-315`):
        // skip for subagents (`if (session?.parentID) return`), when muted, or when untracked.
        "session.execution.failed" => {
            let not_child = app.session(sid).is_none_or(|s| s.parent.is_none());
            if silenced(sid) || !not_child || !eligible(sid) {
                return None;
            }
            Some((alert(sounds, "errors")?, exec_key(), sid.to_owned()))
        }
        // `handleRequest` (`packages/app/src/shell/notifications/notification.tsx:330-358, 382-396`):
        // permissions and forms (`question`, `mcp-elicitation`, `websearch.provider` only),
        // skipping muted, auto-approved permissions, resolved requests, and sessions untracked on
        // themselves and their root.
        "permission.asked" | "form.created" => {
            let (kind, asker, request_id, sound) = if ty == "permission.asked" {
                let asker = data["sessionID"].as_str().unwrap_or(sid);
                let required = data["metadata"]["required"].as_bool() == Some(true);
                if !required && app.auto_accepts(asker) {
                    return None;
                }
                ("permission", asker, data["id"].as_str().unwrap_or(""), alert(sounds, "permissions"))
            } else {
                let form = if data["form"].is_object() { &data["form"] } else { data };
                let kind = form["metadata"]["kind"].as_str()?;
                let sound = form_kind_sound(sounds, kind);
                let asker = form["sessionID"].as_str().or(data["sessionID"].as_str()).unwrap_or(sid);
                (kind, asker, form["id"].as_str().unwrap_or(""), sound)
            };
            if request_id.is_empty()
                || silenced(asker)
                || !(eligible(asker) || eligible(app.root_of(asker)))
                || !app.pending.iter().any(|p| p.id() == request_id)
            {
                return None;
            }
            Some((sound?, Some(request_sound_key(server, kind, request_id)), asker.to_owned()))
        }
        _ => None,
    }
}

mod custom;
mod platform;
pub use custom::{clip_for, import_bytes, remove_file, start_import, take_import};

/// Plays `event`'s cached custom clip. `false` when it cannot be played.
pub fn play_custom(event: &str, percent: u8, fallback: Option<&str>) -> bool {
    custom::play(event, percent, fallback)
}

/// Plays `event`'s custom cache when it is ready, and the dropdown clip when that play fails.
pub fn play_event(sounds: &crate::settings::Sounds, event: &str) {
    let percent = sounds.percent(event);
    let Some(id) = clip_for(sounds, event) else { return };
    if crate::settings::Sounds::custom_id_event(id).is_some() {
        if !custom::play(event, percent, sounds.builtin(event))
            && let Some(builtin) = sounds.builtin(event)
        {
            play_at(builtin, percent);
        }
        return;
    }
    play_at(id, percent);
}

/// Plays a resync clip, falling back to the dropdown sound when a custom cache fails.
pub fn play_alert_clip(sounds: &crate::settings::Sounds, clip: &str, percent: u8) {
    if let Some(event) = crate::settings::Sounds::custom_id_event(clip) {
        play_event(sounds, event);
    } else {
        play_at(clip, percent);
    }
}
