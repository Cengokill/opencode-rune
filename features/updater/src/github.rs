//! The fork's updates: the latest published release of `Cengokill/opencode-rune` on GitHub.
//!
//! A build made for a release (`OPENCODE_RUNE_BUILD_CHANNEL` set to anything but `local`)
//! reads `releases/latest` from GitHub's API. When its tag (`v2026.12.5`) names a newer version
//! than this build's (`OPENCODE_RUNE_VERSION`, with or without the `v`), it offers the release's
//! page as a download (`Target::External`, `download-required`). It never downloads or installs
//! anything itself: the fork's builds are not signed, so there is nothing to verify an update
//! against.
//!
//! Each request names the app and its version (`User-Agent`, which GitHub requires) and
//! revalidates the last answer with `If-None-Match`, so an unchanged release costs a `304`. A
//! check every ten minutes stays far below the 60 requests an hour GitHub allows without a token.

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use super::machine::Target;
use super::platform::Platform;

/// The fork's latest published release (not a draft, not a pre-release).
const LATEST: &str = "https://api.github.com/repos/Cengokill/opencode-rune/releases/latest";
/// A release page of the fork is this followed by its tag; anything else is refused.
const RELEASE_PAGE: &str = "https://github.com/Cengokill/opencode-rune/releases/tag/";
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
    if !is_release_page(url) {
        return Err(format!("refusing release page {url}"));
    }
    Ok((tag.to_owned(), url.to_owned()))
}

/// `https://github.com/Cengokill/opencode-rune/releases/tag/<tag>`, the tag one plain path
/// segment (letters, digits, `.`, `-`, `_`, not starting with `.`), so no `..`, query or
/// fragment can lead the browser elsewhere.
fn is_release_page(url: &str) -> bool {
    url.strip_prefix(RELEASE_PAGE).is_some_and(|tag| !tag.is_empty() && !tag.starts_with('.') && tag.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
        && browser_policy::is_safe_os_external_url(url)
}

/// A version's numbers (`v2026.12.5` and `2026.12.5` alike, build metadata after `+` ignored)
/// and whether it is a pre-release (`0.0.0-test`); `None` when it isn't dotted numbers.
fn version_parts(v: &str) -> Option<(Vec<u64>, bool)> {
    let v = v.trim();
    let v = v.strip_prefix(['v', 'V']).unwrap_or(v);
    let v = v.split_once('+').map_or(v, |(v, _)| v);
    let (core, pre) = v.split_once('-').map_or((v, false), |(core, _)| (core, true));
    let numbers = core.split('.').map(|n| n.parse::<u64>().ok()).collect::<Option<Vec<_>>>()?;
    Some((numbers, pre))
}

/// Whether the release `tag` is newer than the running `current` version: a higher number, or
/// the same numbers released where the running build is a pre-release of them. A running
/// version that isn't dotted numbers takes any other tag as newer.
fn is_newer(tag: &str, current: &str) -> Result<bool, String> {
    let (tag_numbers, tag_pre) = version_parts(tag).ok_or_else(|| format!("unreadable release tag {tag}"))?;
    let Some((current_numbers, current_pre)) = version_parts(current) else {
        return Ok(tag.trim().trim_start_matches(['v', 'V']) != current.trim().trim_start_matches(['v', 'V']));
    };
    let width = tag_numbers.len().max(current_numbers.len());
    let padded = |n: &[u64]| n.iter().copied().chain(std::iter::repeat(0)).take(width).collect::<Vec<_>>();
    Ok(match padded(&tag_numbers).cmp(&padded(&current_numbers)) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => current_pre && !tag_pre,
    })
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
        if !is_newer(&tag, &self.version).map_err(|e| fail(&e))? {
            return Ok(None);
        }
        Ok(Some(Target::External { version: tag, url }))
    }

    fn stage(&self, _report: super::platform::Report<'_>) -> Result<(), String> {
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
        if !is_release_page(url) {
            return Err("Refusing unsafe update URL".into());
        }
        if harness_log::record("openExternal", &[("url", url)]) {
            return Ok(());
        }
        open(url)
    }
}

/// Opens `url` with the shell's handler for web pages, which reports whether one opened it
/// (`ShellExecuteExW`, as `open-in`'s `open_app_uri` does).
#[cfg(windows)]
#[allow(unsafe_code)]
fn open(url: &str) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let verb: Vec<u16> = OsStr::new("open").encode_wide().chain([0]).collect();
    let target: Vec<u16> = OsStr::new(url).encode_wide().chain([0]).collect();
    // SAFETY: zero-initialized `SHELLEXECUTEINFOW` with exact `cbSize`, valid NUL-terminated
    // UTF-16 `verb` and `target` buffers live across the synchronous `ShellExecuteExW` call.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_FLAG_NO_UI;
    info.lpVerb = verb.as_ptr();
    info.lpFile = target.as_ptr();
    info.nShow = SW_SHOWNORMAL;
    // SAFETY: `info` is fully initialised above and its pointers outlive this synchronous call.
    if unsafe { ShellExecuteExW(&mut info) } != 0 {
        Ok(())
    } else {
        Err(format!("Could not open the release page: {}", std::io::Error::last_os_error()))
    }
}

/// Opens `url` with the system's opener, given as a single argument (no shell), by its full path.
#[cfg(not(windows))]
fn open(url: &str) -> Result<(), String> {
    use std::path::Path;
    use std::process::{Command, Stdio};

    let opener = if cfg!(target_os = "macos") { "/usr/bin/open" } else { ["/usr/bin/xdg-open", "/bin/xdg-open"].into_iter().find(|p| Path::new(p).is_file()).unwrap_or("xdg-open") };
    match Command::new(opener).arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("Could not open the release page ({s})")),
        Err(e) => Err(format!("Could not open the release page: {e}")),
    }
}

#[cfg(test)]
#[path = "github_tests.rs"]
mod tests;
