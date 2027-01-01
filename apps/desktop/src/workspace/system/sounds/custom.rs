//! Custom notification sounds: copy a picked file into `<data>/sounds/custom/<event>.wav`,
//! play that cache, and fall back to the dropdown's built-in clip when the cache is missing.

use std::path::{Path, PathBuf};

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
    let wav = encode_wav(name, bytes)?;
    let path = wav_path(event).ok_or(CustomSoundError::Unreadable)?;
    write_atomic(&path, &wav).map_err(|_| CustomSoundError::Unreadable)
}

/// Deletes the cached WAV of `event`, if it exists.
pub fn remove_file(event: &str) {
    if let Some(path) = wav_path(event) {
        std::fs::remove_file(path).ok();
    }
}

/// Plays the cached custom WAV of `event` at `percent`.
pub fn play(event: &str, percent: u8) {
    let Some(path) = wav_path(event) else { return };
    #[cfg(target_os = "windows")]
    {
        let Ok(bytes) = std::fs::read(&path) else { return };
        super::platform::play_wav(bytes.into_boxed_slice(), percent);
    }
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    {
        super::platform::play_file(&path, percent);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (path, percent);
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
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() > 44 && m.len() <= MAX_CUSTOM_WAV_BYTES as u64)
}

fn encode_wav(name: &str, bytes: &[u8]) -> Result<Vec<u8>, CustomSoundError> {
    let ext = opencode_feature_settings::prefs::custom_sound_extension(name);
    let clip = rune::AudioClip::decode_with_hint(bytes.to_vec(), ext, rune::AudioTrim::Auto)
        .map_err(|_| CustomSoundError::Undecodable)?;
    let wav = pcm16_wav(clip.sample_rate(), clip.channels(), clip.samples())?;
    if wav.len() > MAX_CUSTOM_WAV_BYTES {
        return Err(CustomSoundError::TooLarge);
    }
    Ok(wav)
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
