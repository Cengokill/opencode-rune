//! Custom notification sounds: copy a picked file into `<data>/sounds/custom/<event>.wav`,
//! play that cache, and fall back to the dropdown's built-in clip when the cache is missing.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use opencode_feature_settings::prefs::{
    validate_custom_sound, CustomSoundError, Sounds, MAX_CUSTOM_SOUND_BYTES,
};

/// Longest decoded WAV kept for a custom clip, matching packed clips (`MAX_WAV_BYTES`).
pub const MAX_CUSTOM_WAV_BYTES: usize = 16 * 1024 * 1024;

/// The clip `event` should play: its custom cache when that file is readable, otherwise the
/// dropdown's built-in id. A missing or unreadable cache is logged and ignored.
pub fn clip_for<'a>(sounds: &'a Sounds, event: &str) -> Option<&'a str> {
    if sounds.has_custom(event) {
        if ready(event) {
            return Sounds::custom_static_id(event);
        }
        eprintln!("custom sound for {event} is missing or unreadable; using the built-in clip");
    }
    sounds.builtin(event)
}

/// Whether `<data>/sounds/custom/<event>.wav` is a readable non-empty file.
pub fn ready(event: &str) -> bool {
    wav_path(event).is_some_and(|path| readable_wav(&path))
}

/// Validates, decodes and writes `bytes` as the custom WAV of `event`. Settings stay unchanged.
pub fn import_bytes(event: &str, name: &str, bytes: &[u8]) -> Result<(), CustomSoundError> {
    if Sounds::custom_index(event).is_none() {
        return Err(CustomSoundError::Format);
    }
    validate_custom_sound(name, Some(bytes.len() as u64))?;
    if bytes.len() as u64 > MAX_CUSTOM_SOUND_BYTES {
        return Err(CustomSoundError::TooLarge);
    }
    reject_if_header_too_large(bytes)?;
    let wav = encode_wav(name, bytes)?;
    let path = wav_path(event).ok_or(CustomSoundError::Unreadable)?;
    write_atomic(&path, &wav).map_err(|_| CustomSoundError::Unreadable)
}

/// Finished background import, taken by the settings poll.
pub struct ImportDone {
    pub event: String,
    pub name: String,
    pub result: Result<(), CustomSoundError>,
}

enum ImportState {
    Idle,
    Running,
    Done(ImportDone),
}

enum ImportEvent {
    Start,
    Finish(ImportDone),
    Take,
}

enum ImportEffect {
    None,
    Spawn,
    Deliver(ImportDone),
}

static IMPORT: Mutex<ImportState> = Mutex::new(ImportState::Idle);
static WAKER: Mutex<Option<Arc<dyn Fn() + Send + Sync>>> = Mutex::new(None);

fn import_step(state: &mut ImportState, event: ImportEvent) -> ImportEffect {
    let prev = std::mem::replace(state, ImportState::Idle);
    match (prev, event) {
        (ImportState::Idle, ImportEvent::Start) => {
            *state = ImportState::Running;
            ImportEffect::Spawn
        }
        (ImportState::Running, ImportEvent::Finish(done)) => {
            *state = ImportState::Done(done);
            ImportEffect::None
        }
        (ImportState::Done(done), ImportEvent::Take) => ImportEffect::Deliver(done),
        (ImportState::Done(done), ImportEvent::Start) => {
            *state = ImportState::Done(done);
            ImportEffect::None
        }
        (prev, _) => {
            *state = prev;
            ImportEffect::None
        }
    }
}

/// Starts decoding `bytes` off the UI thread. Immediate name/size/header refusals stay synchronous.
pub fn start_import(event: &str, name: &str, bytes: Vec<u8>, waker: Option<Arc<dyn Fn() + Send + Sync>>) -> Result<(), CustomSoundError> {
    if Sounds::custom_index(event).is_none() {
        return Err(CustomSoundError::Format);
    }
    validate_custom_sound(name, Some(bytes.len() as u64))?;
    reject_if_header_too_large(&bytes)?;
    {
        let mut state = IMPORT.lock().unwrap_or_else(|e| e.into_inner());
        if !matches!(import_step(&mut state, ImportEvent::Start), ImportEffect::Spawn) {
            return Err(CustomSoundError::Unreadable);
        }
    }
    *WAKER.lock().unwrap_or_else(|e| e.into_inner()) = waker;
    let event = event.to_owned();
    let name = name.to_owned();
    if std::thread::Builder::new()
        .name("opencode-sound-import".into())
        .spawn(move || {
            let result = import_bytes(&event, &name, &bytes);
            let done = ImportDone { event, name, result };
            let mut state = IMPORT.lock().unwrap_or_else(|e| e.into_inner());
            import_step(&mut state, ImportEvent::Finish(done));
            drop(state);
            if let Some(wake) = WAKER.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                wake();
            }
        })
        .is_err()
    {
        let mut state = IMPORT.lock().unwrap_or_else(|e| e.into_inner());
        *state = ImportState::Idle;
        return Err(CustomSoundError::Unreadable);
    }
    Ok(())
}

/// Takes a finished import, if the worker has completed.
pub fn take_import() -> Option<ImportDone> {
    let mut state = IMPORT.lock().unwrap_or_else(|e| e.into_inner());
    match import_step(&mut state, ImportEvent::Take) {
        ImportEffect::Deliver(done) => Some(done),
        ImportEffect::None | ImportEffect::Spawn => None,
    }
}

/// Deletes the cached WAV of `event`, if it exists.
pub fn remove_file(event: &str) {
    if let Some(path) = wav_path(event) {
        std::fs::remove_file(path).ok();
    }
}

/// Plays the cached custom WAV of `event` at `percent`. `false` when the cache cannot be played,
/// so the caller can fall back to the dropdown clip. On Windows the file is read off the UI thread;
/// `fallback` plays if `PlaySoundW` then refuses the buffer.
pub fn play(event: &str, percent: u8, fallback: Option<&str>) -> bool {
    let Some(path) = wav_path(event) else { return false };
    if !readable_wav(&path) {
        return false;
    }
    #[cfg(target_os = "windows")]
    {
        let fallback = fallback.map(str::to_owned);
        std::thread::Builder::new()
            .name("opencode-sound-custom".into())
            .spawn(move || {
                let Ok(bytes) = std::fs::read(&path) else {
                    if let Some(id) = fallback.as_deref() {
                        super::play_at(id, percent);
                    }
                    return;
                };
                if !super::platform::play_wav(bytes.into_boxed_slice(), percent)
                    && let Some(id) = fallback.as_deref()
                {
                    super::play_at(id, percent);
                }
            })
            .is_ok()
    }
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    {
        let _ = fallback;
        super::platform::play_file(&path, percent);
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (path, percent, fallback);
        false
    }
}

pub(super) fn wav_path(event: &str) -> Option<PathBuf> {
    Sounds::custom_index(event)?;
    Some(custom_dir()?.join(format!("{event}.wav")))
}

fn custom_dir() -> Option<PathBuf> {
    crate::dirs::data().map(|d| d.join("sounds").join("custom"))
}

fn readable_wav(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else { return false };
    if !meta.is_file() || meta.len() <= 44 || meta.len() > MAX_CUSTOM_WAV_BYTES as u64 {
        return false;
    }
    let Ok(mut file) = std::fs::File::open(path) else { return false };
    let mut header = [0u8; 44];
    if file.read_exact(&mut header).is_err() {
        return false;
    }
    header[0..4] == *b"RIFF"
        && header[8..12] == *b"WAVE"
        && header[36..40] == *b"data"
        && u16::from_le_bytes([header[20], header[21]]) == 1
        && matches!(u16::from_le_bytes([header[22], header[23]]), 1 | 2)
        && u16::from_le_bytes([header[34], header[35]]) == 16
}

fn encode_wav(name: &str, bytes: &[u8]) -> Result<Vec<u8>, CustomSoundError> {
    let ext = opencode_feature_settings::prefs::custom_sound_extension(name);
    let clip = rune::AudioClip::decode_with_hint(bytes.to_vec(), ext, rune::AudioTrim::Auto)
        .map_err(|_| CustomSoundError::Undecodable)?;
    // `PlaySoundW` plays mono and stereo PCM. Wider layouts stay silent, so fold them to stereo
    // before the cache is written.
    let channels = clip.channels().min(2);
    if wav_len(clip.total_frames(), channels).is_none_or(|n| n > MAX_CUSTOM_WAV_BYTES) {
        return Err(CustomSoundError::TooLarge);
    }
    let mixed;
    let samples = if clip.channels() <= 2 {
        clip.samples()
    } else {
        mixed = downmix_stereo(clip.samples(), clip.channels());
        mixed.as_slice()
    };
    let wav = pcm16_wav(clip.sample_rate(), channels, samples)?;
    if wav.len() > MAX_CUSTOM_WAV_BYTES {
        return Err(CustomSoundError::TooLarge);
    }
    Ok(wav)
}

fn wav_len(frames: u64, channels: u16) -> Option<usize> {
    let data = usize::try_from(frames).ok()?.checked_mul(usize::from(channels))?.checked_mul(2)?;
    44usize.checked_add(data)
}

/// Rejects a WAV or FLAC whose header already shows the cached clip would exceed the WAV cap.
fn reject_if_header_too_large(bytes: &[u8]) -> Result<(), CustomSoundError> {
    if let Some((frames, channels)) = wav_frames(bytes).or_else(|| flac_frames(bytes)) {
        let channels = channels.min(2);
        if wav_len(frames, channels).is_none_or(|n| n > MAX_CUSTOM_WAV_BYTES) {
            return Err(CustomSoundError::TooLarge);
        }
    }
    Ok(())
}

fn wav_frames(bytes: &[u8]) -> Option<(u64, u16)> {
    if bytes.get(0..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut at = 12usize;
    let mut channels = None;
    let mut bits = None;
    let mut data_len = None;
    while at + 8 <= bytes.len() {
        let id = bytes.get(at..at + 4)?;
        let size = u32::from_le_bytes(bytes.get(at + 4..at + 8)?.try_into().ok()?) as usize;
        let body = at + 8;
        if id == b"fmt " && size >= 16 {
            channels = Some(u16::from_le_bytes(bytes.get(body + 2..body + 4)?.try_into().ok()?));
            bits = Some(u16::from_le_bytes(bytes.get(body + 14..body + 16)?.try_into().ok()?));
        } else if id == b"data" {
            data_len = Some(size);
            break;
        }
        at = body.checked_add(size)?.checked_add(size % 2)?;
    }
    let channels = channels.filter(|c| *c > 0)?;
    let bits = bits.filter(|b| *b > 0)?;
    let frame_bytes = usize::from(channels).checked_mul(usize::from(bits) / 8)?;
    if frame_bytes == 0 {
        return None;
    }
    Some(((data_len? / frame_bytes) as u64, channels))
}

fn flac_frames(bytes: &[u8]) -> Option<(u64, u16)> {
    if bytes.get(0..4)? != b"fLaC" {
        return None;
    }
    let header = *bytes.get(4)?;
    if header & 0x7f != 0 {
        return None;
    }
    let len = u32::from_be_bytes([0, *bytes.get(5)?, *bytes.get(6)?, *bytes.get(7)?]) as usize;
    if len < 34 {
        return None;
    }
    let info = bytes.get(8..8 + 34)?;
    let packed = u64::from_be_bytes(info.get(10..18)?.try_into().ok()?);
    let channels = (((packed >> 41) & 0x7) as u16) + 1;
    let frames = packed & 0xf_ffff_ffff;
    (frames > 0).then_some((frames, channels))
}

/// Folds interleaved frames wider than stereo into stereo: the first two channels stay, and the
/// rest are mixed equally into both.
fn downmix_stereo(samples: &[f32], channels: u16) -> Vec<f32> {
    let width = usize::from(channels);
    let frames = samples.len() / width;
    let mut out = Vec::with_capacity(frames.saturating_mul(2));
    let rest = (width.saturating_sub(2)) as f32;
    for frame in samples.chunks_exact(width) {
        let extra = if rest > 0.0 { frame[2..].iter().sum::<f32>() / rest } else { 0.0 };
        let mix = extra * 0.5;
        out.push((frame[0] + mix).clamp(-1.0, 1.0));
        out.push((frame.get(1).copied().unwrap_or(frame[0]) + mix).clamp(-1.0, 1.0));
    }
    out
}

/// Canonical 44-byte 16-bit PCM WAV, the layout `PlaySoundW` and `fork::scaled` expect.
pub(super) fn pcm16_wav(sample_rate: u32, channels: u16, samples: &[f32]) -> Result<Vec<u8>, CustomSoundError> {
    if sample_rate == 0 || channels == 0 || samples.is_empty() || !samples.len().is_multiple_of(usize::from(channels)) {
        return Err(CustomSoundError::Undecodable);
    }
    let data_len = samples.len().checked_mul(2).ok_or(CustomSoundError::TooLarge)?;
    let riff_len = 36usize.checked_add(data_len).ok_or(CustomSoundError::TooLarge)?;
    let mut out = Vec::with_capacity(44 + data_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(riff_len as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    let byte_rate = sample_rate.saturating_mul(u32::from(channels)).saturating_mul(2);
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&(channels.saturating_mul(2)).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for sample in samples {
        let v = (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    Ok(out)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().ok_or_else(|| std::io::Error::other("custom sound path has no folder"))?;
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".{}.{}.tmp", path.file_stem().and_then(|s| s.to_str()).unwrap_or("clip"), std::process::id()));
    std::fs::write(&tmp, bytes)?;
    if std::fs::rename(&tmp, path).is_err() {
        std::fs::remove_file(path).ok();
        std::fs::rename(&tmp, path)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "custom_tests.rs"]
mod tests;
