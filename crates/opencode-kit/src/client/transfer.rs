//! Moving whole sessions between servers: the ids a server lists, its copy of one as the
//! `{ info, messages }` an export writes, and an import of such a file.

use std::time::Duration;

use serde_json::Value;

use super::{Server, encode_component};
use crate::wire_error::WireError;

const PAGE: usize = 200;

impl Server {
    /// Every session id the server lists, page after page.
    pub async fn session_ids(&self) -> Result<Vec<String>, WireError> {
        let mut ids = Vec::new();
        let mut path = format!("/api/session?limit={PAGE}");
        loop {
            let (page, _) = self.get_json(&path, None, Duration::from_secs(60)).await?;
            let rows = page["data"].as_array().map_or(&[][..], Vec::as_slice);
            ids.extend(rows.iter().filter_map(|s| s["id"].as_str().map(str::to_owned)));
            match page["cursor"]["next"].as_str() {
                Some(next) if rows.len() >= PAGE => path = format!("/api/session?cursor={}&limit={PAGE}", encode_component(next)),
                _ => return Ok(ids),
            }
        }
    }

    /// The server's copy of a session as `{ info, messages }`; `None` when it has no such session.
    pub async fn session_transfer(&self, id: &str) -> Result<Option<Value>, WireError> {
        match self.export_session(id).await {
            Ok((_, json)) => Ok(serde_json::from_str(&json).ok()),
            Err(e) if e.status() == Some(404) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Imports `{ info, messages }`. A session that already exists is refused (409).
    pub async fn import_session(&self, doc: &Value) -> Result<(), WireError> {
        self.write_within("POST", "/api/experimental/session/import", Some(doc.clone()), Duration::from_secs(120)).await.map(|_| ())
    }
}
