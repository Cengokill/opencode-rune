//! Cengokill's fork: the Compositor theme, which themes the app itself brings, and redrawing
//! palette-keyed memos when the seasonal look changes.

use std::sync::atomic::Ordering;

use super::{GENERATION, Info, ThemeSource};

/// The Compositor theme's id (CompositorWindows' look: graphite surfaces, capsule controls).
pub const COMPOSITOR: &str = "compositor";

impl Info {
    /// Whether the app itself brings this theme (not a plugin's or one the user added).
    pub fn provided(&self) -> bool { matches!(self.source, ThemeSource::Bundled | ThemeSource::Host) }
}

/// Moves [`generation`] with the themes unchanged: something else that palette-keyed memos
/// draw changed (today, the [`crate::seasonal`] look).
pub(crate) fn invalidate() {
    GENERATION.fetch_add(1, Ordering::Release);
    crate::palette::prune_stale();
}
