//! Cengokill's fork: the liquid glass surfaces and the Compositor look's capsules, halo and radii.

use rune::{Color, El, el};

use super::permanent_cpu_canvas;

thread_local! {
    /// Cengokill's fork: liquid glass this frame (Settings › Appearance, unless the system asks for
    /// reduced transparency or a contrast theme is on; the host decides).
    static GLASS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Tells this frame's views whether floating surfaces are glass; the host calls it before building them.
pub fn set_glass(on: bool) { GLASS.set(on); }

/// Floating surfaces are glass this frame (never on the CPU canvas, which draws no blur).
pub fn glass() -> bool { GLASS.get() && !permanent_cpu_canvas() }

thread_local! {
    /// The Compositor theme paints this frame (the host sets it from the theme chosen).
    static COMPOSITOR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The appearance it paints is dark (its glass is white on dark, black on light).
    static COMPOSITOR_DARK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Tells this frame's views whether the Compositor look is on; the host calls it before building them.
pub fn set_compositor(on: bool, dark: bool) {
    COMPOSITOR.set(on);
    COMPOSITOR_DARK.set(dark);
}

/// The Compositor look (CompositorWindows' graphite surfaces, capsule controls and rounder cards) is on.
pub fn compositor() -> bool { COMPOSITOR.get() }

/// A corner radius: `r` as Desktop draws it, rounder in the Compositor look (6 becomes 11, 10 becomes 18).
pub fn r(r: f32) -> f32 { if compositor() { r * 1.8 } else { r } }

/// Compositor's glass on a capsule (`VisualStyle.cpp`'s selected tab: white 23 % over the top, 9 % in the
/// middle, 12 % at the foot, a 1 px rim of white 36 %). The same `e` unchanged in any other theme.
pub fn capsule_glass(e: El, strong: bool) -> El {
    if !compositor() {
        return e;
    }
    let (ink, k) = if COMPOSITOR_DARK.get() { (Color::WHITE, 1.0) } else { (Color::BLACK, 0.5) };
    let (top, bottom) = if strong { (0.23, 0.12) } else { (0.10, 0.04) };
    e.fill(Color::TRANSPARENT)
        .gradient(ink.alpha(top * k), ink.alpha(bottom * k))
        .border_gradient(1.0, ink.alpha(if strong { 0.36 } else { 0.18 } * k), ink.alpha(0.08 * k))
}

thread_local! {
    /// Where the pointer is over each glass control (top-left of its light, in the control's own points), by key.
    static HALO: std::cell::RefCell<std::collections::HashMap<String, rune::Live<[f32; 2]>>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The light's diameter, in points.
const HALO_SIZE: f32 = 72.0;

/// Liquid Glass's light under the pointer (iOS 26): a soft round highlight that follows the pointer
/// over `e` and fades in with the hover. It moves as a live value, so the view is not rebuilt per move.
/// `key` is `e`'s own key. `e` unchanged outside the Compositor look.
pub fn glass_halo(e: El, key: &str, radius: f32) -> El {
    if !compositor() {
        return e;
    }
    let (live, glow) = halo(key);
    lit(e.clip_rounded(radius), live).child(glow)
}

/// [`glass_halo`] on a button with an outer focus ring: clipping the button would cut the ring off,
/// so the light is clipped by a layer of its own.
pub fn glass_halo_ringed(e: El, key: &str, radius: f32) -> El {
    if !compositor() {
        return e;
    }
    let (live, glow) = halo(key);
    lit(e, live).child(el().absolute(0.0, 0.0).w_full().h_full().clip_rounded(radius).a11y_hidden().child(glow))
}

/// `key`'s light and the value that moves it.
fn halo(key: &str) -> (rune::Live<[f32; 2]>, El) {
    let live = HALO.with(|h| h.borrow_mut().entry(key.to_owned()).or_insert_with(|| rune::Live::new([-HALO_SIZE, -HALO_SIZE])).clone());
    let ink = if COMPOSITOR_DARK.get() { Color::WHITE } else { Color::BLACK };
    let k = if COMPOSITOR_DARK.get() { 1.0 } else { 0.5 };
    let glow = el()
        .key(format!("{key}-halo"))
        .absolute(0.0, 0.0)
        .size(HALO_SIZE, HALO_SIZE)
        .radius(HALO_SIZE / 2.0)
        .a11y_hidden()
        .radial_gradient([0.5, 0.5], HALO_SIZE / 2.0, [(0.0, ink.alpha(0.26 * k)), (0.5, ink.alpha(0.10 * k)), (1.0, ink.alpha(0.0))])
        .live_offset(&live)
        .group_opacity(0.0, 1.0);
    (live, glow)
}

/// `e` moving `live` with the pointer over it.
fn lit(e: El, live: rune::Live<[f32; 2]>) -> El {
    e.hover_group().on_pointer_move_any(move |ev, tx| {
        live.set([ev.x - HALO_SIZE / 2.0, ev.y - HALO_SIZE / 2.0]);
        tx.live_only();
    })
}

/// `glass.css`'s share of a floating surface's fill kept over the blur (`--glass-fill-strength`).
pub const GLASS_FILL: f32 = 0.68;

/// `e` as a glass surface (`glass.css`): `fill` at `strength` of its opacity over a 22 pt blur of
/// what the window draws behind it (`--glass-blur`). Unchanged while glass is off.
pub fn glass_surface(e: El, fill: Color, strength: f32) -> El {
    if !glass() {
        return e;
    }
    e.fill(fill.alpha(fill.a * strength)).backdrop_blur(22.0)
}
