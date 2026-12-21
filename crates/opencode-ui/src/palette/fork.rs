//! Cengokill's fork: liquid glass popups and the Compositor theme's controls in the kit.

use rune_kit::Kit;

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
