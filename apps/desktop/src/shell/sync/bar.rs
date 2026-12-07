//! The row of buttons above Home's list: export all, import files, import a folder.

use opencode_i18n::t;
use opencode_ui::palette::Pal;
use rune::{El, TextStyle, Tx, icon, row, text};
use rune_theme_opencode::icons as ic;

use crate::App;

use super::{Phase, SYNC};

const LABEL: TextStyle = TextStyle::new(13.0, 440.0).lh(16.0);
/// The bar's height under Home's search: its 28 pt buttons and the 8 pt under them. What Home pins
/// to the first group's line (New session) moves down by it.
pub(crate) const BAR_H: f32 = 36.0;

pub(crate) fn bar(s: &App, p: &Pal) -> El {
    let busy = !matches!(s.kernel.slots.get(&SYNC).phase, Phase::Idle);
    let export = button(p, "sync-export", &ic::DOWNLOAD, t!("rune.sync.export"), busy)
        .on_press_tx(|s: &mut App, _: &mut Tx| super::export_all(s));
    let files = button(p, "sync-import-files", &ic::CLOUD_UPLOAD, t!("rune.sync.import"), busy)
        .on_press_tx(|s: &mut App, tx: &mut Tx| super::pick_files(s, tx));
    let folder = button(p, "sync-import-folder", &ic::FOLDER, t!("rune.sync.importFolder"), busy)
        .on_press_tx(|s: &mut App, tx: &mut Tx| super::pick_folder(s, tx));
    row().key("home-sync").w_full().h(BAR_H).gap(4.0).pb(BAR_H - 28.0).child(export).child(files).child(folder)
}

fn button(p: &Pal, key: &'static str, glyph: &'static rune::Icon, label: &str, busy: bool) -> El {
    let ink = if busy { p.faint } else { p.muted };
    let b = row()
        .key(key)
        .role("button")
        .label(label.to_owned())
        .h(28.0)
        .px(if opencode_ui::style::compositor() { 12.0 } else { 8.0 })
        .gap(6.0)
        .center_y()
        .radius(if opencode_ui::style::compositor() { 14.0 } else { 6.0 })
        .hover(p.hover)
        .press(p.pressed)
        .child(icon(glyph, 16.0).color(ink))
        .child(text(label.to_owned()).font(LABEL).color(ink));
    opencode_ui::style::glass_halo(opencode_ui::style::capsule_glass(b, false), key, 14.0)
}
