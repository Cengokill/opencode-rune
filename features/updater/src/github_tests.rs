//! The fork's own updates: where they come from, which tags are newer, which pages may open.

#![allow(clippy::unwrap_used)]

use super::*;

/// The fork updates from its own releases, never from the official feed.
#[test]
fn updates_come_from_the_forks_releases() {
    assert_eq!(LATEST, "https://api.github.com/repos/Cengokill/opencode-rune/releases/latest");
    assert!(RELEASE_PAGE.starts_with("https://github.com/Cengokill/opencode-rune/releases/tag/"));
    assert!(!LATEST.contains("opencode.ai"));
}

#[test]
fn a_local_build_never_checks() {
    assert!(platform("2026.12.5", "local").is_none());
    assert!(platform("2026.12.5", "stable").is_some());
}

#[test]
fn newer_tags() {
    assert_eq!(is_newer("v2026.12.6", "2026.12.5"), Ok(true));
    assert_eq!(is_newer("v2027.1.1", "v2026.12.30"), Ok(true));
    assert_eq!(is_newer("2026.12.5", "2026.12.5"), Ok(false));
    assert_eq!(is_newer("v2026.12.4", "2026.12.5"), Ok(false));
    assert_eq!(is_newer("v2026.12", "2026.12.0"), Ok(false));
    assert_eq!(is_newer("v2026.12.5+build7", "2026.12.5"), Ok(false));
}

#[test]
fn a_release_is_newer_than_its_own_pre_release() {
    assert_eq!(is_newer("v2026.12.5", "2026.12.5-test"), Ok(true));
    assert_eq!(is_newer("v2026.12.5-test", "2026.12.5"), Ok(false));
}

#[test]
fn unreadable_versions() {
    assert!(is_newer("latest", "2026.12.5").is_err());
    assert_eq!(is_newer("v2026.12.5", "dev-build"), Ok(true));
    assert_eq!(version_parts(" V1.2.3-rc1+x "), Some((vec![1, 2, 3], true)));
    assert_eq!(version_parts("1.x"), None);
}

#[test]
fn only_the_forks_release_pages_open() {
    assert!(is_release_page("https://github.com/Cengokill/opencode-rune/releases/tag/v2026.12.5"));
    for url in [
        "https://github.com/Cengokill/opencode-rune/releases/tag/",
        "https://github.com/Cengokill/opencode-rune/releases/tag/../../evil",
        "https://github.com/Cengokill/opencode-rune/releases/tag/v1?x=1",
        "https://github.com/Cengokill/opencode-rune/releases/tag/.hidden",
        "https://github.com/anomalyco/opencode/releases/tag/v1",
        "http://github.com/Cengokill/opencode-rune/releases/tag/v1",
    ] {
        assert!(!is_release_page(url), "{url} must be refused");
    }
}

#[test]
fn the_release_answer_is_read() {
    let ok = r#"{"tag_name":" v2026.12.6 ","html_url":"https://github.com/Cengokill/opencode-rune/releases/tag/v2026.12.6"}"#;
    assert_eq!(parse(ok).unwrap(), ("v2026.12.6".to_owned(), "https://github.com/Cengokill/opencode-rune/releases/tag/v2026.12.6".to_owned()));
    assert!(parse(r#"{"tag_name":"v1","html_url":"https://example.com/v1"}"#).is_err());
    assert!(parse(r#"{"html_url":"https://github.com/Cengokill/opencode-rune/releases/tag/v1"}"#).is_err());
    assert!(parse("not json").is_err());
}
