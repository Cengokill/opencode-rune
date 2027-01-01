//! Cengokill's fork: the menus' liquid glass. Official's menus are opaque (`menu-v2`); this is a
//! deliberate difference, worn by every menu while Liquid glass is on.

use rune::{BackdropBlur, Color, El, Shadow, Transition, col};

use crate::palette::Pal;
use crate::popover::{self, MENU};

/// Rounder than [`MENU`]: 16 pt corners, and rows lit as pills 6 pt in from them.
const LOOK: popover::Look = popover::Look { inset: 6.0, row_radius: 10.0, ..MENU };

/// Whether menus are glass this frame: never while the setting is off (which also covers reduced
/// transparency, contrast themes and the CPU canvas) or inside Focus Mode's own glass.
pub fn menus_are_glass() -> bool {
    crate::style::glass() && !crate::glass::is_active()
}

/// `look` with the glass's rounder insets while menus are glass.
pub(super) fn fit(look: popover::Look) -> popover::Look {
    if menus_are_glass() { popover::Look { inset: LOOK.inset, row_radius: LOOK.row_radius, ..look } } else { look }
}

/// The metrics a menu built by hand lays its rows out with.
pub fn menu_look() -> popover::Look {
    fit(MENU)
}

/// The corners of what a hand-built menu clips inside itself: the glass's, or `solid`.
pub fn menu_radius(solid: f32) -> f32 {
    if menus_are_glass() { LOOK.radius() } else { solid }
}

/// A menu surface built by hand: `el` in glass with `radius` corners, or `solid(el)` without.
pub fn menu_material(el: El, p: &Pal, radius: f32, solid: impl FnOnce(El) -> El) -> El {
    if menus_are_glass() { material(el.radius(radius), p) } else { solid(el) }
}

/// [`popover::surface`] with [`MENU`]'s look, in glass while it's on. It takes presses on its own
/// empty space, so they don't reach the dismiss layer under it.
pub fn menu_surface<S: 'static>(p: &Pal, key: &str, label: &str) -> El {
    if !menus_are_glass() {
        return popover::surface::<S>(p, MENU, key, label);
    }
    let shell = col()
        .key(key)
        .role("menu")
        .label(label)
        .radius(LOOK.radius())
        .clip_soft(0.0)
        .transition(Transition::none())
        .motion(rune::Spring::NONE)
        .instant_changes();
    material(shell, p).on_press(|_: &mut S| {})
}

/// A thin tint of the theme's own surface over a light, saturated blur that lets what is behind
/// still show, a bright top edge and a soft deep shadow.
fn material(el: El, p: &Pal) -> El {
    let (tint, edge, top, bottom, far, near) = if p.dark {
        (0.42, 0.20, 0.24, 0.08, 0.40, 0.22)
    } else {
        (0.26, 0.70, 1.00, 0.55, 0.20, 0.10)
    };
    let shadow = |y, blur, inset, color| Shadow { x: 0.0, y, blur, spread: 0.0, inset, color };
    let mut el = el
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
