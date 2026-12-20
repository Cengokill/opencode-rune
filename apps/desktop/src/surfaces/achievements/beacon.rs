//! The Achievements button of the sidebar after an achievement is earned in the normal display:
//! it plays a warm pixelated wave across the button (0.7 s) and then keeps the icon glowing gold
//! until the Achievements page is opened (Cengokill's fork, no counterpart in the official app).
//! An explicit state machine: `step` moves it and returns what the caller must do.

use opencode_ui::palette::Pal;
use rune::{Beat, Color, Easing, El, Icon, Sequence, Tx, col, el, icon, row};

use crate::App;

/// Ambient pulse cadence (matches `titlebar_pill_attention.rs` and `AGENTS.md` 30 fps cap).
const GLOW_FPS: f32 = 30.0;

/// What the button shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Beacon {
    #[default]
    Idle,
    /// Lit until the Achievements page is opened; `round` counts the achievements that lit it,
    /// so each one plays the wave again.
    Lit { round: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// An achievement was earned.
    Earned,
    /// The page was opened.
    Opened,
}

/// What the caller does after a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Effects {
    /// The button changes: the sidebar redraws.
    pub redraw: bool,
}

pub fn step(state: &mut Beacon, event: Event) -> Effects {
    match (*state, event) {
        (Beacon::Idle, Event::Earned) => {
            *state = Beacon::Lit { round: 1 };
            Effects { redraw: true }
        }
        (Beacon::Lit { round }, Event::Earned) => {
            *state = Beacon::Lit { round: round.wrapping_add(1) };
            Effects { redraw: true }
        }
        (Beacon::Lit { .. }, Event::Opened) => {
            *state = Beacon::Idle;
            Effects { redraw: true }
        }
        (Beacon::Idle, Event::Opened) => Effects::default(),
    }
}

/// The round of the wave the button plays now, when it is lit.
pub fn round(s: &App) -> Option<u32> {
    match s.kernel.slots.get(&super::BEACON) {
        Beacon::Lit { round } => Some(*round),
        Beacon::Idle => None,
    }
}

/// Moves the beacon.
pub fn send(s: &mut App, event: Event, _tx: &mut Tx) {
    let _ = step(s.kernel.slots.get_mut(&super::BEACON), event);
}

/// Animated background wave for the sidebar button when an achievement is earned: warm pixelated
/// cells spread out from the centre to the edges over 0.7 s and then fade away, leaving the button
/// back at its normal fill.
pub(crate) fn wave() -> El {
    const COLS: usize = 18;
    const ROWS: usize = 4;
    const OUT: Easing = Easing::cubic(0.16, 1.0, 0.3, 1.0);
    const PIXEL: &[Beat] = &[
        Beat::new(0.0).easing(OUT).opacity(0.0).scale(0.55),
        Beat::new(0.07).easing(OUT).opacity(1.0).scale(1.12),
        Beat::new(0.15).easing(OUT).opacity(0.95).scale(1.0),
        Beat::new(0.28).easing(OUT).opacity(0.0).scale(0.92),
    ];
    // Warm palette (gold, amber, orange, deep orange, coral) instead of the theme accent blue.
    const WARM: [u32; 5] = [0xFBBF24, 0xF59E0B, 0xF97316, 0xEA580C, 0xEF6C46];
    let cx = (COLS - 1) as f32 / 2.0;
    let cy = (ROWS - 1) as f32 / 2.0;
    let whole = Some(0.0);
    let mut grid = col().w_full().h_full();
    for r in 0..ROWS {
        let mut line = row().w_full().grow(1.0).min_h(0.0);
        for c in 0..COLS {
            let dx = (c as f32 - cx) / cx;
            let dy = (r as f32 - cy) / cy;
            let radial = (dx * dx * 0.85 + dy * dy * 0.15).sqrt().min(1.0);
            // Small deterministic jitter for a stepped, pixelated ripple edge.
            let hash = (c.wrapping_mul(17) ^ r.wrapping_mul(31)) & 7;
            let jitter = hash as f32 * 0.011;
            let delay = ((radial + jitter).min(1.0) * 0.42) as f64;
            let color = Color::srgb(WARM[(c.wrapping_mul(3) + r.wrapping_mul(7) + hash) % WARM.len()]);
            let cell = el()
                .grow(1.0)
                .h_full()
                .fill(color)
                .sequence(Sequence::new(PIXEL).delay(delay));
            line = line.child(cell);
        }
        grid = grid.child(line);
    }
    el().pin(whole, whole, whole, whole)
        .radius(opencode_ui::style::r(6.0))
        .clip_soft(0.0)
        .a11y_hidden()
        .child(grid)
}

/// The Achievements icon once lit: ochre/gold with a soft repeating sheen directly on the trophy
/// strokes (no circular halo behind it) until the user opens the Achievements page.
pub(crate) fn gold_icon(p: &Pal, glyph: &'static Icon, round: u32) -> El {
    const SHINE: &[Beat] = &[
        Beat::new(0.0).easing(Easing::EASE_IN_OUT).opacity(0.0),
        Beat::new(0.75).easing(Easing::EASE_IN_OUT).opacity(0.95),
        Beat::new(1.5).easing(Easing::EASE_IN_OUT).opacity(0.0),
    ];
    let gold = Color::srgb(if p.dark { 0xE5A92A } else { 0xC98614 });
    let bright = Color::srgb(if p.dark { 0xFFF3B0 } else { 0xFFE066 });
    el().key(format!("sidebar-achievements-gold-{round}"))
        .size(16.0, 16.0)
        .child(icon(glyph, 16.0).color(gold).absolute(0.0, 0.0))
        .child(
            icon(glyph, 16.0)
                .color(bright)
                .absolute(0.0, 0.0)
                .sequence(Sequence::new(SHINE).repeating().fps(GLOW_FPS)),
        )
}
