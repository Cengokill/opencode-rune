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
fn display_id_prefers_the_custom_sound_over_the_builtin() {
    let mut sounds = Sounds::default();
    assert_eq!(sounds.display_id("questions"), Some("staplebops-05"));
    sounds.set_custom("questions", Some("excuse-moi.wav".to_owned()));
    assert_eq!(sounds.display_id("questions"), Some("custom:questions"));
    assert_eq!(sounds.display_id("agent"), Some("staplebops-01"));
    assert_eq!(sounds.display_id("unknown"), None);
    assert_eq!(Sounds::custom_static_id("finale"), Some("custom:finale"));
    assert_eq!(Sounds::custom_static_id("unknown"), None);
}

#[test]
fn sound_options_lead_with_the_custom_sound_of_the_event_only() {
    let mut sounds = Sounds::default();
    sounds.set_custom("questions", Some("excuse-moi j'ai une question.wav".to_owned()));
    let options = Sounds::sound_options(&sounds, "questions");
    assert_eq!(options[0], ("custom:questions".to_owned(), "excuse-moi j'ai une question.wav".to_owned()));
    assert_eq!(options[1].0, "none");
    assert_eq!(options.len(), SOUNDS.len() + 2);
    assert!(!options[1..].iter().any(|(id, _)| id == "custom:questions"));
    let other = Sounds::sound_options(&sounds, "errors");
    assert_eq!(other.len(), SOUNDS.len() + 1);
    assert!(other.iter().all(|(id, _)| !id.starts_with("custom:")));
}

#[test]
fn apply_sound_choice_keeps_custom_on_custom_pick_and_replaces_it_on_builtin_pick() {
    let mut sounds = Sounds::default();
    sounds.set_custom("questions", Some("excuse-moi.wav".to_owned()));
    assert!(sounds.apply_sound_choice("questions", "custom:questions"));
    assert_eq!(sounds.custom_file("questions"), Some("excuse-moi.wav"));
    assert_eq!(sounds.questions.as_deref(), Some("staplebops-05"));
    assert!(sounds.apply_sound_choice("questions", "bip-bop-10"));
    assert_eq!(sounds.custom_file("questions"), None);
    assert_eq!(sounds.questions.as_deref(), Some("bip-bop-10"));
    assert!(sounds.apply_sound_choice("questions", "none"));
    assert_eq!(sounds.questions, None);
    assert_eq!(sounds.display_id("questions"), None);
}

#[test]
fn apply_sound_choice_rejects_unknown_and_other_events_custom_ids() {
    let mut sounds = Sounds::default();
    sounds.set_custom("questions", Some("excuse-moi.wav".to_owned()));
    assert!(!sounds.apply_sound_choice("questions", "custom:agent"));
    assert!(!sounds.apply_sound_choice("questions", "no-such-sound"));
    assert!(!sounds.apply_sound_choice("unknown", "bip-bop-01"));
    assert_eq!(sounds.custom_file("questions"), Some("excuse-moi.wav"));
    assert_eq!(sounds.questions.as_deref(), Some("staplebops-05"));
    assert!(!Sounds::default().apply_sound_choice("questions", "custom:questions"));
    assert!(!Sounds::is_sound_choice("questions", "custom:agent"));
    assert!(Sounds::is_sound_choice("questions", "custom:questions"));
    assert!(Sounds::is_sound_choice("questions", "none"));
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

#[test]
fn a_long_custom_file_name_is_shortened_in_the_dropdown_and_keeps_its_extension() {
    let mut sounds = Sounds::default();
    let long = "excuse-moi j'ai une question très importante à te poser maintenant.wav";
    sounds.set_custom("questions", Some(long.to_owned()));
    let label = &Sounds::sound_options(&sounds, "questions")[0].1;
    assert_eq!(label.chars().count(), 40);
    assert!(label.starts_with("excuse-moi") && label.ends_with(".wav") && label.contains('…'), "{label}");
    // The stored name is untouched: the row's description still says it in full.
    assert_eq!(sounds.custom_file("questions"), Some(long));
}

#[test]
fn reset_restores_the_default_sound_of_one_event_only() {
    let mut sounds = Sounds::default();
    assert!(sounds.is_default_sound("questions"));
    sounds.apply_sound_choice("questions", "none");
    assert!(!sounds.is_default_sound("questions"));
    sounds.set_custom("questions", Some("excuse-moi.wav".to_owned()));
    sounds.set_custom("errors", Some("oups.wav".to_owned()));
    sounds.reset_sound("questions");
    assert_eq!(sounds.display_id("questions"), Some("staplebops-05"));
    assert_eq!(sounds.custom_file("questions"), None);
    assert!(sounds.is_default_sound("questions"));
    assert_eq!(sounds.custom_file("errors"), Some("oups.wav"));
}

#[test]
fn each_event_keeps_its_own_volume() {
    let mut sounds = Sounds::default();
    assert_eq!(sounds.percent("questions"), 100);
    assert_eq!(sounds.percent("achievement"), ACHIEVEMENT_VOLUME);
    sounds.set_volume("questions", 40);
    sounds.set_volume("errors", 250);
    assert_eq!((sounds.percent("questions"), sounds.percent("errors"), sounds.percent("agent")), (40, 100, 100));
    let back = Sounds::from_json(&sounds.to_json());
    assert_eq!(back.volume, sounds.volume);
}

#[test]
fn the_discreet_display_sets_the_volume_of_the_two_achievement_sounds_only() {
    let mut sounds = Sounds { achievement_display: AchievementDisplay::Discreet, ..Sounds::default() };
    sounds.set_volume("agent", 30);
    assert_eq!(sounds.percent("achievement"), DISCREET_VOLUME);
    assert_eq!(sounds.percent("finale"), DISCREET_VOLUME);
    assert_eq!(sounds.percent("agent"), 30);
}

#[test]
fn a_file_from_before_gives_the_finale_the_achievements_volume() {
    let old = Sounds::from_json(&serde_json::json!({ "achievementVolume": 60 }));
    assert_eq!((old.volume("achievement"), old.volume("finale"), old.volume("agent")), (60, 60, 100));
    let mut split = old;
    split.set_volume("finale", ACHIEVEMENT_VOLUME);
    assert_eq!(Sounds::from_json(&split.to_json()).volume("finale"), ACHIEVEMENT_VOLUME);
}
