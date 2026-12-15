//! Cengokill's fork (issue #11): the optional status bar under the composer, switched on and off
//! from the command palette, from its own right-click menu, or in Settings > Timeline. The bar is
//! drawn by `shell/view/composer/status_bar.rs`.

use opencode_kernel::{CommandEntry, CommandTitle, Feature, KernelBuilder};

use crate::App;

pub struct StatusBarFeature;

impl Feature<App> for StatusBarFeature {
    fn id(&self) -> &'static str {
        "feature.status_bar"
    }

    fn register(&self, builder: &mut KernelBuilder<App>) {
        builder.add_command(
            CommandEntry::<App>::from_key(
                "status-bar",
                opencode_i18n::key!("rune.statusBar.show"),
                crate::commands::order::STATUS_BAR,
                |s, _| set(s, !enabled(s)),
            )
            .titled(|s| {
                CommandTitle::Key(if enabled(s) { opencode_i18n::key!("rune.statusBar.hide") } else { opencode_i18n::key!("rune.statusBar.show") })
            }),
        );
    }
}

/// Whether the status bar shows (saved with the other settings).
pub fn enabled(s: &App) -> bool {
    s.settings.width_extra.status_bar
}

/// Shows or hides the status bar and keeps the choice.
pub fn set(s: &mut App, on: bool) {
    s.change_settings(|x| x.width_extra.status_bar = on);
}
