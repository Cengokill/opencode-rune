//! What an import would do, found by comparing each file's session with the server's, and doing
//! it. Both run on a worker thread.

use std::collections::HashSet;

use opencode_kit::client::Server;
use serde_json::Value;

use super::source::Doc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// The server has no such session.
    New,
    /// The server has every message of the file.
    Same,
    /// The file has messages the server lacks: it replaces the server's copy.
    Continued,
}

pub(super) struct Item {
    pub id: String,
    pub title: String,
    pub parent: Option<String>,
    pub kind: Kind,
    pub in_file: usize,
    pub on_server: usize,
    pub checked: bool,
    pub body: Value,
    /// The server's copy a replacement removes, kept to put it back if the import fails.
    pub backup: Option<Value>,
}

/// Compares every file's session with the server's. A file the server cannot be asked about is
/// returned in the second list, with its reason, and the others carry on.
pub(super) fn classify(server: &Server, docs: Vec<Doc>) -> (Vec<Item>, Vec<String>) {
    let mut items = Vec::with_capacity(docs.len());
    let mut failed = Vec::new();
    for doc in docs {
        let theirs = match opencode_kit::async_task::block_on_fast(server.session_transfer(&doc.id)) {
            Ok(theirs) => theirs,
            Err(e) => {
                failed.push(format!("{}: {e}", doc.title));
                continue;
            }
        };
        let ids: HashSet<&str> = theirs.as_ref().and_then(|t| t["messages"].as_array()).into_iter().flatten().filter_map(|m| m["id"].as_str()).collect();
        let on_server = ids.len();
        let in_file: HashSet<&str> = doc.messages.iter().map(String::as_str).collect();
        // Replacing deletes the server's copy, so only a file that holds every message the server has
        // continues it. A copy with messages of its own on each side is left alone (listed as unchanged)
        // rather than losing the server's.
        let kind = match &theirs {
            None => Kind::New,
            Some(_) if in_file.iter().all(|m| ids.contains(m)) => Kind::Same,
            Some(_) if ids.iter().all(|m| in_file.contains(m)) => Kind::Continued,
            Some(_) => Kind::Same,
        };
        items.push(Item {
            checked: kind != Kind::Same,
            in_file: doc.messages.len(),
            on_server,
            kind,
            id: doc.id,
            title: doc.title,
            parent: doc.parent,
            body: doc.body,
            backup: theirs.filter(|_| kind == Kind::Continued),
        });
    }
    (items, failed)
}

/// Parents before their children, the order the server needs.
fn parents_first(items: Vec<&Item>) -> Vec<&Item> {
    let ids: HashSet<&str> = items.iter().map(|i| i.id.as_str()).collect();
    let mut done: HashSet<&str> = HashSet::new();
    let mut out = Vec::with_capacity(items.len());
    let mut rest = items;
    while !rest.is_empty() {
        let before = rest.len();
        let (ready, later): (Vec<&Item>, Vec<&Item>) =
            rest.into_iter().partition(|i| i.parent.as_deref().is_none_or(|p| done.contains(p) || !ids.contains(p)));
        done.extend(ready.iter().map(|i| i.id.as_str()));
        out.extend(ready);
        rest = later;
        if rest.len() == before {
            out.append(&mut rest);
        }
    }
    out
}

/// Imports the ticked sessions; `progress` hears `(done, total)` after each. Returns what was
/// imported and what failed, each failure with its reason.
pub(super) fn apply(server: &Server, items: &[Item], mut progress: impl FnMut(usize, usize)) -> (usize, Vec<String>) {
    let chosen = parents_first(items.iter().filter(|i| i.checked && i.kind != Kind::Same).collect());
    let total = chosen.len();
    let (mut imported, mut failed) = (0, Vec::new());
    for (n, item) in chosen.into_iter().enumerate() {
        match import_one(server, item) {
            Ok(()) => imported += 1,
            Err(why) => failed.push(format!("{}: {why}", item.title)),
        }
        progress(n + 1, total);
    }
    (imported, failed)
}

fn import_one(server: &Server, item: &Item) -> Result<(), String> {
    if item.kind == Kind::New {
        return opencode_kit::async_task::block_on_fast(server.import_session(&item.body)).map_err(|e| e.to_string());
    }
    // Replacing: the server refuses an id it holds, so its copy goes first, and comes back if the
    // file's cannot be imported.
    opencode_kit::async_task::block_on_fast(server.delete_session(&item.id)).map_err(|e| e.to_string())?;
    match opencode_kit::async_task::block_on_fast(server.import_session(&item.body)) {
        Ok(()) => Ok(()),
        Err(e) => match item.backup.as_ref().map(|old| opencode_kit::async_task::block_on_fast(server.import_session(old))) {
            Some(Err(lost)) => Err(format!("{e}; the server's copy could not be put back: {lost}")),
            _ => Err(e.to_string()),
        },
    }
}
