use super::*;

#[test]
fn every_clip_of_the_sounds_folder_is_packed() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sounds");
    let mut missing: Vec<String> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".wav").map(str::to_owned))
        .filter(|id| !clip_ids().any(|clip| clip == id))
        .collect();
    missing.sort();
    assert_eq!(missing, Vec::<String>::new());
}

#[test]
fn an_achievement_clip_is_told_apart_from_an_alert() {
    assert!(is_achievement("success-01") && is_achievement("finale-02-secrets"));
    assert!(!is_achievement("alert-01"));
}

#[cfg(target_os = "windows")]
#[test]
fn a_quieter_clip_has_scaled_samples_and_silence_after_it() {
    let mut wav = vec![0u8; 44];
    wav[0..4].copy_from_slice(b"RIFF");
    wav[8..12].copy_from_slice(b"WAVE");
    wav[34..36].copy_from_slice(&16u16.to_le_bytes());
    wav[36..40].copy_from_slice(b"data");
    wav.extend_from_slice(&1000i16.to_le_bytes());
    let out = scaled(&wav, 25).unwrap_or_default();
    assert_eq!(out.get(44..46), Some(&250i16.to_le_bytes()[..]));
    assert!(out.len() > wav.len() && out[wav.len()..].iter().all(|b| *b == 0));
}
