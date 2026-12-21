#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The fork's updates come from its own GitHub releases, are offered as their page, and never
//! point anywhere else.

use std::io::Cursor;

use rune_update::feed::{CheckCtx, Feed, FeedOutcome, ManifestCache};
use rune_update::machine::Target;
use rune_update::model::{BuildChannel, DeliveryMode, InstallKind, TargetArch, TargetOs, TargetPlatform};
use rune_update::transport::{HttpRequest, HttpResponse, Transport, TransportError};

use super::*;

/// Answers every request with `body`, and remembers the last URL asked for.
struct Answer {
    body: String,
    asked: Mutex<Option<String>>,
}

impl Transport for Answer {
    fn get(&self, req: &HttpRequest) -> Result<HttpResponse, TransportError> {
        *self.asked.lock().unwrap() = Some(req.url.clone());
        Ok(HttpResponse { status: 200, headers: Vec::new(), body: Box::new(Cursor::new(self.body.clone().into_bytes())) })
    }
}

fn release(tag: &str, page: &str) -> Answer {
    let body = format!(r#"{{"tag_name":"{tag}","html_url":"{page}","body":"notes","assets":[]}}"#);
    Answer { body, asked: Mutex::new(None) }
}

fn check(feed: &ForkFeed, transport: &Answer, current: &str) -> Result<FeedOutcome, UpdateError> {
    let cache = ManifestCache::new();
    let ctx = CheckCtx {
        transport,
        platform: TargetPlatform { os: TargetOs::Windows, arch: TargetArch::X86_64, install: InstallKind::WindowsThinBundle },
        current_version: current,
        installed_sha256: None,
        build_channel: BuildChannel::Dev,
        feed_channel: "dev",
        rollout_bucket: 0,
        preferred_targets: &[],
        cache: Some(&cache),
    };
    feed.check(&ctx)
}

const PAGE: &str = "https://github.com/Cengokill/opencode-rune/releases/tag/v2026.12.20";

#[test]
fn it_reads_the_forks_latest_release() {
    let transport = release("v2026.12.20", PAGE);
    check(&ForkFeed::new(), &transport, "2026.12.5").unwrap();
    let asked = transport.asked.lock().unwrap().clone().unwrap();
    assert_eq!(asked, "https://api.github.com/repos/Cengokill/opencode-rune/releases/latest");
}

#[test]
fn a_newer_release_is_offered_as_its_page() {
    let feed = ForkFeed::new();
    let FeedOutcome::Available(cand) = check(&feed, &release("v2026.12.20", PAGE), "2026.12.5").unwrap() else {
        panic!("a newer release should be offered");
    };
    assert_eq!(cand.offer.version, "2026.12.20");
    assert_eq!(cand.offer.delivery, DeliveryMode::ExternalDownload { url: PAGE.to_owned() });
    assert_eq!(feed.page().as_deref(), Some(PAGE));
}

#[test]
fn the_same_or_an_older_release_is_not_offered() {
    for current in ["2026.12.20", "v2026.12.20", "2027.1.1"] {
        let outcome = check(&ForkFeed::new(), &release("v2026.12.20", PAGE), current).unwrap();
        assert!(matches!(outcome, FeedOutcome::UpToDate), "{current}: {outcome:?}");
    }
}

#[test]
fn a_page_outside_the_fork_is_refused() {
    let feed = ForkFeed::new();
    let elsewhere = "https://github.com/anomalyco/opencode/releases/tag/v2026.12.20";
    assert!(check(&feed, &release("v2026.12.20", elsewhere), "2026.12.5").is_err());
    assert_eq!(feed.page(), None);
}

#[test]
fn release_pages_are_only_the_forks_tags() {
    assert!(is_release_page(PAGE));
    for url in [
        "https://github.com/Cengokill/opencode-rune/releases/tag/",
        "https://github.com/Cengokill/opencode-rune/releases/tag/v1/../../x",
        "https://github.com/Cengokill/opencode-rune/releases/tag/v1?x=1",
        "https://github.com/Cengokill/opencode-rune/releases/tag/v1 2",
        "http://github.com/Cengokill/opencode-rune/releases/tag/v1",
        "https://opencode.ai/update",
    ] {
        assert!(!is_release_page(url), "{url}");
    }
}

#[test]
fn a_release_without_a_page_gets_its_tags() {
    assert_eq!(page_for("2026.12.20"), PAGE);
    assert_eq!(page_for("v2026.12.20"), PAGE);
}

#[test]
fn an_in_place_update_becomes_its_page() {
    let page = Some(PAGE.to_owned());
    assert_eq!(
        as_release_page(Some(Target::Restart("2026.12.20".into())), page.clone()),
        Some(Target::External { version: "2026.12.20".into(), url: PAGE.into() })
    );
    assert_eq!(
        as_release_page(Some(Target::External { version: "2026.12.20".into(), url: String::new() }), page.clone()),
        Some(Target::External { version: "2026.12.20".into(), url: PAGE.into() })
    );
    assert_eq!(as_release_page(None, page.clone()), None);
    assert_eq!(as_release_page(Some(Target::Installed("1".into())), page), Some(Target::Installed("1".into())));
    assert_eq!(as_release_page(Some(Target::Restart("1".into())), None), None);
}
