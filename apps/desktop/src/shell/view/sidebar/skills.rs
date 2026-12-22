//! "My skills" at the sidebar's foot: it opens the OpenCode skills folder in the system's file manager.

use super::*;

/// The folder OpenCode reads its skills from: `skills` in the config folder (`XDG_CONFIG_HOME`, else `~/.config`).
fn skills_dir() -> Option<std::path::PathBuf> {
    let config = match std::env::var_os("XDG_CONFIG_HOME").filter(|d| !d.is_empty()) {
        Some(dir) => std::path::PathBuf::from(dir),
        None => std::path::Path::new(&std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?).join(".config"),
    };
    Some(config.join("opencode").join("skills"))
}

/// Opens the folder itself (Reveal would open its parent with the folder selected). The path is
/// fixed and ours, so the file manager is started directly on it.
fn open(s: &mut App) {
    let Some(dir) = skills_dir() else { return };
    // A fresh install has none yet: the file manager opens on an empty folder rather than an error.
    if let Err(why) = std::fs::create_dir_all(&dir) {
        opencode_ui::toast::fail(s, t!("rune.skills.failed"), why.to_string());
        return;
    }
    if crate::headless() {
        return;
    }
    let manager = if cfg!(target_os = "windows") { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    if let Err(why) = std::process::Command::new(manager).arg(&dir).spawn() {
        opencode_ui::toast::fail(s, t!("rune.skills.failed"), why.to_string());
    }
}

/// A soft-tinted pill: the accent at low strength behind accent words, an arrow out at the end.
pub(super) fn button(p: &Pal) -> El {
    let pill = row()
        .key("my-skills")
        .role("button")
        .label(t!("rune.skills.title"))
        .h(38.0)
        .w_full()
        .mt(8.0)
        .px(16.0)
        .gap(8.0)
        .center_y()
        .radius(999.0)
        .fill(p.accent.alpha(0.14))
        .hover(p.accent.alpha(0.12))
        .press(p.accent.alpha(0.2))
        .on_press(|s: &mut App| open(s))
        .child(icon(&ic::FOLDER, 16.0).color(p.accent))
        .child(text(t!("rune.skills.title")).font(TextStyle::new(13.0, 540.0).lh(16.0)).color(p.accent).grow(1.0).truncate())
        .child(icon(&ic::SQUARE_ARROW_TOP_RIGHT, 14.0).color(p.accent));
    // The light under the pointer, as on the selected conversation (Compositor look).
    opencode_ui::style::glass_halo(pill, "my-skills", 999.0)
}
