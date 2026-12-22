//! The fork's identity on Windows. Its releases are built on the `dev` channel and must never
//! take the official OpenCode Dev app's name, AppUserModelID or `opencode` scheme, or the two
//! installs would share a taskbar button, notifications, links and an uninstall entry.

use super::*;

fn dev() -> Product {
    Product::from_build(None, None, Some("dev"), None, "2026.12.5")
}

#[test]
fn a_dev_release_keeps_the_forks_identity() {
    let p = dev();
    assert_eq!(p.name(), "OpenCode (Rune)");
    assert_eq!(p.id(), "anomaly.opencode-rune");
    assert_eq!(p.scheme(), "opencode-rune");
    assert_eq!(p.folder(), "OpenCode Rune");
    assert_eq!(p.family(), "anomaly.opencode-rune");
}

#[test]
fn a_dev_release_never_takes_an_official_identity() {
    let p = dev();
    for official in ["ai.opencode.desktop", "ai.opencode.desktop.dev", "ai.opencode.desktop.local"] {
        assert_ne!(p.id(), official);
        assert_ne!(p.folder(), official);
    }
    assert_ne!(p.name(), "OpenCode Dev");
    assert_ne!(p.scheme(), OPENCODE_SCHEME);
}

#[test]
fn a_local_build_has_its_own_identity() {
    for channel in [None, Some(""), Some("local")] {
        let p = Product::from_build(None, None, channel, None, "0.0.0");
        assert_eq!(p.id(), "anomaly.opencode-rune.dev");
        assert_eq!(p.scheme(), "opencode-rune-dev");
    }
}

#[test]
fn what_the_build_sets_wins() {
    let p = Product::from_build(Some("Mon Rune"), Some("exemple.id"), Some("dev"), Some("MonSchema"), "1.0.0");
    assert_eq!(p.name(), "Mon Rune");
    assert_eq!(p.id(), "exemple.id");
    assert_eq!(p.scheme(), "monschema");
    assert_eq!(p.folder(), "Mon Rune");
    assert_eq!(p.version(), "1.0.0");
}

#[test]
fn folder_names_drop_parentheses_and_extra_spaces() {
    assert_eq!(folder_of("OpenCode (Rune)  Beta"), "OpenCode Rune Beta");
    assert_eq!(folder_of("  Rune "), "Rune");
}

#[test]
fn the_toast_activator_is_a_stable_version_4_guid() {
    let guid = dev().toast_activator();
    assert_eq!(guid, dev().toast_activator());
    assert_eq!(guid.len(), 38);
    assert_eq!(&guid[15..16], "4");
    assert!(matches!(&guid[20..21], "8" | "9" | "a" | "b"));
    assert_ne!(guid, Product::from_build(None, None, Some("local"), None, "0").toast_activator());
}
