#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

#[test]
fn custom_extension_accepts_listed_formats_case_insensitively() {
    for name in ["a.wav", "B.MP3", "c.OgG", "d.flac", "e.m4a", "f.opus", "g.aac", "my.clip.mp3"] {
        assert_eq!(
            custom_sound_extension(name).unwrap().to_ascii_lowercase(),
            name.rsplit('.').next().unwrap().to_ascii_lowercase()
        );
    }
}

#[test]
fn custom_extension_rejects_paths_unknown_and_extensionless_names() {
    for name in ["a.txt", "a", ".mp3", "a.", "", "dir/a.mp3", "..\\a.mp3", "a.mp3 ", "a.wma"] {
        assert_eq!(custom_sound_extension(name), None, "{name}");
    }
}

#[test]
fn validate_custom_sound_checks_format_then_size() {
    assert_eq!(validate_custom_sound("a.mp3", Some(1)), Ok(()));
    assert_eq!(validate_custom_sound("a.mp3", Some(MAX_CUSTOM_SOUND_BYTES)), Ok(()));
    assert_eq!(validate_custom_sound("a.mp3", Some(MAX_CUSTOM_SOUND_BYTES + 1)), Err(CustomSoundError::TooLarge));
    assert_eq!(validate_custom_sound("a.mp3", None), Err(CustomSoundError::Unreadable));
    assert_eq!(validate_custom_sound("a.txt", Some(1)), Err(CustomSoundError::Format));
    assert_eq!(validate_custom_sound("a.txt", Some(MAX_CUSTOM_SOUND_BYTES + 1)), Err(CustomSoundError::Format));
}

#[test]
fn custom_serializes_without_touching_the_builtin_choice() {
    let mut sounds = Sounds::default();
    let builtin_before = sounds.agent.clone();
    sounds.set_custom("agent", Some("my clip.MP3".to_owned()));
    let json = sounds.to_json();
    assert_eq!(json["agentCustom"], "custom:agent");
    assert_eq!(json["agentCustomName"], "my clip.MP3");
    assert_eq!(json["agent"], builtin_before.as_deref().unwrap());
    let back = Sounds::from_json(&json);
    assert_eq!(back.custom_file("agent"), Some("my clip.MP3"));
    assert!(back.has_custom("agent"));
    assert_eq!(back.agent, builtin_before);
    assert!(!back.has_custom("errors"));
}

#[test]
fn custom_roundtrip_preserves_all_six_events() {
    let mut sounds = Sounds::default();
    for event in ["agent", "permissions", "questions", "errors", "achievement", "finale"] {
        sounds.set_custom(event, Some(format!("{event}.ogg")));
    }
    let back = Sounds::from_json(&sounds.to_json());
    assert_eq!(back, sounds);
}

#[test]
fn old_json_without_custom_keys_loads_as_no_custom() {
    let json = Sounds::default().to_json();
    assert!(json.get("agentCustom").is_none());
    let back = Sounds::from_json(&json);
    assert_eq!(back, Sounds::default());
}

#[test]
fn malformed_custom_ids_are_dropped_on_load() {
    let mut json = Sounds::default().to_json();
    json["agentCustom"] = serde_json::json!("../escape.mp3");
    json["errorsCustom"] = serde_json::json!("custom:unknown");
    json["finaleCustom"] = serde_json::json!(42);
    json["agentCustomName"] = serde_json::json!("../escape.mp3");
    let back = Sounds::from_json(&json);
    assert!(!back.has_custom("agent"));
    assert!(!back.has_custom("errors"));
    assert!(!back.has_custom("finale"));
}

#[test]
fn custom_ids_round_trip_through_the_six_events_only() {
    assert_eq!(Sounds::custom_id_event(&Sounds::custom_id("finale")), Some("finale"));
    assert_eq!(Sounds::custom_id_event("custom:unknown"), None);
    assert_eq!(Sounds::custom_id_event("finale-01"), None);
    assert_eq!(Sounds::builtin(&Sounds::default(), "agent"), Some("staplebops-01"));
    assert_eq!(Sounds::builtin(&Sounds::default(), "unknown"), None);
}

#[test]
fn a_custom_sound_counts_as_personal() {
    let mut sounds = Sounds::default();
    assert!(!sounds.personal());
    sounds.set_custom("errors", Some("boom.wav".to_owned()));
    assert!(sounds.personal());
}
