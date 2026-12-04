//! The files an import reads and the folder an export writes: one `{ info, messages }` JSON
//! file per session, the shape Desktop's Export saves.

use std::path::{Path, PathBuf};

use serde_json::Value;

/// One session read from a file.
pub(super) struct Doc {
    pub id: String,
    pub title: String,
    pub parent: Option<String>,
    /// `{ info, messages }`, as the import route takes it.
    pub body: Value,
    pub messages: Vec<String>,
}

/// The user's Downloads folder, or the home folder where there is none.
pub(super) fn downloads() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default();
    let downloads = home.join("Downloads");
    if downloads.is_dir() { downloads } else { home }
}

/// The `.json` files a choice stands for: a file as it is, a folder as the files directly in it.
pub(super) fn expand(choice: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for path in choice {
        if path.is_dir() {
            let Ok(rows) = std::fs::read_dir(path) else { continue };
            let mut files: Vec<PathBuf> = rows.filter_map(Result::ok).map(|e| e.path()).filter(|p| is_json(p)).collect();
            files.sort();
            out.extend(files);
        } else {
            out.push(path.clone());
        }
    }
    out
}

fn is_json(path: &Path) -> bool {
    path.is_file() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"))
}

/// Reads a session file; `Err` names the file and why it is not one.
pub(super) fn read(path: &Path) -> Result<Doc, String> {
    let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let text = std::fs::read_to_string(path).map_err(|e| format!("{name}: {e}"))?;
    let json: Value = serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))?;
    // The server wraps an export in `data`; Desktop's Export saves it bare.
    let body = json.get("data").filter(|d| d.get("info").is_some()).unwrap_or(&json);
    let (Some(info), Some(messages)) = (body.get("info"), body.get("messages").and_then(Value::as_array)) else {
        return Err(format!("{name}: not a conversation file"));
    };
    let Some(id) = info["id"].as_str().filter(|i| !i.is_empty()) else {
        return Err(format!("{name}: no session id"));
    };
    Ok(Doc {
        id: id.to_owned(),
        title: info["title"].as_str().unwrap_or(id).to_owned(),
        parent: info["parentID"].as_str().map(str::to_owned),
        messages: messages.iter().filter_map(|m| m["id"].as_str().map(str::to_owned)).collect(),
        body: serde_json::json!({ "info": info, "messages": messages }),
    })
}

/// `OpenCode-conversations-YYYY-MM-DD` in Downloads.
pub(super) fn export_dir() -> PathBuf {
    let t = rune::LocalTime::at(now_ms());
    downloads().join(format!("OpenCode-conversations-{}-{:02}-{:02}", t.year, t.month, t.day))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}
