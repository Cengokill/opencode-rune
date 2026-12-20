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

/// A saved theme id: one of Desktop's, or a plugin's (`<plugin>:<id>`), kept as written since
/// plugins register their themes after the settings load.
pub(crate) fn theme_id(id: &str) -> String {
    if id.contains(':') { return id.to_owned(); }
    let all = opencode_ui::themes::all();
    all.get(opencode_ui::themes::index(id)).map_or_else(|| opencode_ui::themes::DEFAULT.to_owned(), |t| t.id.clone())
}
