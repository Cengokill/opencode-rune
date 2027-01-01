#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use super::*;
use opencode_feature_settings::prefs::Sounds;

#[test]
fn pcm16_wav_writes_a_canonical_header_scaled_can_read() {
    let wav = pcm16_wav(44_100, 1, &[0.0, 0.5, -0.5]).unwrap();
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(&wav[36..40], b"data");
    assert_eq!(u16::from_le_bytes(wav[34..36].try_into().unwrap()), 16);
    assert_eq!(wav.len(), 44 + 6);
}

#[test]
fn a_missing_cache_file_is_not_ready() {
    assert!(!readable_wav(Path::new("missing-custom-sound.wav")));
}

#[test]
fn clip_for_without_custom_uses_the_dropdown() {
    let sounds = Sounds::default();
    assert_eq!(clip_for(&sounds, "agent"), sounds.builtin("agent"));
}

#[test]
fn no_custom_keeps_the_builtin_clip() {
    let sounds = Sounds::default();
    assert_eq!(clip_for(&sounds, "errors"), Some("nope-03"));
}

#[test]
fn import_rejects_bad_format_and_oversize_before_writing() {
    assert_eq!(import_bytes("agent", "notes.txt", b"abc"), Err(CustomSoundError::Format));
    let huge = vec![0u8; (MAX_CUSTOM_SOUND_BYTES as usize) + 1];
    assert_eq!(import_bytes("agent", "clip.wav", &huge), Err(CustomSoundError::TooLarge));
}

#[test]
fn undecodable_bytes_are_refused() {
    assert_eq!(import_bytes("agent", "clip.mp3", b"not audio"), Err(CustomSoundError::Undecodable));
}
