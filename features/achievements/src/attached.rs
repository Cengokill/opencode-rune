//! What a prompt brings along: its attachments and its `@` mentions.

use opencode_kit::prompt::{FileInput, Prompt};

/// What a prompt brings along, for the achievements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attached {
    pub images: usize,
    pub files: usize,
    /// Files and sessions named with `@`, attachments aside.
    pub mentions: usize,
}

/// Counts each attachment once, mentioned in the text or not: a pasted image is mentioned as
/// soon as it lands, and one mentioned twice goes out as two entries of the same file.
pub fn attached(prompt: &Prompt) -> Attached {
    // By bytes or by a `media:` / `data:` ref; an `@file` mention names a `file://` path instead.
    let is_attachment = |f: &FileInput| f.inline.is_some() || f.uri.starts_with("media:") || f.uri.starts_with("data:");
    let mut seen: Vec<&FileInput> = Vec::new();
    let mut out = Attached::default();
    for file in &prompt.files {
        if is_attachment(file) {
            if seen.iter().any(|s| s.uri == file.uri && s.name == file.name && s.inline == file.inline) {
                continue;
            }
            seen.push(file);
            let mime = file.inline.as_ref().map(|i| i.mime.as_str()).or(file.mime.as_deref()).unwrap_or("");
            out.count(mime);
        } else if file.mention.is_some() {
            out.mentions += 1;
        }
    }
    for path in &prompt.attachments {
        out.count(&path.mime);
    }
    // A session mention has no file of its own: it goes out inside the text.
    if prompt.display_text.is_some() && prompt.text.contains("@session:ses_") {
        out.mentions += 1;
    }
    out
}

impl Attached {
    fn count(&mut self, mime: &str) {
        if mime.starts_with("image/") {
            self.images += 1;
        } else {
            self.files += 1;
        }
    }
}

#[cfg(test)]
#[path = "attached_tests.rs"]
mod tests;
