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

/// Compares every file's session with the server's.
pub(super) fn classify(server: &Server, docs: Vec<Doc>) -> Result<Vec<Item>, String> {
    let mut items = Vec::with_capacity(docs.len());
    for doc in docs {
        let theirs = server.session_transfer(&doc.id).map_err(|e| e.to_string())?;
        let ids: HashSet<&str> = theirs.as_ref().and_then(|t| t["messages"].as_array()).into_iter().flatten().filter_map(|m| m["id"].as_str()).collect();
        let on_server = ids.len();
        let kind = match &theirs {
            None => Kind::New,
            Some(_) if doc.messages.iter().all(|m| ids.contains(m.as_str())) => Kind::Same,
            Some(_) => Kind::Continued,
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
    Ok(items)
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
        return server.import_session(&item.body).map_err(|e| e.to_string());
    }
    // Replacing: the server refuses an id it holds, so its copy goes first, and comes back if the
    // file's cannot be imported.
    server.delete_session(&item.id).map_err(|e| e.to_string())?;
    match server.import_session(&item.body) {
        Ok(()) => Ok(()),
        Err(e) => {
            if let Some(old) = &item.backup {
                let _ = server.import_session(old);
            }
            Err(e.to_string())
        }
    }
}
