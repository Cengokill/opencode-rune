//! Cengokill's fork: the achievements' clips and the volume a clip plays at.

use super::platform;

/// Every packed clip's id.
fn clip_ids() -> impl Iterator<Item = &'static str> {
    opencode_platform::packed_sounds::NAMES.split('\0')
}

/// Plays sound `id` at `percent` of its volume (0 to 100).
pub fn play_at(id: &str, percent: u8) {
    if crate::headless() {
        return;
    }
    if let Some(event) = crate::settings::Sounds::custom_id_event(id) {
        super::custom::play(event, percent.min(100));
        return;
    }
    let Some(idx) = clip_ids().position(|clip| clip == id) else { return };
    platform::play(id, idx, percent.min(100));
}

/// Plays the `variant` of sound `id` at `percent`, or `id` itself when it has none.
pub fn play_variant_at(id: &str, variant: &str, percent: u8) {
    let own = clip_ids().find(|c| c.strip_prefix(id).and_then(|rest| rest.strip_prefix('-')) == Some(variant));
    play_at(own.unwrap_or(id), percent);
}

/// Whether `id` is one of the achievements' clips, which follow their own volume
/// (Cengokill's fork).
pub fn is_achievement(id: &str) -> bool {
    id.starts_with("success-")
        || id.starts_with("finale-")
        || matches!(crate::settings::Sounds::custom_id_event(id), Some("achievement" | "finale"))
}

/// Bytes of silence after a clip played from the heap.
#[cfg(target_os = "windows")]
const TAIL: usize = 128 * 1024;

/// The 16-bit PCM `wav` with every sample scaled to `percent`, silence after it; `None` when it
/// is not that.
#[cfg(target_os = "windows")]
pub(super) fn scaled(wav: &[u8], percent: u8) -> Option<Vec<u8>> {
    let is = |at: usize, tag: &[u8]| wav.get(at..at + tag.len()) == Some(tag);
    let bits = wav.get(34..36).map(|b| u16::from_le_bytes([b[0], b[1]]));
    if !(is(0, b"RIFF") && is(8, b"WAVE") && is(36, b"data") && bits == Some(16)) {
        return None;
    }
    // `PlaySound` may read past the end of a clip in memory: silence follows the copy, not what
    // the heap holds.
    let mut out = Vec::with_capacity(wav.len() + TAIL);
    out.extend_from_slice(wav);
    out.resize(wav.len() + TAIL, 0);
    for sample in out.get_mut(44..wav.len())?.as_chunks_mut::<2>().0 {
        let v = i32::from(i16::from_le_bytes(*sample)) * i32::from(percent) / 100;
        *sample = (v as i16).to_le_bytes();
    }
    Some(out)
}

#[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
/// The player's own volume argument for `percent`, when it has one; `aplay` has none.
pub(super) fn volume_args(player: &str, percent: u8) -> Vec<String> {
    let unit = f32::from(percent) / 100.0;
    match player {
        "afplay" => vec!["-v".into(), unit.to_string()],
        "pw-play" => vec!["--volume".into(), unit.to_string()],
        "paplay" => vec![format!("--volume={}", (unit * 65536.0).round() as u32)],
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "fork_tests.rs"]
mod tests;
