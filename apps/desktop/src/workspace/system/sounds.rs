//! Desktop's sound effects (`shell/notifications/sound.ts`, `@opencode/ui/assets/audio`): the
//! sound Settings › Notifications › Sound effects picks for each event, played when the agent
//! finishes or fails in a session with an open tab (or a listed session in list-based navigation layouts), or asks
//! a permission or a question, and as
//! a preview when picked. The clips ship as 22 kHz mono WAV (`assets/sounds`, converted from
//! Desktop's MP3s); the achievements' are this fork's (`scripts/achievement-sounds.mjs`). Only a window with a person at it plays (`App::persists`). In a browser the
//! clips aren't in the module: the page plays them from `sounds/` beside it (`scripts/web.ps1`).
//! A packaged macOS app plays them from its bundle (`bundle`).


use crate::App;

#[cfg(all(not(target_arch = "wasm32"), not(bundle_assets)))]
macro_rules! clips {
    ($($id:literal),+ $(,)?) => {
        &[$(($id, include_bytes!(concat!("../../../assets/sounds/", $id, ".wav")))),+]
    };
}

#[cfg(any(target_arch = "wasm32", bundle_assets))]
macro_rules! clips {
    ($($id:literal),+ $(,)?) => {
        &[$(($id, &[])),+]
    };
}

static CLIPS: &[(&str, &[u8])] = clips![
    "alert-01", "alert-02", "alert-03", "alert-04", "alert-05", "alert-06", "alert-07", "alert-08", "alert-09", "alert-10",
    "bip-bop-01", "bip-bop-02", "bip-bop-03", "bip-bop-04", "bip-bop-05", "bip-bop-06", "bip-bop-07", "bip-bop-08", "bip-bop-09", "bip-bop-10",
    "staplebops-01", "staplebops-02", "staplebops-03", "staplebops-04", "staplebops-05", "staplebops-06", "staplebops-07",
    "nope-01", "nope-02", "nope-03", "nope-04", "nope-05", "nope-06", "nope-07", "nope-08", "nope-09", "nope-10", "nope-11", "nope-12",
    "yup-01", "yup-02", "yup-03", "yup-04", "yup-05", "yup-06",
    "success-01", "success-02", "success-03", "success-04", "success-05", "success-06",
    "success-06-start", "success-06-context", "success-06-agents", "success-06-code",
    "success-06-workshop", "success-06-endurance", "success-06-meanwhile", "success-06-secrets",
    "finale-01", "finale-02", "finale-03", "finale-04",
    "finale-01-start", "finale-01-context", "finale-01-agents", "finale-01-code",
    "finale-01-workshop", "finale-01-endurance", "finale-01-meanwhile", "finale-01-secrets",
];

/// Plays sound `id` now, stopping any sound still playing. Unknown ids play nothing.
pub fn play(id: &str) {
    play_at(id, 100);
}

/// Plays sound `id` at `percent` of its volume (0 to 100).
pub fn play_at(id: &str, percent: u8) {
    if crate::headless() {
        return;
    }
    if let Some((_, wav)) = CLIPS.iter().find(|(c, _)| *c == id) {
        platform::play(id, wav, percent.min(100));
    }
}

/// Plays the `variant` of sound `id` at `percent`, or `id` itself when it has none.
pub fn play_variant_at(id: &str, variant: &str, percent: u8) {
    let own = CLIPS.iter().map(|(c, _)| *c).find(|c| c.strip_prefix(id).and_then(|rest| rest.strip_prefix('-')) == Some(variant));
    play_at(own.unwrap_or(id), percent);
}

/// Whether `id` is one of the achievements' clips, which follow their own volume
/// (Cengokill's fork).
pub fn is_achievement(id: &str) -> bool {
    id.starts_with("success-") || id.starts_with("finale-")
}

/// Bytes of silence after a scaled clip.
#[cfg(target_os = "windows")]
const TAIL: usize = 128 * 1024;

/// The 16-bit PCM `wav` with every sample scaled to `percent`: its own bytes when it is not that.
#[cfg(target_os = "windows")]
fn scaled(wav: &[u8], percent: u8) -> Option<Vec<u8>> {
    let is = |at: usize, tag: &[u8]| wav.get(at..at + tag.len()) == Some(tag);
    let bits = wav.get(34..36).map(|b| u16::from_le_bytes([b[0], b[1]]));
    if !(is(0, b"RIFF") && is(8, b"WAVE") && is(36, b"data") && bits == Some(16)) {
        return None;
    }
    // `PlaySound` may read past the end of a clip in memory; the clips linked into the program are
    // followed by silence, so a copy in the heap gets silence after it too, not what the heap holds.
    let mut out = Vec::with_capacity(wav.len() + TAIL);
    out.extend_from_slice(wav);
    out.resize(wav.len() + TAIL, 0);
    for sample in out.get_mut(44..wav.len())?.as_chunks_mut::<2>().0 {
        let v = i32::from(i16::from_le_bytes(*sample)) * i32::from(percent) / 100;
        *sample = (v as i16).to_le_bytes();
    }
    Some(out)
}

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
pub fn event(app: &App, e: &crate::events::StreamEvent, sid: &str) {
    if !app.persists() {
        return;
    }
    let Some((id, dedup_key)) = decide(app, e.ty.as_str(), &e.data, sid, e.done.running_child) else {
        return;
    };
    if !crate::events::StreamEvent::take(&e.sound, true) {
        return;
    }
    if let Some(key) = dedup_key
        && !claim_key(&key)
    {
        return;
    }
    play(id);
}

fn decide<'a>(app: &'a App, ty: &str, data: &serde_json::Value, sid: &str, running_child: bool) -> Option<(&'a str, Option<String>)> {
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
        // skip while any direct child subagent was running at event time, for unknown or child
        // sessions (`if (!session || session.parentID) return`), when muted, or when untracked
        // (no open tab in tabbed layouts, or not listed in list-based navigation layouts).
        "session.execution.succeeded" => {
            let known_root = app
                .session(sid)
                .or_else(|| app.inbox_archived().iter().find(|a| a.id == sid))
                .is_some_and(|s| s.parent.is_none());
            if running_child || silenced(sid) || !known_root || !eligible(sid) {
                return None;
            }
            Some((sounds.agent.as_deref()?, exec_key()))
        }
        // `handleSessionError` (`packages/app/src/shell/notifications/notification.tsx:304-315`):
        // skip for subagents (`if (session?.parentID) return`), when muted, or when untracked.
        "session.execution.failed" => {
            let not_child = app.session(sid).is_none_or(|s| s.parent.is_none());
            if silenced(sid) || !not_child || !eligible(sid) {
                return None;
            }
            Some((sounds.errors.as_deref()?, exec_key()))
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
                ("permission", asker, data["id"].as_str().unwrap_or(""), sounds.permissions.as_deref())
            } else {
                let form = if data["form"].is_object() { &data["form"] } else { data };
                let kind = form["metadata"]["kind"].as_str()?;
                let sound = match kind {
                    "question" | "mcp-elicitation" => sounds.questions.as_deref(),
                    "websearch.provider" => sounds.permissions.as_deref(),
                    _ => return None,
                };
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
            Some((sound?, Some(format!("{}\0{kind}:{request_id}", server.as_str()))))
        }
        _ => None,
    }
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod platform {
    use std::ffi::c_void;
    use std::sync::Mutex;

    const SND_ASYNC: u32 = 0x0001;
    const SND_NODEFAULT: u32 = 0x0002;
    const SND_MEMORY: u32 = 0x0004;

    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(sound: *const u16, module: *mut c_void, flags: u32) -> i32;
    }

    /// The quieter copy of the clip that plays, kept until the next sound replaces it.
    static QUIET: Mutex<Vec<u8>> = Mutex::new(Vec::new());

    /// `PlaySound` straight from the clip in memory: asynchronous, replacing what plays. Below
    /// full volume the clip's samples are scaled first, as `PlaySound` has no volume.
    pub fn play(_: &str, wav: &'static [u8], percent: u8) {
        let quiet = if percent < 100 { super::scaled(wav, percent) } else { None };
        let mut held = QUIET.lock().unwrap_or_else(|e| e.into_inner());
        let old = quiet.map(|q| std::mem::replace(&mut *held, q));
        let data: &[u8] = if old.is_some() { &held } else { wav };
        // SAFETY: `data` is a whole WAV file that stays alive and unmoved until the next call:
        // `wav` lives for the program, and the scaled copy sits in `QUIET`, which this lock keeps
        // and only a later call replaces, after its own `PlaySoundW` has stopped this one. SND_MEMORY
        // with SND_ASYNC needs this; a null module is allowed with SND_MEMORY.
        unsafe {
            PlaySoundW(data.as_ptr().cast(), std::ptr::null_mut(), SND_ASYNC | SND_NODEFAULT | SND_MEMORY);
        }
        drop(old);
    }
}

/// The page's own audio, from the clip served beside it.
#[cfg(target_arch = "wasm32")]
mod platform {
    use std::cell::RefCell;

    thread_local! {
        /// The clip playing, which the next one stops, as `PlaySound` replaces.
        static PLAYING: RefCell<Option<web_sys::HtmlAudioElement>> = const { RefCell::new(None) };
    }

    pub fn play(id: &str, _: &'static [u8], percent: u8) {
        let Ok(audio) = web_sys::HtmlAudioElement::new_with_src(&format!("sounds/{id}.wav")) else { return };
        audio.set_volume(f64::from(percent) / 100.0);
        // A page may play sound only after the person has used it; until then the browser refuses,
        // and the refusal is no error of ours.
        if let Ok(playing) = audio.play() {
            wasm_bindgen_futures::spawn_local(async move { let _ = wasm_bindgen_futures::JsFuture::from(playing).await; });
        }
        if let Some(last) = PLAYING.replace(Some(audio)) {
            let _ = last.pause();
        }
    }
}

#[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
mod platform {
    use std::path::Path;
    use std::process::{Child, Command, Stdio};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Condvar, Mutex};
    use std::time::Duration;

    /// Serializes kill-previous + spawn-next so two workers never overlap audio playback.
    /// Lock ordering: always acquire `SPAWN_LOCK` before `ACTIVE`.
    static SPAWN_LOCK: Mutex<()> = Mutex::new(());
    static ACTIVE: Mutex<Option<(u64, Child)>> = Mutex::new(None);
    static WAKE: Condvar = Condvar::new();
    static GENERATION: AtomicU64 = AtomicU64::new(0);
    #[cfg(not(bundle_assets))]
    static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

    /// The clip through the system's player: `afplay` on macOS, PipeWire's `pw-play`,
    /// PulseAudio's `paplay`, or ALSA's `aplay` elsewhere. It plays from the app's cache folder,
    /// written there atomically on first use; a packaged macOS app plays the file in its bundle.
    #[cfg(not(bundle_assets))]
    pub fn play(id: &str, wav: &'static [u8], percent: u8) {
        let Some(dir) = crate::dirs::data().map(|d| d.join("sounds")) else { return };
        let path = dir.join(format!("{id}.wav"));
        let ticket = GENERATION.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
        WAKE.notify_all();
        std::thread::Builder::new()
            .name("opencode-sound".into())
            .spawn(move || {
                if GENERATION.load(Ordering::Acquire) != ticket || !ensure_cached(&dir, &path, wav) {
                    return;
                }
                run(&path, ticket, percent);
            })
            .ok();
    }

    #[cfg(bundle_assets)]
    pub fn play(id: &str, _: &'static [u8], percent: u8) {
        let Some(path) = crate::bundle::path(&format!("sounds/{id}.wav")) else { return };
        let ticket = GENERATION.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
        WAKE.notify_all();
        std::thread::Builder::new()
            .name("opencode-sound".into())
            .spawn(move || {
                if GENERATION.load(Ordering::Acquire) != ticket {
                    return;
                }
                run(&path, ticket, percent);
            })
            .ok();
    }

    /// Writes `wav` to `path` atomically via a unique sibling temp file and `rename`, so
    /// concurrent previews or interrupted writes never leave a truncated WAV in the cache.
    #[cfg(not(bundle_assets))]
    fn ensure_cached(dir: &Path, path: &Path, wav: &[u8]) -> bool {
        if std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == wav.len() as u64) {
            return true;
        }
        if std::fs::create_dir_all(dir).is_err() {
            return false;
        }
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("clip.wav");
        let tmp = dir.join(format!(".{file_name}.{}.{seq}.tmp", std::process::id()));
        if std::fs::write(&tmp, wav).is_err() {
            std::fs::remove_file(&tmp).ok();
            return false;
        }
        if std::fs::rename(&tmp, path).is_err() {
            std::fs::remove_file(&tmp).ok();
            return std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == wav.len() as u64);
        }
        true
    }

    fn reap(mut child: Child) {
        child.kill().ok();
        child.wait().ok();
    }

    /// Kills and reaps the child owned by `ticket` under `SPAWN_LOCK` so no newer worker can
    /// spawn before the prior child stops.
    fn reap_owned(ticket: u64) {
        let _spawn = SPAWN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mine = {
            let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
            active.take_if(|(t, _)| *t == ticket)
        };
        if let Some((_, child)) = mine {
            reap(child);
        }
    }

    /// Reaps the child owned by `ticket` when it exits (returning whether it exited with status 0),
    /// or kills and reaps it immediately if a newer `play` superseded `ticket`.
    fn wait_and_reap(ticket: u64) -> bool {
        let mut guard = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if GENERATION.load(Ordering::Acquire) != ticket {
                drop(guard);
                reap_owned(ticket);
                return false;
            }
            let Some((t, child)) = guard.as_mut() else {
                return false;
            };
            if *t != ticket {
                return false;
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    guard.take();
                    return status.success();
                }
                Ok(None) => {
                    let (next, _) = WAKE
                        .wait_timeout(guard, Duration::from_millis(25))
                        .unwrap_or_else(|e| e.into_inner());
                    guard = next;
                }
                Err(_) => {
                    drop(guard);
                    reap_owned(ticket);
                    return false;
                }
            }
        }
    }

    /// The player's own volume argument for `percent`, when it has one; `aplay` has none.
    fn volume_args(player: &str, percent: u8) -> Vec<String> {
        let unit = f32::from(percent) / 100.0;
        match player {
            "afplay" => vec!["-v".into(), unit.to_string()],
            "pw-play" => vec!["--volume".into(), unit.to_string()],
            "paplay" => vec![format!("--volume={}", (unit * 65536.0).round() as u32)],
            _ => Vec::new(),
        }
    }

    fn run(path: &Path, ticket: u64, percent: u8) {
        let players: &[&str] = if cfg!(target_os = "macos") {
            &["afplay"]
        } else {
            &["pw-play", "paplay", "aplay"]
        };
        for player in players {
            {
                let _spawn = SPAWN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                if GENERATION.load(Ordering::Acquire) != ticket {
                    return;
                }
                let prev = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).take();
                if let Some((_, child)) = prev {
                    reap(child);
                }
                if GENERATION.load(Ordering::Acquire) != ticket {
                    return;
                }
                let Ok(child) = Command::new(player)
                    .args(volume_args(player, percent))
                    .arg(path)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                else {
                    continue;
                };
                let displaced = {
                    let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
                    if GENERATION.load(Ordering::Acquire) != ticket {
                        Some(child)
                    } else {
                        active.replace((ticket, child)).map(|(_, old)| old)
                    }
                };
                if let Some(old) = displaced {
                    reap(old);
                    if GENERATION.load(Ordering::Acquire) != ticket {
                        return;
                    }
                }
            }
            if wait_and_reap(ticket) || GENERATION.load(Ordering::Acquire) != ticket {
                return;
            }
        }
    }
}
