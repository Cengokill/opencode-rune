//! Cengokill's fork: liquid glass popups and the Compositor theme's controls in the kit.

use rune_kit::Kit;

use rune::Color;

use super::Pal;

/// A kit built once for one of the default theme's looks.
pub(crate) type KitSlot = std::sync::OnceLock<std::sync::Arc<Kit>>;

/// CompositorWindows' controls (`VisualStyle.cpp`): capsule buttons of translucent white (black in
/// the light appearance) with a 1 px rim, a blue primary, 8 pt fields and a pill segmented control.
fn compositor(k: &mut Kit, p: &Pal) {
    if !crate::themes::all().get(p.theme).is_some_and(|i| i.id == crate::themes::COMPOSITOR) {
        return;
    }
    let ink = if p.dark { rune::Color::WHITE } else { rune::Color::BLACK };
    k.radius = rune_kit::Radius { xs: 4.0, sm: 8.0, md: 14.0, lg: 16.0, xl: 20.0 };
    k.c.bg_button_neutral = ink.alpha(if p.dark { 0.10 } else { 0.06 });
    k.elevation.button_neutral = vec![
        rune::Shadow { spread: 1.0, color: ink.alpha(if p.dark { 0.18 } else { 0.12 }), inset: true, ..rune::Shadow::default() },
        rune::Shadow { y: 1.0, blur: 3.0, color: rune::Color::BLACK.alpha(if p.dark { 0.30 } else { 0.08 }), ..rune::Shadow::default() },
    ];
    k.c.bg_icon_button_contrast = p.bg_accent;
    k.c.submit_fg = rune::Color::WHITE;
    k.metrics.field = Some(rune_kit::FieldMetrics { radius: 8.0, ..rune_kit::FieldMetrics::kit(k) });
    k.metrics.segmented = Some(rune_kit::SegmentedMetrics { radius: 14.0, ..rune_kit::SegmentedMetrics::kit(k) });
}

/// `glass.css`: the kit's own popups (selects, hover cards) frost while liquid glass is on.
fn frost_popups(k: &mut Kit) {
    if crate::style::glass() {
        k.metrics.popup_backdrop = Some(rune_kit::PopupBackdrop::frosted(22.0, crate::style::GLASS_FILL));
    }
}

/// Everything the fork changes in a kit, after official's own settings.
pub(super) fn dress(k: &mut Kit, p: &Pal) {
    frost_popups(k);
    compositor(k, p);
}

/// `ink` on `fill` when it reads there (WCAG's 3:1 for controls), else `other`. A theme can name a
/// black ink for a near-black button: the Compositor theme's light Submit does.
pub(super) fn readable_on(fill: Color, ink: Color, other: Color) -> Color {
    // WCAG's relative luminance, on linear light: `Color::luminance` weighs the encoded values.
    let light = |c: Color| {
        let linear = |v: f32| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
    };
    let ratio = |c: Color| {
        let (a, b) = (light(c) + 0.05, light(fill) + 0.05);
        a.max(b) / a.min(b)
    };
    if ratio(ink) >= 3.0 || ratio(ink) >= ratio(other) { ink } else { other }
}

#[cfg(test)]
#[path = "fork_tests.rs"]
mod tests;
