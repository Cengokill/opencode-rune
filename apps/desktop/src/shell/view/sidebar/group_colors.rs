//! Cengokill's fork: each project group's colour in the Sessions sidebar, as the tab groups had
//! before the official sections replaced them: a tinted pill around the name, a tinted rail beside
//! its sessions, and a row of swatches in the group's menu. The colours chosen back then
//! (`tabs.groups`) are carried over once.

use std::collections::BTreeMap;

use opencode_i18n::t;
use opencode_kernel::Slot;
use opencode_ui::palette::Pal;
use opencode_ui::popup::{Item, Menu};
use opencode_ui::style::UI_MED;
use rune::{Color, El, oklch, oklcha, row, text};
use serde_json::{Map, Value};

use crate::App;

const GLOBAL: &str = "opencode.global.dat";
const KEY: &str = "sidebar.groupColors";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Hue {
    Blue,
    Green,
    Orange,
    Purple,
    Pink,
    Cyan,
    Gray,
}

/// The colours a group gets on its own: gray is only ever chosen.
const AUTO: [Hue; 6] = [Hue::Blue, Hue::Green, Hue::Orange, Hue::Purple, Hue::Cyan, Hue::Pink];

impl Hue {
    fn name(self) -> &'static str {
        match self {
            Hue::Blue => "blue",
            Hue::Green => "green",
            Hue::Orange => "orange",
            Hue::Purple => "purple",
            Hue::Pink => "pink",
            Hue::Cyan => "cyan",
            Hue::Gray => "gray",
        }
    }

    fn parse(name: &str) -> Option<Hue> {
        AUTO.into_iter().chain([Hue::Gray]).find(|h| h.name() == name)
    }

    fn label(self) -> &'static str {
        match self {
            Hue::Blue => t!("tabs.groups.color.blue"),
            Hue::Green => t!("tabs.groups.color.green"),
            Hue::Orange => t!("tabs.groups.color.orange"),
            Hue::Purple => t!("tabs.groups.color.purple"),
            Hue::Pink => t!("tabs.groups.color.pink"),
            Hue::Cyan => t!("tabs.groups.color.cyan"),
            Hue::Gray => t!("tabs.groups.color.gray"),
        }
    }
}

/// The chosen colours, by project id (or folder, for a choice made before this list existed).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Colors(BTreeMap<String, Hue>);

impl Colors {
    fn from_json(v: &Value) -> Colors {
        let entries = v.as_object().into_iter().flatten();
        Colors(entries.filter_map(|(k, v)| Some((k.clone(), Hue::parse(v.as_str()?)?))).collect())
    }

    /// The project colours the old tab groups kept (`tabs.groups`, keyed `project:<id or folder>`).
    fn from_tab_groups(v: &Value) -> Colors {
        let entries = v["colors"].as_object().into_iter().flatten();
        Colors(entries.filter_map(|(k, v)| Some((k.strip_prefix("project:")?.to_owned(), Hue::parse(v.as_str()?)?))).collect())
    }

    fn to_json(&self) -> Value {
        Value::Object(self.0.iter().map(|(k, h)| (k.clone(), Value::from(h.name()))).collect::<Map<_, _>>())
    }

    /// The colour of project `id` in `dir`: the one chosen for it, else one that stays its own.
    pub(crate) fn of(&self, id: &str, dir: &str) -> Hue {
        let chosen = self.0.get(id).or_else(|| self.0.get(dir));
        chosen.copied().unwrap_or_else(|| {
            // FNV-1a: the same colour on every launch and machine.
            let hash = id.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
            AUTO[hash as usize % AUTO.len()]
        })
    }
}

pub(crate) static GROUP_COLORS: Slot<Colors> = Slot::new();

/// Reads the colours, carrying over the old tab groups' the first time (`ns`: the window's row).
pub(crate) fn restore(s: &mut App, ns: &str) {
    let colors = match crate::storage::json(GLOBAL, KEY) {
        Some(v) => Colors::from_json(&v),
        None => {
            let old = crate::storage::json(ns, "tabs.groups").map(|v| Colors::from_tab_groups(&v)).unwrap_or_default();
            if old != Colors::default() && crate::attended() && s.persists() {
                crate::storage::set_json(GLOBAL, KEY, &old.to_json());
            }
            old
        }
    };
    *s.kernel.slots.get_mut(&GROUP_COLORS) = colors;
}

pub(crate) fn color(s: &App, id: &str, dir: &str) -> Hue {
    match s.kernel.slots.try_get(&GROUP_COLORS) {
        Some(colors) => colors.of(id, dir),
        None => Colors::default().of(id, dir),
    }
}

/// The group menu's colours, as one row of round swatches.
pub(crate) fn swatches(mut menu: Menu, chosen: Hue) -> Menu {
    for hue in AUTO.into_iter().chain([Hue::Gray]) {
        let (light, dark) = (tint(hue, false).rail, tint(hue, true).rail);
        menu = menu.item(Item::new(format!("color:{}", hue.name()), hue.label()).swatch([light, light], [dark, dark]).radio(hue == chosen).inline());
    }
    menu
}

/// Takes a `color:` pick for project `id`; false for any other pick.
pub(crate) fn pick(s: &mut App, picked: &str, id: &str) -> bool {
    let Some(hue) = picked.strip_prefix("color:").and_then(Hue::parse) else { return false };
    let colors = s.kernel.slots.get_mut(&GROUP_COLORS);
    colors.0.insert(id.to_owned(), hue);
    let json = colors.to_json();
    if s.persists() {
        crate::storage::set_json(GLOBAL, KEY, &json);
    }
    true
}

/// A group colour's pill fill, ink, border and rail (`tab-groups.css`).
pub(crate) struct Tint {
    pub(crate) bg: Color,
    pub(crate) fg: Color,
    pub(crate) border: Color,
    pub(crate) rail: Color,
}

pub(crate) fn tint(hue: Hue, dark: bool) -> Tint {
    let (h, bd, fd, bl, fl) = match hue {
        Hue::Blue => (254.0, 0.056, 0.068, 0.032, 0.105),
        Hue::Cyan => (206.0, 0.046, 0.06, 0.028, 0.092),
        Hue::Green => (158.0, 0.044, 0.058, 0.028, 0.095),
        Hue::Orange => (56.0, 0.045, 0.062, 0.03, 0.1),
        Hue::Purple => (292.0, 0.056, 0.068, 0.032, 0.105),
        Hue::Pink => (350.0, 0.05, 0.064, 0.03, 0.102),
        Hue::Gray if dark => {
            return Tint {
                bg: oklch(0.248, 0.006, 260.0),
                fg: oklch(0.855, 0.008, 260.0),
                border: oklcha(0.35, 0.008, 260.0, 0.5),
                rail: oklcha(0.64, 0.01, 260.0, 0.78),
            };
        }
        Hue::Gray => {
            return Tint {
                bg: oklch(0.942, 0.004, 260.0),
                fg: oklch(0.39, 0.008, 260.0),
                border: oklcha(0.865, 0.006, 260.0, 0.72),
                rail: oklcha(0.54, 0.01, 260.0, 0.78),
            };
        }
    };
    if dark {
        Tint {
            bg: oklch(0.252, bd, h),
            fg: oklch(0.875, fd, h),
            border: oklcha(0.36, bd * 1.3, h, 0.5),
            rail: oklcha(0.65, fd * 1.45, h, 0.78),
        }
    } else {
        Tint {
            bg: oklch(0.942, bl, h),
            fg: oklch(0.39, fl, h),
            border: oklcha(0.865, bl * 1.55, h, 0.72),
            rail: oklcha(0.55, fl, h, 0.78),
        }
    }
}

/// The group's name in its tinted pill; `lead` as in `section_head::heading`.
pub(crate) fn pill(p: &Pal, hue: Hue, name: String, lead: bool) -> El {
    let ink = tint(hue, p.dark);
    let chip = row()
        .key("chip")
        .h(20.0)
        .center_y()
        .shrink()
        .min_w(0.0)
        .px(7.5)
        .radius(opencode_ui::style::r(5.0))
        .fill(ink.bg)
        .border(1.0, ink.border)
        .child(text(name).key("name").font(UI_MED).color(ink.fg).shrink().truncate().dir(rune::Direction::Auto));
    if lead { chip.ml(4.0) } else { chip }
}

#[cfg(test)]
#[path = "group_colors_tests.rs"]
mod tests;
