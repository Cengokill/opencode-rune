//! The fork's updates: the latest published release of `Cengokill/opencode-rune` on GitHub.
//!
//! A build made for a release (`OPENCODE_RUNE_BUILD_CHANNEL` set to anything but `local`)
//! reads `releases/latest` from GitHub's API. When its tag (`v2026.12.5`) names another version
//! than this build's (`OPENCODE_RUNE_VERSION`, with or without the `v`), it offers the release's
//! page as a download (`Target::External`, `download-required`). It never downloads or installs
//! anything itself: the fork's builds are not signed, so there is nothing to verify an update
//! against.
//!
//! Each request names the app and its version (`User-Agent`, which GitHub requires) and
//! revalidates the last answer with `If-None-Match`, so an unchanged release costs a `304`. A
//! check every ten minutes stays far below the 60 requests an hour GitHub allows without a token.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use super::machine::Target;
use super::platform::Platform;

/// The fork's latest published release (not a draft, not a pre-release).
const LATEST: &str = "https://api.github.com/repos/Cengokill/opencode-rune/releases/latest";
/// Every release page of the fork starts with this; anything else is refused.
const RELEASES: &str = "https://github.com/Cengokill/opencode-rune/releases/";
const TIMEOUT: Duration = Duration::from_secs(60);
/// A release's JSON with its notes and assets; far larger than any real one.
const MAX_BYTES: u64 = 1024 * 1024;

pub struct GitHub {
    version: String,
    /// The last answer and its `ETag`, sent back as `If-None-Match`.
    cache: Mutex<Option<(String, String)>>,
    /// Keep-alive agents trusting the system roots, then the compiled-in ones (as `Engine::call` does).
    agents: [OnceLock<ureq::Agent>; 2],
}

/// The updater of a build made for a release; `None` for a local build, which never checks.
pub fn platform(version: &str, build_channel: &str) -> Option<GitHub> {
    if build_channel == "local" {
        return None;
    }
    eprintln!("updater: following the latest GitHub release of Cengokill/opencode-rune");
    Some(GitHub { version: version.to_owned(), cache: Mutex::new(None), agents: [OnceLock::new(), OnceLock::new()] })
}

impl GitHub {
    fn agent(&self, builtin: bool) -> &ureq::Agent {
        self.agents[usize::from(builtin)].get_or_init(|| {
            let base = if builtin { net_trust::builtin_agent_config() } else { net_trust::agent_config() };
            let cfg = net_trust::with_external_buffers(base).http_status_as_error(false).https_only(true);
            #[cfg(not(target_arch = "wasm32"))]
            let cfg = cfg.max_idle_connections(1).max_idle_connections_per_host(1);
            net_trust::build_agent(cfg.build())
        })
    }

    /// `send` through the system's certificate check, once more with the compiled-in roots when it
    /// refuses GitHub: a check that can't verify its server could never find the build that fixes it.
    fn call<T>(&self, send: impl Fn(&ureq::Agent) -> Result<T, ureq::Error>) -> Result<T, ureq::Error> {
        match send(self.agent(false)) {
            Err(e) if net_trust::is_certificate_refusal(&e) => send(self.agent(true)),
            other => other,
        }
    }

    /// The release's JSON: fresh, or the cached one when GitHub answers `304`.
    fn fetch(&self) -> Result<String, String> {
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let agent = format!("opencode-rune/{}", self.version);
        let mut resp = self.call(|agent_| {
            let mut request = agent_
                .get(LATEST)
                .header("User-Agent", &agent)
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28");
            if let Some((etag, _)) = cache.as_ref() {
                request = request.header("If-None-Match", etag);
            }
            request.config().timeout_global(Some(TIMEOUT)).build().call()
        })
        .map_err(|e| e.to_string())?;
        match resp.status().as_u16() {
            304 => cache.as_ref().map(|(_, body)| body.clone()).ok_or_else(|| "HTTP 304 for a release never received".to_owned()),
            200..300 => {
                let etag = resp.headers().get("etag").and_then(|v| v.to_str().ok()).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty() && !v.chars().any(char::is_control));
                let text = resp.body_mut().with_config().limit(MAX_BYTES).read_to_string().map_err(|e| format!("could not read the release: {e}"))?;
                *cache = etag.map(|etag| (etag, text.clone()));
                Ok(text)
            }
            404 => Err("no published release yet (HTTP 404)".to_owned()),
            status => Err(format!("HTTP {status}")),
        }
    }
}

/// The release's tag and page, refusing a page outside the fork's releases.
fn parse(text: &str) -> Result<(String, String), String> {
    let json: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("malformed release: {e}"))?;
    let tag = json.get("tag_name").and_then(|v| v.as_str()).map(str::trim).filter(|t| !t.is_empty()).ok_or("release without a tag")?;
    let url = json.get("html_url").and_then(|v| v.as_str()).map(str::trim).ok_or("release without a page")?;
    if !url.starts_with(RELEASES) || !browser_policy::is_safe_os_external_url(url) {
        return Err(format!("refusing release page {url}"));
    }
    Ok((tag.to_owned(), url.to_owned()))
}

/// `v2026.12.5` and `2026.12.5` name the same version.
fn same_version(a: &str, b: &str) -> bool {
    let bare = |v: &str| v.trim().trim_start_matches(['v', 'V']).to_owned();
    bare(a) == bare(b)
}

impl Platform for GitHub {
    fn version(&self) -> &str {
        &self.version
    }

    fn check(&self) -> Result<Option<Target>, String> {
        let fail = |why: &str| -> String {
            eprintln!("updater: check failed ({LATEST}): {why}");
            opencode_i18n::t!("rune.updater.checkFailed").into()
        };
        let (tag, url) = self.fetch().and_then(|text| parse(&text)).map_err(|e| fail(&e))?;
        if same_version(&tag, &self.version) {
            return Ok(None);
        }
        Ok(Some(Target::External { version: tag, url }))
    }

    fn stage(&self, _progress: &dyn Fn(u64, u64)) -> Result<(), String> {
        Err("This build updates from its GitHub release page".into())
    }

    fn install(&self) -> Result<(), String> {
        Err("This build updates from its GitHub release page".into())
    }

    fn external(&self) -> bool {
        true
    }

    fn external_install(&self, url: &str) -> Result<(), String> {
        let url = url.trim();
        if !url.starts_with(RELEASES) || !browser_policy::is_safe_os_external_url(url) {
            return Err("Refusing unsafe update URL".into());
        }
        if harness_log::record("openExternal", &[("url", url)]) {
            return Ok(());
        }
        let status = opener(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        match status {
            Ok(s) if s.success() => Ok(()),
            Ok(s) => Err(format!("Could not open the release page ({s})")),
            Err(e) => Err(format!("Could not open the release page: {e}")),
        }
    }
}

/// The system's own way to open a web page, with `url` as a single argument (no shell).
fn opener(url: &str) -> Command {
    let mut command = if cfg!(windows) {
        let mut c = Command::new("rundll32.exe");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else if cfg!(target_os = "macos") {
        Command::new("/usr/bin/open")
    } else {
        Command::new(["/usr/bin/xdg-open", "/bin/xdg-open"].into_iter().find(|p| Path::new(p).is_file()).unwrap_or("xdg-open"))
    };
    command.arg(url);
    command
}
