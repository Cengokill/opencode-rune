//! Cengokill's fork: the group menus' liquid glass. Official's menus are opaque (`menu-v2`); a
//! menu marked [`Menu::liquid`] is a deliberate difference, worn while Liquid glass is on.

use rune::{BackdropBlur, Color, El, Shadow, Transition, col};

use super::menu::{Entry, Menu};
use crate::palette::Pal;
use crate::popover::{self, MENU};

/// Rounder than [`MENU`]: 16 pt corners, and rows lit as pills 6 pt in from them.
const LOOK: popover::Look = popover::Look { inset: 6.0, row_radius: 10.0, ..MENU };

impl Menu {
    /// Drawn as liquid glass, its submenus too. Call it once the menu holds all its rows.
    pub fn liquid(mut self) -> Menu {
        mark(&mut self);
        self
    }

    /// Whether this frame draws it as glass: never while the setting is off (which also covers
    /// reduced transparency, contrast themes and the CPU canvas) or inside Focus Mode's own glass.
    pub(super) fn wears_liquid(&self) -> bool {
        self.liquid && crate::style::glass() && !crate::glass::is_active()
    }

    /// The row metrics its own looks start from.
    pub(super) fn base_look(&self) -> popover::Look {
        if self.wears_liquid() { LOOK } else { MENU }
    }
}

fn mark(menu: &mut Menu) {
    menu.liquid = true;
    for entry in &mut menu.entries {
        if let Entry::Sub(sub) = entry {
            mark(&mut sub.menu);
        }
    }
}

/// [`popover::surface`] in glass: a thin tint of the theme's own surface over a light, saturated
/// blur that lets what is behind still show, a bright top edge and a soft deep shadow.
pub(super) fn surface<S: 'static>(p: &Pal, key: &str, label: &str) -> El {
    shell(p, key, label).on_press(|_: &mut S| {})
}

fn shell(p: &Pal, key: &str, label: &str) -> El {
    let (tint, edge, top, bottom, far, near) = if p.dark {
        (0.42, 0.20, 0.24, 0.08, 0.40, 0.22)
    } else {
        (0.26, 0.70, 1.00, 0.55, 0.20, 0.10)
    };
    let shadow = |y, blur, inset, color| Shadow { x: 0.0, y, blur, spread: 0.0, inset, color };
    let mut el = col()
        .key(key)
        .role("menu")
        .label(label)
        .radius(LOOK.radius())
        .clip_soft(0.0)
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
        .instant_changes()
        // Thicker at the top, thinner at the foot, as light falls through a pane.
        .gradient(p.layer1.alpha(p.layer1.a * (tint + 0.16)), p.layer1.alpha(p.layer1.a * tint))
        .backdrop_blur(BackdropBlur::new(9.0).saturate(2.0));
    if !crate::style::settled_software() {
        el = el
            .box_shadow(shadow(14.0, 36.0, false, Color::BLACK.alpha(far)))
            .box_shadow(shadow(3.0, 8.0, false, Color::BLACK.alpha(near)));
    }
    el.outline(0.5, 0.0, Color::BLACK.alpha(if p.dark { 0.45 } else { 0.12 }))
        .border(0.5, Color::WHITE.alpha(edge))
        .box_shadow(shadow(1.0, 0.0, true, Color::WHITE.alpha(top)))
        .box_shadow(shadow(-1.0, 0.0, true, Color::WHITE.alpha(bottom)))
}

#[cfg(test)]
#[path = "liquid_tests.rs"]
mod tests;
