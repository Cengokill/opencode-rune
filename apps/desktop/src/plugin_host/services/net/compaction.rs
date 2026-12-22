//! `Server.SetCompactionAsync`: the auto-compaction settings of the global OpenCode config.
//!
//! The server's `PATCH /api/experimental/config` takes only `shell`, `agents` and `experimental`
//! (`packages/core/src/config.ts` `applyPatch`) and drops the rest without an error, so the app
//! edits the file that route would edit. The server watches it and reloads on its own. Once the
//! route takes `compaction`, this goes through it instead.

use std::sync::{Arc, Mutex};

use opencode_plugin_runtime::bindings::TypedCompleter;
use opencode_plugin_spec as spec;
use serde_json::Value;

use super::super::JsResult;
use super::{dispatch_server, server_opts_from_spec};
use crate::App;
use crate::plugin_host::cx;

/// `"20%"`, from 1 to 99.
fn valid_buffer(buffer: &str) -> bool {
    buffer
        .strip_suffix('%')
        .filter(|n| n.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|n| n.parse::<u8>().ok())
        .is_some_and(|n| (1..100).contains(&n))
}

pub(in super::super) fn set_compaction_spec(
    origin_server: Option<&str>,
    change: spec::CompactionChange,
    options: Option<spec::ServerRequestOptions>,
    done: TypedCompleter<spec::WriteFileResult>,
    app_half: bool,
) -> JsResult<()> {
    let outcome = |res: Result<(), String>| spec::WriteFileResult { ok: res.is_ok(), error: res.err() };
    if !cx::with_app(App::can_write).unwrap_or(false) {
        done.resolve(outcome(Err("This window doesn't change the server".into())));
        return Ok(());
    }
    if change.buffer.as_deref().is_some_and(|b| !b.is_empty() && !valid_buffer(b)) {
        done.resolve(outcome(Err("buffer must be a percentage from \"1%\" to \"99%\"".into())));
        return Ok(());
    }
    let (explicit_server, params) = server_opts_from_spec(options);
    let done = Arc::new(Mutex::new(Some(done)));
    let refused = done.clone();
    let settle = move |done: &Mutex<Option<TypedCompleter<spec::WriteFileResult>>>, res| {
        let taken = done.lock().ok().and_then(|mut g| g.take());
        if let Some(d) = taken {
            d.resolve(outcome(res));
        }
    };
    dispatch_server(
        app_half,
        origin_server,
        explicit_server,
        "/api/config".to_owned(),
        move |srv, path| Box::pin(async move {
            let res = if srv.is_local() {
                srv.plugin_request("GET", &path, None, params.directory.as_deref(), &params.headers, params.timeout)
                    .await
                    .and_then(|(status, json, _)| match json {
                        Some(json) if (200..300).contains(&status) => Ok(json),
                        _ => Err(format!("HTTP {status}")),
                    })
                    .and_then(|json| write(&json, &change))
            } else {
                Err("The server runs on another machine".to_owned())
            };
            settle(&done, res);
        }),
        move |error| settle(&refused, Err(error)),
    )
}

/// The global config folder: the first folder the server lists. A project's is `.opencode`, which
/// comes first only for a server started without global config.
#[cfg(not(target_arch = "wasm32"))]
fn global_dir(config: &Value) -> Option<&std::path::Path> {
    let entries = config.as_array().or_else(|| config["data"].as_array())?;
    let dir = entries.iter().find(|e| e["type"] == "directory")?["path"].as_str()?;
    let dir = std::path::Path::new(dir);
    (dir.is_absolute() && dir.file_name().is_some_and(|n| n != ".opencode")).then_some(dir)
}

#[cfg(not(target_arch = "wasm32"))]
fn write(config: &Value, change: &spec::CompactionChange) -> Result<(), String> {
    use std::io::ErrorKind;

    // Two windows may change it at once.
    static EDIT: Mutex<()> = Mutex::new(());

    let dir = global_dir(config).ok_or("The server has no global config folder")?;
    let _edit = EDIT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // `ConfigDiscovery.names`: the last one there is, else `opencode.jsonc`.
    let file = ["opencode.jsonc", "opencode.json"]
        .iter()
        .map(|name| dir.join(name))
        .find(|f| f.is_file())
        .unwrap_or_else(|| dir.join("opencode.jsonc"));
    // A link (dotfiles) stays one: its target is what changes.
    let file = std::fs::canonicalize(&file).unwrap_or(file);
    let fail = |e: std::io::Error| format!("{}: {e}", file.display());
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(fail(e)),
    };
    let mut next = text.clone();
    if let Some(auto) = change.auto {
        next = opencode_kit::jsonc::set(&next, "compaction", "auto", Some(&Value::Bool(auto)))?;
    }
    if let Some(buffer) = &change.buffer {
        let value = (!buffer.is_empty()).then(|| Value::String(buffer.clone()));
        next = opencode_kit::jsonc::set(&next, "compaction", "buffer", value.as_ref())?;
    }
    if next == text {
        return Ok(());
    }
    std::fs::create_dir_all(dir).map_err(fail)?;
    // Beside the file and renamed over it, so a crash never leaves half a config.
    let tmp = file.with_extension(format!("opencode-tmp-{}", std::process::id()));
    let written = (|| {
        std::fs::write(&tmp, next)?;
        if let Ok(meta) = std::fs::metadata(&file) {
            std::fs::set_permissions(&tmp, meta.permissions())?;
        }
        super::super::workspace::rename_with_retry(&tmp, &file)
    })();
    if written.is_err() {
        std::fs::remove_file(&tmp).ok();
    }
    written.map_err(fail)
}

#[cfg(target_arch = "wasm32")]
fn write(_config: &Value, _change: &spec::CompactionChange) -> Result<(), String> {
    Err("The browser can't change files on this machine".to_owned())
}
