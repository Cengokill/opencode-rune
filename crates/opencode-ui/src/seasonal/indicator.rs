//! The illustration as an element: its box, accessibility, inks and whether it moves.

use rune::{Color, El, el};

use super::{Event, events};

/// Whether the illustration plays or holds its resting pose. A playing one still rests under
/// reduced motion: Rune holds a repeating sequence on its first beat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Loop,
    Still,
}

/// The inks of one illustration.
#[derive(Clone, Copy)]
pub(super) struct Inks {
    pub body: Color,
    pub accent: Color,
    pub light: Option<Color>,
}

fn inks(event: Event, dark: bool, mono: Option<Color>) -> Inks {
    if let Some(ink) = mono {
        return Inks { body: ink, accent: ink, light: None };
    }
    let pick = |light: u32, night: u32| Color::srgb(if dark { night } else { light });
    match event {
        Event::Fish => Inks { body: pick(0x2478D4, 0x60A5FA), accent: pick(0x1656A6, 0x93C5FD), light: None },
        Event::Bell => Inks { body: pick(0xC58B17, 0xFACC55), accent: pick(0xC58B17, 0xFACC55), light: None },
        Event::Pumpkin => Inks { body: pick(0xE96D13, 0xFF913D), accent: pick(0x438347, 0x7BC47F), light: Some(pick(0xFFD65A, 0xFFE69A)) },
        Event::Gift => Inks { body: pick(0xD93845, 0xFF6573), accent: pick(0xC68A16, 0xFFD166), light: None },
    }
}

/// `event`'s illustration, `size` points square. `mono` paints it all in that ink.
pub fn glyph(event: Event, size: f32, dark: bool, mono: Option<Color>, motion: Motion) -> El {
    let inks = inks(event, dark, mono);
    el().role("progressbar")
        .label(rune::labels::label(rune::Label::Loading))
        .size(size, size)
        .pixel_snap(false)
        .child(events::draw(event, size, inks, motion))
        .key("ring")
}
