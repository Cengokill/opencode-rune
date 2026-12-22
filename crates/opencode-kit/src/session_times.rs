//! When each turn of a session ran, read over its whole history, without keeping the messages.

use std::time::Duration;

use serde::Deserialize;

use crate::client::{MEDIA_CAPABILITY, Server, encode_component};
use crate::wire_error::{WireError, WireKind};

/// A prompt and the reply it got, in Unix ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnTime {
    pub sent: i64,
    /// `0` while no step of the reply has completed.
    pub done: i64,
}

/// A compaction that succeeded, manual or automatic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compacted {
    /// The message's id.
    pub id: String,
    pub at: i64,
}

/// What the whole history says, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    pub turns: Vec<TurnTime>,
    pub compactions: Vec<Compacted>,
}

#[derive(Default, Deserialize)]
struct Page {
    #[serde(default)]
    data: Vec<Row>,
    #[serde(default)]
    cursor: Cursor,
}

#[derive(Default, Deserialize)]
struct Cursor {
    next: Option<String>,
}

#[derive(Deserialize)]
struct Row {
    #[serde(default, rename = "type")]
    kind: String,
    #[serde(default)]
    id: String,
    /// A compaction's `running`, `completed` or `failed`.
    #[serde(default)]
    status: String,
    #[serde(default)]
    time: Time,
}

#[derive(Default, Deserialize)]
struct Time {
    created: Option<i64>,
    completed: Option<i64>,
}

/// Folds the history, oldest first.
#[derive(Default)]
struct Fold {
    out: History,
    /// The last prompt is still the turn a step belongs to.
    open: bool,
}

impl Fold {
    fn push(&mut self, row: &Row) {
        match row.kind.as_str() {
            "user" => {
                self.open = row.time.created.is_some();
                if let Some(sent) = row.time.created {
                    self.out.turns.push(TurnTime { sent, done: 0 });
                }
            }
            // A shell command (`!`) is a turn of its own with no reply to time.
            "shell" => self.open = false,
            "assistant" if self.open => {
                if let (Some(done), Some(turn)) = (row.time.completed, self.out.turns.last_mut()) {
                    turn.done = done;
                }
            }
            "compaction" if row.status == "completed" => {
                let at = row.time.created.unwrap_or_default();
                self.out.compactions.push(Compacted { id: row.id.clone(), at });
            }
            _ => {}
        }
    }
}

impl Server {
    /// Every turn and completed compaction of `session`, oldest first. Pages of 200, smaller when one is too large, as
    /// [`Server::export_session`] reads them; only the rows' kinds, ids, statuses and
    /// times are decoded.
    pub async fn history_times(&self, session: &str) -> Result<History, WireError> {
        let session = encode_component(session);
        let headers = [("X-OpenCode-Capabilities", MEDIA_CAPABILITY)];
        let mut fold = Fold::default();
        let mut cursor: Option<String> = None;
        loop {
            let mut limit: usize = 200;
            let page = loop {
                // A cursor carries its order; the server refuses both together.
                let path = match &cursor {
                    Some(c) => format!("/api/session/{session}/message?limit={limit}&cursor={}", encode_component(c)),
                    None => format!("/api/session/{session}/message?limit={limit}&order=asc"),
                };
                let read = self
                    .exchange_with_limit("GET", &path, None, Some(Duration::from_secs(60)), &headers, 32 << 20)
                    .await
                    .and_then(|answer| {
                        answer.decode_json_with("GET", &path, |bytes| serde_json::from_slice::<Page>(bytes).map_err(|e| e.to_string()))
                    });
                match read {
                    Ok((page, ..)) => break page,
                    Err(e) if matches!(e.kind, WireKind::TooLarge { .. } | WireKind::PartialOutput { .. }) && limit > 1 => {
                        limit = (limit / 4).max(1);
                    }
                    Err(e) => return Err(e),
                }
            };
            page.data.iter().for_each(|row| fold.push(row));
            match page.cursor.next {
                Some(next) if !page.data.is_empty() => cursor = Some(next),
                _ => return Ok(fold.out),
            }
        }
    }
}

#[cfg(test)]
#[path = "session_times_tests.rs"]
mod tests;
