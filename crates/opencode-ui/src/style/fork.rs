//! Cengokill's fork: the composer's softer ink and shadows, and the seasonal look of a working
//! conversation's indicator.

use rune::{Color, El};

use super::{busy_glyph, busy_ink, static_ring};
use crate::palette::Pal;
use crate::seasonal;

/// The ink of what the composer and its status bar say: the text colour, a good way toward black in
/// light mode, as the Claude Code app's (Cengokill's fork, a deliberate difference).
pub fn composer_ink(p: &Pal) -> Color {
    if p.dark { p.text } else { p.text.mix(Color::BLACK, 0.5) }
}

/// The composer box's shadows: the raised elevation with a wider, softer drop under it in light
/// mode, as the Claude Code app's (Cengokill's fork, a deliberate difference).
pub fn composer_elevation(p: &Pal) -> [rune::Shadow; 4] {
    if p.dark {
        return p.floating;
    }
    let drop = |y: f32, blur: f32, spread: f32, alpha: f32| rune::Shadow { y, blur, spread, color: Color::BLACK.alpha(alpha), ..rune::Shadow::default() };
    [drop(10.0, 32.0, 0.0, 0.09), drop(2.0, 8.0, -1.0, 0.07), drop(0.0, 0.0, 0.5, 0.16), rune::Shadow::default()]
}

/// A working conversation's indicator at `size`: [`busy_glyph`], or the day's
/// [`crate::seasonal`] illustration. Other loading draws [`busy_glyph`] itself.
pub fn activity_ring_sized(p: &Pal, size: f32) -> El {
    let k = crate::palette::kit(p);
    seasonal_glyph(&k, size, busy_ink(&k), seasonal::Motion::Loop).unwrap_or_else(|| busy_glyph(&k, size))
}

pub(super) fn seasonal_glyph(k: &rune_kit::Kit, size: f32, ink: Color, motion: seasonal::Motion) -> Option<El> {
    match seasonal::look() {
        seasonal::Look::Standard => None,
        seasonal::Look::Seasonal { event, mono } => {
            // A contrast theme paints in its own inks only.
            let mono = (mono || k.forced.is_some()).then_some(ink);
            Some(seasonal::glyph(event, size, k.dark, mono, motion))
        }
    }
}

/// Static Soft Radar busy glyph at `size` with zero animation wakes, for settled software tiers,
/// or the day's [`crate::seasonal`] illustration at rest (Cengokill's fork).
pub fn activity_ring_static(p: &Pal, size: f32) -> El {
    let k = crate::palette::kit(p);
    if let Some(glyph) = seasonal_glyph(&k, size, busy_ink(&k), seasonal::Motion::Still) {
        return glyph;
    }
    busy_glyph_static(p, size)
}

/// [`busy_glyph`] at rest, for loading that is not a working conversation: no [`crate::seasonal`] look.
pub fn busy_glyph_static(p: &Pal, size: f32) -> El {
    static_ring(size, busy_ink(&crate::palette::kit(p)))
}
