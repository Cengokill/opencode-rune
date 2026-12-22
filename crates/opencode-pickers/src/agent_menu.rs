//! The agent menu of a host that also offers subagents and skills (Cengokill's fork, no
//! counterpart in the official app): Build, Plan, then the rest by how often each was used.

use std::cmp::Reverse;
use std::collections::HashMap;

use opencode_search::SearchFold;

use crate::Item;

/// Prefix of a subagent's key; a primary agent's key is its bare name.
pub const SUBAGENT: &str = "agent:";
/// Prefix of a skill's key.
pub const SKILL: &str = "skill:";
/// The usage log keeps this many entries, the latest ones.
pub const LOG_CAP: usize = 5_000;

/// A row that is mentioned in the message, not switched to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extra {
    /// [`SUBAGENT`] or [`SKILL`] then its id.
    pub key: String,
    pub label: String,
    /// What it is, said faint after the label.
    pub note: String,
}

/// What a host adds to the agent menu.
pub struct AgentMenu {
    pub extras: Vec<Extra>,
    /// Uses by row key.
    pub used: HashMap<String, u32>,
}

/// The menu's rows for `query`, case and accents aside.
pub fn items(primaries: impl IntoIterator<Item = (String, String)>, menu: AgentMenu, query: &str) -> Vec<Item> {
    let fold = SearchFold::default();
    let query = fold.fold(query.trim());
    let mut rows: Vec<Item> = primaries.into_iter().map(|(key, label)| Item::new(key, label)).collect();
    rows.extend(menu.extras.into_iter().map(|e| {
        let mut item = Item::new(e.key, e.label);
        item.note = e.note;
        item
    }));
    rows.retain(|i| query.is_empty() || fold.fold(&i.label).contains(&query));
    rows.sort_by_cached_key(|i| {
        let pinned = match i.key.as_str() {
            "build" => 0,
            "plan" => 1,
            _ => 2,
        };
        (pinned, Reverse(menu.used.get(&i.key).copied().unwrap_or(0)), fold.fold(&i.label), i.key.clone())
    });
    rows
}

/// The log with `keys` added, the oldest entries beyond [`LOG_CAP`] dropped.
pub fn log_add(mut log: Vec<String>, keys: impl IntoIterator<Item = String>) -> Vec<String> {
    log.extend(keys);
    let over = log.len().saturating_sub(LOG_CAP);
    log.drain(..over);
    log
}

/// How often each key is in the log.
pub fn counts(log: &[String]) -> HashMap<String, u32> {
    let mut out = HashMap::new();
    for key in log {
        *out.entry(key.clone()).or_insert(0) += 1;
    }
    out
}

#[cfg(test)]
#[path = "agent_menu_tests.rs"]
mod tests;
