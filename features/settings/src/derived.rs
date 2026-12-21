//! Values derived from what `settings` saved: font family lists, the terminal leader key and the theme id.

use crate::*;

/// The sans and mono font family lists `settings` picks, as `AppSpec::families` and
/// `Tx::set_font_families` take them: a typed family before the default.
pub fn families(settings: &Settings) -> (String, String) {
    let pick = |custom: &str, chosen: &Font, base: &Font| {
        if custom.is_empty() { chosen.family.to_owned() } else { format!("{}, {}", css_family(custom), base.family) }
    };
    (
        pick(&settings.ui_font_name, &UI_FONTS[settings.ui_font.min(UI_FONTS.len() - 1)], &UI_FONTS[0]),
        pick(&settings.code_font_name, &CODE_FONTS[settings.code_font.min(CODE_FONTS.len() - 1)], &CODE_FONTS[0]),
    )
}

pub(crate) fn parse_leader_key(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("none") {
        return None;
    }
    s.parse::<rune::Chord>().ok().map(|c| c.to_string())
}

/// Accepts any safe saved theme id — bundled, plugin (`<plugin>:<id>`), or custom theme loaded
/// from disk (including spaces and non-ASCII filenames) — while rejecting empty strings, control
/// characters, oversized values, and `CONTRAST`.
fn is_valid_theme_id(id: &str) -> bool {
    !id.is_empty()
        && id != opencode_ui::themes::CONTRAST
        && id.len() <= 128
        && !id.chars().any(char::is_control)
}

/// A saved theme id: one of Desktop's, a plugin's (`<plugin>:<id>`), or a custom theme loaded
/// from user/project config dirs, kept as written so startup and project switches preserve the
/// selection until custom/plugin themes register (`packages/ui/src/theme/context.tsx:460-462`).
pub(crate) fn theme_id(id: &str) -> String {
    let trimmed = id.trim();
    if trimmed.is_empty()
        || trimmed == opencode_ui::themes::DEFAULT
        || trimmed == opencode_ui::themes::CONTRAST
    {
        return opencode_ui::themes::DEFAULT.to_owned();
    }
    // Check syntax before calling `themes::all()` so persisted valid ids do not parse the bundled
    // themes catalog on startup (while still accepting any already-registered id outside that rule).
    if is_valid_theme_id(trimmed) || opencode_ui::themes::all().iter().any(|t| t.id == trimmed) {
        return trimmed.to_owned();
    }
    opencode_ui::themes::DEFAULT.to_owned()
}
