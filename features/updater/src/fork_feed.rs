//! The fork's updates: the latest published release of `Cengokill/opencode-rune` on GitHub.
//!
//! A build made for a release (`OPENCODE_RUNE_BUILD_CHANNEL` set to anything but `local`) reads
//! `releases/latest` from GitHub's API (`rune_update`'s `GitHubReleasesFeed`, which revalidates
//! with `If-None-Match`, so an unchanged release costs a `304`). When its tag names a newer
//! version than this build's, it offers the release's page as a download (`Target::External`).
//! It never downloads or installs anything itself: the fork's builds are not signed, so there is
//! nothing to verify an update against. Official's feed (`opencode.ai/update`) is never read: it
//! publishes official's builds, not the fork's.

use std::sync::{Arc, Mutex};

use rune_update::feed::{CheckCtx, Feed, FeedOutcome, GitHubReleasesFeed};
use rune_update::machine::Target;
use rune_update::model::{DeliveryMode, UpdateError};

const OWNER: &str = "Cengokill";
const REPO: &str = "opencode-rune";
/// A release page of the fork is this followed by its tag; anything else is refused.
pub(crate) const RELEASE_PAGE: &str = "https://github.com/Cengokill/opencode-rune/releases/tag/";

/// The fork's feed, remembering the page of the last release it offered.
pub(crate) struct ForkFeed {
    inner: GitHubReleasesFeed,
    page: Mutex<Option<String>>,
}

impl ForkFeed {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self { inner: GitHubReleasesFeed::rest_api(OWNER, REPO), page: Mutex::new(None) })
    }

    /// The page of the last release offered, if any.
    pub(crate) fn page(&self) -> Option<String> {
        let page = self.page.lock().ok()?;
        page.clone()
    }

    fn remember(&self, page: &str) {
        let slot = self.page.lock();
        if let Ok(mut slot) = slot {
            *slot = Some(page.to_owned());
        }
    }
}

/// Whether `url` is a release page of the fork (`…/releases/tag/<tag>`, nothing after the tag).
pub(crate) fn is_release_page(url: &str) -> bool {
    url.strip_prefix(RELEASE_PAGE)
        .is_some_and(|tag| !tag.is_empty() && !tag.contains(['/', '?', '#', '\\']) && !tag.contains(char::is_whitespace))
}

/// The page to offer for `version` when the release didn't give one (a release that attaches a
/// `latest.json` offers its payload instead, which the fork never installs).
fn page_for(version: &str) -> String {
    let tag = if version.starts_with('v') { version.to_owned() } else { format!("v{version}") };
    format!("{RELEASE_PAGE}{tag}")
}

impl Feed for ForkFeed {
    fn id(&self) -> &str {
        "cengokill-github-releases"
    }

    fn check(&self, ctx: &CheckCtx<'_>) -> Result<FeedOutcome, UpdateError> {
        let outcome = self.inner.check(ctx)?;
        let FeedOutcome::Available(mut cand) = outcome else {
            return Ok(outcome);
        };
        let page = match &cand.offer.delivery {
            DeliveryMode::ExternalDownload { url } => url.clone(),
            DeliveryMode::InAppRestart | DeliveryMode::AlreadyInstalled => page_for(&cand.offer.version),
        };
        if !is_release_page(&page) {
            return Err(UpdateError::verification(format!("refusing a release page outside the fork: {page}")));
        }
        self.remember(&page);
        cand.offer.delivery = DeliveryMode::ExternalDownload { url: page };
        cand.offer.payload = None;
        cand.fallback = None;
        Ok(FeedOutcome::Available(cand))
    }

    fn external_artifact_url(&self, _ctx: &CheckCtx<'_>, _target_slug: &str) -> Option<String> {
        self.page()
    }
}

/// What a check found, as the fork offers it: a release to install in place becomes its page to
/// download, since the fork never installs an update itself. `page` is the fork feed's last page.
pub(crate) fn as_release_page(found: Option<Target>, page: Option<String>) -> Option<Target> {
    match found {
        Some(Target::Restart(version)) => page.map(|url| Target::External { version, url }),
        Some(Target::External { version, url }) if url.is_empty() => page.map(|url| Target::External { version, url }),
        other => other,
    }
}

#[cfg(test)]
#[path = "fork_feed_tests.rs"]
mod tests;
