//! The level a press of the button asks for, saved across launches.

use opencode_platform::storage::{self, DocLookup};

use crate::prompt::Level;

const DOCUMENT: &str = "rune.prompt-rewrite.level";

/// The chosen level: still to be read from storage, being read, or known.
#[derive(Clone, Copy, Debug, Default)]
pub enum Choice {
    #[default]
    Unread,
    Reading,
    Known(Level),
}

impl Choice {
    pub fn level(self) -> Level {
        match self {
            Choice::Known(level) => level,
            Choice::Unread | Choice::Reading => Level::default(),
        }
    }

    /// Whether a frame should ask storage again.
    pub fn unread(self) -> bool {
        !matches!(self, Choice::Known(_))
    }

    pub fn hydrate(&mut self, persists: bool) {
        if !persists {
            *self = Choice::Known(self.level());
            return;
        }
        if matches!(self, Choice::Known(_)) || !storage::is_ready() {
            return;
        }
        match storage::doc(DOCUMENT) {
            DocLookup::Ready(text) => *self = Choice::Known(text.as_deref().and_then(Level::parse).unwrap_or_default()),
            DocLookup::Pending => {
                if matches!(self, Choice::Unread) {
                    *self = Choice::Reading;
                    storage::load_docs(&[DOCUMENT], Box::new(|| {}));
                }
            }
        }
    }

    pub fn set(&mut self, level: Level, persists: bool) {
        *self = Choice::Known(level);
        if persists {
            storage::set_doc(DOCUMENT, Some(level.name().to_owned()));
        }
    }
}
