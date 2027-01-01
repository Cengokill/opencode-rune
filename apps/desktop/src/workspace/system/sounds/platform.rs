//! Platform playback for notification clips: `PlaySoundW` on Windows, the page's `<audio>` in a
//! browser, and the system player on macOS and Linux.

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod win {
    use std::ffi::c_void;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use rune::time::Instant;

    const SND_ASYNC: u32 = 0x0001;
    const SND_NODEFAULT: u32 = 0x0002;
    const SND_MEMORY: u32 = 0x0004;
    /// Packed clips finish well before this. Custom clips keep the buffer until their WAV ends.
    const SOFT_TRIM_AFTER: Duration = Duration::from_secs(5);
    /// Extra time after the parsed duration so `PlaySoundW` can finish the last samples.
    const TRIM_SLACK: Duration = Duration::from_millis(250);

    type ActiveSound = (Box<[u8]>, Instant, Duration);

    static ACTIVE: Mutex<Option<ActiveSound>> = Mutex::new(None);
    static ACTIVE_BYTES: AtomicUsize = AtomicUsize::new(0);

    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(sound: *const u16, module: *mut c_void, flags: u32) -> i32;
    }

    fn stop_sound() -> bool {
        // SAFETY: Null `sound` with `flags == 0` stops any async `PlaySoundW` playback
        // synchronously before returning; prior `SND_MEMORY` buffers are safe to drop when `!= 0`.
        unsafe { PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0) != 0 }
    }

    /// `PlaySound` from one decoded clip. Below full volume its samples are scaled first, as
    /// `PlaySound` has no volume. Custom clips may exceed the packed clips' size.
    pub fn play(_: &str, idx: usize, percent: u8) {
        let Some(bytes) = super::super::packed::decode(idx) else { return };
        play_wav(bytes, percent);
    }

    /// Plays a 16-bit PCM WAV already in memory. `false` when `PlaySoundW` refuses the buffer.
    pub fn play_wav(bytes: Box<[u8]>, percent: u8) -> bool {
        let bytes = super::super::fork::scaled(&bytes, percent).map_or(bytes, Vec::into_boxed_slice);
        let len = bytes.len();
        let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        let duration = wav_duration(&bytes).unwrap_or(SOFT_TRIM_AFTER);
        let prev = active.replace((bytes, Instant::now(), duration));
        let ptr: *const u16 = active.as_ref().map_or(std::ptr::null(), |(buf, _, _)| buf.as_ptr().cast());
        // SAFETY: `ptr` borrows the non-empty heap WAV already moved into `ACTIVE`, `prev` stays
        // alive until `PlaySoundW` succeeds or `stop_sound()` returns `true` (else restored), and
        // `ACTIVE` stays locked until the call completes. Null module is valid for `SND_MEMORY`.
        let ok = unsafe { PlaySoundW(ptr, std::ptr::null_mut(), SND_ASYNC | SND_NODEFAULT | SND_MEMORY) != 0 };
        let (drop_prev, rejected) = if ok {
            ACTIVE_BYTES.store(len, Ordering::Release);
            (prev, None)
        } else if let Some(old) = prev {
            if stop_sound() {
                ACTIVE_BYTES.store(0, Ordering::Release);
                (Some(old), active.take())
            } else {
                ACTIVE_BYTES.store(old.0.len(), Ordering::Release);
                (None, active.replace(old))
            }
        } else {
            ACTIVE_BYTES.store(0, Ordering::Release);
            (None, active.take())
        };
        drop(active);
        drop(drop_prev);
        drop(rejected);
        ok
    }

    /// Evicts the retained buffer only after `PlaySoundW` stops playback (`!= 0`).
    pub fn trim(force: bool) {
        if ACTIVE_BYTES.load(Ordering::Acquire) == 0 { return; }
        let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        if !active.as_ref().is_some_and(|(_, at, duration)| {
            let finished = at.elapsed() >= *duration + TRIM_SLACK;
            // Never cut a clip that is still playing. Rest (`force`) may evict as soon as it
            // ends; the active sweep still waits out `SOFT_TRIM_AFTER` for packed clips.
            finished && (force || at.elapsed() >= SOFT_TRIM_AFTER)
        }) {
            return;
        }
        if !stop_sound() { return; }
        ACTIVE_BYTES.store(0, Ordering::Release);
        let prev = active.take();
        drop(active);
        drop(prev);
    }

    #[cfg(feature = "perf-monitor")]
    pub fn estimated_bytes() -> usize { ACTIVE_BYTES.load(Ordering::Relaxed) }

    /// Duration of a canonical 16-bit PCM WAV, ignoring any silence tail after the `data` chunk.
    fn wav_duration(wav: &[u8]) -> Option<Duration> {
        let channels = u16::from_le_bytes(wav.get(22..24)?.try_into().ok()?);
        let sample_rate = u32::from_le_bytes(wav.get(24..28)?.try_into().ok()?);
        let bits = u16::from_le_bytes(wav.get(34..36)?.try_into().ok()?);
        let data_len = u32::from_le_bytes(wav.get(40..44)?.try_into().ok()?) as usize;
        if wav.get(0..4)? != b"RIFF" || wav.get(8..12)? != b"WAVE" || wav.get(36..40)? != b"data" {
            return None;
        }
        if channels == 0 || sample_rate == 0 || bits != 16 || data_len == 0 {
            return None;
        }
        let frame_bytes = usize::from(channels).checked_mul(2)?;
        let frames = data_len / frame_bytes;
        let nanos = (frames as u128).saturating_mul(1_000_000_000) / u128::from(sample_rate);
        Some(Duration::from_nanos(u64::try_from(nanos).unwrap_or(u64::MAX)))
    }
}

/// The page's own audio, from the clip served beside it.
#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;

    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;

    thread_local! {
        /// The clip playing, which the next one stops, as `PlaySound` replaces.
        static PLAYING: RefCell<Option<web_sys::HtmlAudioElement>> = const { RefCell::new(None) };
        /// Shared rejection sink so browser autoplay refusals do not surface as unhandled rejections.
        static NOOP_CATCH: Closure<dyn FnMut(JsValue)> = Closure::new(|_: JsValue| {});
    }

    pub fn play(id: &str, _: usize, percent: u8) {
        let Ok(audio) = web_sys::HtmlAudioElement::new_with_src(&format!("sounds/{id}.wav")) else { return };
        audio.set_volume(f64::from(percent) / 100.0);
        // A page may play sound only after the person has used it; until then the browser refuses,
        // and the refusal is no error of ours.
        if let Ok(playing) = audio.play() {
            NOOP_CATCH.with(|f| drop(playing.catch(f)));
        }
        if let Some(last) = PLAYING.replace(Some(audio)) {
            let _ = last.pause();
        }
    }

}

#[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
mod unix {
    use std::io;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, ExitStatus, Stdio};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    struct Request {
        dir: PathBuf,
        path: PathBuf,
        idx: usize,
        /// The clip's volume, 0 to 100 (`play_at`).
        percent: u8,
        /// The WAV is already on disk (a custom sound); skip packed decoding.
        ready: bool,
    }

    /// Explicit lifecycle for the single on-demand playback worker (zero threads at rest).
    ///
    /// A spawned `Child` stays stored inside `Playing` or `Stopping` until the worker returns from
    /// `wait_unreaped` and takes ownership to call `Child::wait`. Only the worker ever reaps a
    /// child, so the OS keeps the child's PID reserved across both `SIGKILL` and `waitid`.
    enum State {
        Idle,
        /// A worker is spawning or active and will pick up `next` once its current step finishes.
        Queued(Request),
        /// The worker is caching or spawning its current clip with no active child or newer clip.
        Preparing,
        /// The worker is blocked in `wait_unreaped` for this unreaped child.
        Playing(Child),
        /// `SIGKILL` has been sent to `child` because `next` superseded it; `child` stays unreaped
        /// here until the worker wakes from `wait_unreaped` and reaps it.
        Stopping { child: Child, next: Request },
    }

    enum Event {
        Play(Request),
        SpawnFailed,
        TakeNext,
        Spawned(Child),
        Exited,
        Abort,
    }

    enum Effect {
        None,
        SpawnWorker,
        KillActive,
        Run(Request),
        Wait(u32),
        Discard(Child),
        Reap { child: Child, superseded: bool },
    }

    static STATE: Mutex<State> = Mutex::new(State::Idle);
    static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

    fn step(state: &mut State, event: Event) -> Effect {
        let prev = std::mem::replace(state, State::Idle);
        match (prev, event) {
            (State::Idle, Event::Play(next)) => {
                *state = State::Queued(next);
                Effect::SpawnWorker
            }
            (State::Queued(_) | State::Preparing, Event::Play(next)) => {
                *state = State::Queued(next);
                Effect::None
            }
            (State::Playing(child), Event::Play(next)) => {
                *state = State::Stopping { child, next };
                Effect::KillActive
            }
            (State::Stopping { child, .. }, Event::Play(next)) => {
                *state = State::Stopping { child, next };
                Effect::None
            }
            (State::Queued(_), Event::SpawnFailed) | (State::Preparing, Event::TakeNext) => {
                Effect::None
            }
            (State::Queued(next), Event::TakeNext) => {
                *state = State::Preparing;
                Effect::Run(next)
            }
            (State::Preparing, Event::Spawned(child)) => {
                let pid = child.id();
                *state = State::Playing(child);
                Effect::Wait(pid)
            }
            (State::Queued(next), Event::Spawned(child)) => {
                *state = State::Queued(next);
                Effect::Discard(child)
            }
            (State::Playing(child), Event::Exited) => {
                *state = State::Preparing;
                Effect::Reap { child, superseded: false }
            }
            (State::Stopping { child, next }, Event::Exited) => {
                *state = State::Queued(next);
                Effect::Reap { child, superseded: true }
            }
            (State::Playing(child) | State::Stopping { child, .. }, Event::Abort) => {
                Effect::Discard(child)
            }
            (State::Idle | State::Queued(_) | State::Preparing, Event::Abort) => Effect::None,
            (prev, Event::Spawned(child)) => {
                *state = prev;
                Effect::Discard(child)
            }
            (prev, _) => {
                *state = prev;
                Effect::None
            }
        }
    }

    /// Ensures `STATE` returns to `Idle` and any tracked child is reaped if the worker unwinds.
    struct WorkerGuard;

    impl Drop for WorkerGuard {
        fn drop(&mut self) {
            let abort = {
                let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                step(&mut state, Event::Abort)
            };
            if let Effect::Discard(child) = abort {
                reap(child);
            }
        }
    }

    fn enqueue(req: Request) {
        let spawn = {
            let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
            match step(&mut state, Event::Play(req)) {
                Effect::SpawnWorker => true,
                Effect::KillActive => {
                    // Signal while holding `STATE` so the worker cannot take and reap `child`
                    // (releasing its PID) before `SIGKILL` is delivered; `kill` is non-blocking.
                    if let State::Stopping { child, .. } = &mut *state {
                        child.kill().ok();
                    }
                    false
                }
                _ => false,
            }
        };
        if spawn
            && std::thread::Builder::new()
                .name("opencode-sound".into())
                .spawn(worker)
                .is_err()
        {
            let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
            step(&mut state, Event::SpawnFailed);
        }
    }

    /// The clip through the system's player: `afplay` on macOS, PipeWire's `pw-play`,
    /// PulseAudio's `paplay`, or ALSA's `aplay` elsewhere, decoded into the cache folder on first
    /// use (falling back to raw `sounds/<id>.wav` in unbundled dev macOS bundles).
    pub fn play(id: &str, idx: usize, percent: u8) {
        let Some(dir) = crate::dirs::data().map(|d| d.join("sounds")) else { return };
        let path = dir.join(format!("{id}.wav"));
        enqueue(Request { dir, path, idx, percent, ready: false });
    }

    /// Plays a custom WAV already written under the data folder.
    pub fn play_file(path: &Path, percent: u8) {
        let Some(dir) = path.parent().map(Path::to_path_buf) else { return };
        enqueue(Request { dir, path: path.to_path_buf(), idx: 0, percent, ready: true });
    }

    /// Custom WAV bytes are written to disk first; this host plays files.
    pub fn play_wav(_: Box<[u8]>, _: u8) -> bool { false }

    /// Decodes clip `idx` transiently and writes it to `path` atomically via a sibling temp file
    /// and `rename`, retaining zero persistent heap bytes once written (or when already cached).
    fn ensure_cached(dir: &Path, path: &Path, idx: usize) -> bool {
        let Some(expected_len) = super::super::packed::decoded_len(idx) else { return false };
        if std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == expected_len as u64) {
            return true;
        }
        if std::fs::create_dir_all(dir).is_err() {
            return false;
        }
        let Some(wav) = super::super::packed::decode(idx) else { return false };
        let wav_len = wav.len() as u64;
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("clip.wav");
        let tmp = dir.join(format!(".{file_name}.{}.{seq}.tmp", std::process::id()));
        if std::fs::write(&tmp, wav).is_err() {
            std::fs::remove_file(&tmp).ok();
            return false;
        }
        if std::fs::rename(&tmp, path).is_err() {
            std::fs::remove_file(&tmp).ok();
            return std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == wav_len);
        }
        true
    }

    fn reap(mut child: Child) {
        child.kill().ok();
        child.wait().ok();
    }

    fn is_superseded() -> bool {
        let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
        matches!(*state, State::Queued(_))
    }

    enum WaitOutcome {
        Exited,
        Failed,
    }

    /// Blocks until child `pid` has exited without reaping it (`WNOWAIT`), keeping its PID
    /// reserved by the kernel until the worker removes `Child` from `STATE` and calls
    /// `Child::wait` (matching `browser_pane::transport::os_proc::wait_unreaped`, assuming
    /// standard child-reaping semantics where `SIGCHLD` is not `SIG_IGN`).
    #[allow(unsafe_code)]
    fn wait_unreaped(pid: u32) -> WaitOutcome {
        loop {
            // SAFETY: `siginfo_t` is a C POD struct filled by `waitid`; `pid` belongs to our live,
            // unreaped `Child` stored in `STATE` (only this worker ever calls `Child::wait`), and
            // `P_PID` with `WEXITED | WNOWAIT` only observes exit without reaping it.
            let rc = unsafe {
                let mut info: libc::siginfo_t = std::mem::zeroed();
                libc::waitid(
                    libc::P_PID,
                    libc::id_t::from(pid),
                    &raw mut info,
                    libc::WEXITED | libc::WNOWAIT,
                )
            };
            if rc == 0 {
                return WaitOutcome::Exited;
            }
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            if err.raw_os_error() == Some(libc::ECHILD) {
                return WaitOutcome::Exited;
            }
            return WaitOutcome::Failed;
        }
    }

    enum PollOutcome {
        Status(ExitStatus),
        Gone(io::Error),
        KillAndWait(io::Error),
    }

    /// Fallback when `waitid` fails with an unexpected error (for example `EPERM`, `EINVAL`, or
    /// `ENOSYS` in a restricted sandbox): keeps `Child` inside `STATE` so a superseding `play` can
    /// still signal it, sleeping outside the lock between `try_wait` polls until it exits or errors.
    fn poll_until_exited() -> Option<(io::Result<ExitStatus>, bool)> {
        loop {
            let (outcome, exited) = {
                let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                let child = match &mut *state {
                    State::Playing(child) | State::Stopping { child, .. } => child,
                    State::Idle | State::Queued(_) | State::Preparing => return None,
                };
                let outcome = match child.try_wait() {
                    Ok(Some(status)) => PollOutcome::Status(status),
                    Ok(None) => {
                        drop(state);
                        std::thread::sleep(Duration::from_millis(25));
                        continue;
                    }
                    Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                    Err(err) if err.raw_os_error() == Some(libc::ECHILD) => PollOutcome::Gone(err),
                    Err(err) => PollOutcome::KillAndWait(err),
                };
                (outcome, step(&mut state, Event::Exited))
            };
            let Effect::Reap { child, superseded } = exited else {
                return None;
            };
            return match outcome {
                PollOutcome::Status(status) => Some((Ok(status), superseded)),
                PollOutcome::Gone(err) => Some((Err(err), superseded)),
                PollOutcome::KillAndWait(err) => {
                    reap(child);
                    Some((Err(err), superseded))
                }
            };
        }
    }

    fn worker() {
        let guard = WorkerGuard;
        loop {
            let next = {
                let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                step(&mut state, Event::TakeNext)
            };
            let Effect::Run(req) = next else {
                // `TakeNext` already transitioned `STATE` to `Idle`; skip the unwind drop lock.
                std::mem::forget(guard);
                return;
            };
            if req.ready && !req.path.is_file() {
                continue;
            }
            if !req.ready && !ensure_cached(&req.dir, &req.path, req.idx) {
                #[cfg(bundle_assets)]
                if let Some(raw) = super::super::packed::raw_bundle_path(req.idx) {
                    run(&raw, req.percent);
                }
                continue;
            }
            run(&req.path, req.percent);
        }
    }

    fn run(path: &Path, percent: u8) {
        let players: &[&str] = if cfg!(target_os = "macos") {
            &["afplay"]
        } else {
            &["pw-play", "paplay", "aplay"]
        };
        for player in players {
            if is_superseded() {
                break;
            }
            let Ok(child) = Command::new(player)
                .args(super::super::fork::volume_args(player, percent))
                .arg(path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                continue;
            };
            let spawned = {
                let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                step(&mut state, Event::Spawned(child))
            };
            let pid = match spawned {
                Effect::Wait(pid) => pid,
                Effect::Discard(child) => {
                    reap(child);
                    break;
                }
                _ => break,
            };
            let (status, superseded) = match wait_unreaped(pid) {
                WaitOutcome::Exited => {
                    let exited = {
                        let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                        step(&mut state, Event::Exited)
                    };
                    let Effect::Reap { mut child, superseded } = exited else {
                        break;
                    };
                    (child.wait(), superseded)
                }
                WaitOutcome::Failed => {
                    let Some(result) = poll_until_exited() else {
                        break;
                    };
                    result
                }
            };
            // Only fall back to the next player after a confirmed non-zero/signaled exit (not
            // `Err`, such as `ECHILD` when `SIGCHLD` is `SIG_IGN` and auto-reaped the player).
            let failed = matches!(status, Ok(s) if !s.success());
            if superseded || !failed {
                break;
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub use win::{play, play_wav, trim};
#[cfg(all(target_os = "windows", feature = "perf-monitor"))]
pub use win::estimated_bytes;
#[cfg(target_arch = "wasm32")]
pub use web::play;
#[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
pub use unix::{play, play_file, play_wav};
