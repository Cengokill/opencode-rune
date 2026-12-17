//! The four illustrations, in a 16 pt view box: one static icon per moving part, moved by a
//! looping keyframe sequence at 30 fps. Each sequence's first beat is the resting pose.

use rune::{Beat, Color, El, Icon, Sequence, el, icon};

use super::Event;
use super::indicator::{Inks, Motion};

macro_rules! part {
    ($name:ident, $body:expr) => {
        static $name: Icon = Icon { name: concat!("seasonal-", stringify!($name)), view: 16.0, body: $body };
    };
}

part!(FISH_BODY, r#"<path fill="currentColor" fill-rule="evenodd" d="M4 8C5.5 4.8 8 3.8 10 3.8C12.9 3.8 14.8 6 14.8 8C14.8 10 12.9 12.2 10 12.2C8 12.2 5.5 11.2 4 8ZM11.6 5.9a1.1 1.1 0 1 0 0 2.2a1.1 1.1 0 1 0 0-2.2Z"/>"#);
part!(FISH_TAIL, r#"<path fill="currentColor" d="M5 8L1 4.4Q2.6 8 1 11.6Z"/>"#);
part!(FISH_FIN, r#"<path fill="currentColor" d="M7.4 9.2Q7.2 14 10.8 13Q9.4 11.6 9.8 9.6Z"/>"#);
part!(FISH_BUBBLE, r#"<circle cx="14.8" cy="5" r="1" fill="none" stroke="currentColor" stroke-width="0.9"/>"#);

part!(BELL_BODY, r#"<path fill="currentColor" d="M8 2.4C5.3 2.4 4.6 4.9 4.6 7.4C4.6 9.6 3.8 10.6 3 11.2V12.4H13V11.2C12.2 10.6 11.4 9.6 11.4 7.4C11.4 4.9 10.7 2.4 8 2.4Z"/><circle cx="8" cy="2" r="1.3" fill="currentColor"/>"#);
part!(BELL_CLAPPER, r#"<circle cx="8" cy="14.1" r="1.5" fill="currentColor"/>"#);
part!(BELL_RING, r#"<path fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" d="M2 4.5L0.8 6.6M14 4.5L15.2 6.6"/>"#);

part!(PUMPKIN_BODY, r#"<path fill="currentColor" fill-rule="evenodd" d="M8 4.4C10 3.3 15.2 4 15.2 9.2C15.2 13.6 11.8 15.2 10.2 14.5Q8 15.6 5.8 14.5C4.2 15.2 0.8 13.6 0.8 9.2C0.8 4 6 3.3 8 4.4ZM3.8 9L5.4 6.4L7 9ZM9 9L10.6 6.4L12.2 9ZM3.8 10.4Q8 12 12.2 10.4L11 13L9.6 12.2L8 13.4L6.4 12.2L5 13Z"/>"#);
part!(PUMPKIN_STEM, r#"<path fill="currentColor" d="M7 4.4Q6.8 1.8 9.6 0.8L10.3 2.3Q8.8 2.8 9 4.4Z"/>"#);
part!(PUMPKIN_LIGHT, r#"<path fill="currentColor" d="M3.8 9L5.4 6.4L7 9ZM9 9L10.6 6.4L12.2 9ZM3.8 10.4Q8 12 12.2 10.4L11 13L9.6 12.2L8 13.4L6.4 12.2L5 13Z"/>"#);

part!(GIFT_BOX, r#"<path fill="currentColor" d="M2.4 8.4H6.9V15.2H2.4ZM9.1 8.4H13.6V15.2H9.1Z"/>"#);
part!(GIFT_BAND, r#"<path fill="currentColor" d="M7.3 8.4H8.7V15.2H7.3Z"/>"#);
part!(GIFT_LID, r#"<path fill="currentColor" d="M1.4 5.2H6.9V7.8H1.4ZM9.1 5.2H14.6V7.8H9.1Z"/>"#);
part!(GIFT_BOW, r#"<path fill="currentColor" d="M7.3 5.2H8.7V7.8H7.3ZM7.8 5.2C5.6 1.6 3.2 2.4 4.2 4.2C4.7 5.1 6.2 5.2 7.8 5.2ZM8.2 5.2C10.4 1.6 12.8 2.4 11.8 4.2C11.3 5.1 9.8 5.2 8.2 5.2Z"/>"#);
part!(GIFT_SPARKS, r#"<path fill="currentColor" d="M1.8 0.8L2.4 2.2L3.8 2.8L2.4 3.4L1.8 4.8L1.2 3.4L0 2.8L1.2 2.2ZM14.2 0.2L14.7 1.5L16 2L14.7 2.5L14.2 3.8L13.7 2.5L12.4 2L13.7 1.5ZM8 0L8.4 0.9L9.3 1.3L8.4 1.7L8 2.6L7.6 1.7L6.7 1.3L7.6 0.9Z"/>"#);

const fn at(t: f64) -> Beat {
    Beat::new(t)
}

// Fish, 2 s: the body bobs along its path, the tail beats, the fin lags, a bubble rises.
const SWIM: &[Beat] = &[at(0.0), at(0.5).translate(0.0, -0.6).rotate(-0.07), at(1.0), at(1.5).translate(0.0, 0.6).rotate(0.07), at(2.0)];
const TAIL: &[Beat] = &[at(0.0), at(0.25).rotate(0.3), at(0.75).rotate(-0.3), at(1.25).rotate(0.3), at(1.75).rotate(-0.3), at(2.0)];
const FIN: &[Beat] = &[at(0.0), at(0.4).rotate(-0.25), at(0.9).rotate(0.15), at(1.4).rotate(-0.25), at(2.0)];
const BUBBLE: &[Beat] = &[at(0.0).opacity(0.0), at(0.4).translate(0.0, 0.5).scale(0.7), at(1.3).translate(0.0, -2.5), at(1.7).opacity(0.0).translate(0.0, -3.2), at(2.0).opacity(0.0)];

// Bell, 2.2 s: a damped swing of up to 15 degrees; the clapper follows late.
const SWING: &[Beat] = &[at(0.0), at(0.3).rotate(0.26), at(0.75).rotate(-0.24), at(1.2).rotate(0.17), at(1.6).rotate(-0.1), at(1.9).rotate(0.04), at(2.2)];
const CLAPPER: &[Beat] = &[at(0.0), at(0.4).rotate(0.3), at(0.87).rotate(-0.3), at(1.32).rotate(0.2), at(1.72).rotate(-0.1), at(2.2)];
const RINGING: &[Beat] = &[at(0.0).opacity(0.0), at(0.3), at(0.5).opacity(0.0), at(0.75), at(0.95).opacity(0.0), at(2.2).opacity(0.0)];

// Pumpkin, 3.2 s: a candle's soft, irregular but repeatable light.
const FLICKER: &[Beat] = &[
    at(0.0), at(0.35).opacity(0.7), at(0.6).opacity(0.95), at(1.05).opacity(0.6), at(1.4).opacity(0.85),
    at(1.95).opacity(0.75), at(2.3), at(2.75).opacity(0.65), at(3.2),
];

// Gift, 2.4 s: pause, two shivers, a squeeze, the lid lifts, sparks, a damped fall.
const SHIVER: &[Beat] = &[at(0.0), at(0.36), at(0.45).rotate(0.08), at(0.54).rotate(-0.08), at(0.63).rotate(0.06), at(0.72), at(2.4)];
const LID: &[Beat] = &[
    at(0.0), at(0.72), at(1.08).translate(0.0, 0.6), at(1.44).translate(0.0, -1.8).rotate(-0.08),
    at(1.8).translate(0.0, -1.6).rotate(-0.08), at(2.0).translate(0.0, 0.3), at(2.16).translate(0.0, -0.3), at(2.4),
];
const SPARKS: &[Beat] = &[at(0.0).opacity(0.0), at(1.35).opacity(0.0).scale(0.8), at(1.55), at(1.8).opacity(0.0).scale(1.05), at(2.4).opacity(0.0)];

/// `e` playing `beats` about `origin` (view-box units), or resting on the first one.
fn play(e: El, beats: &'static [Beat], origin: (f32, f32), motion: Motion) -> El {
    let e = e.origin(origin.0 / 16.0, origin.1 / 16.0);
    match motion {
        Motion::Loop => e.sequence(Sequence::new(beats).repeating().fps(30.0)),
        Motion::Still => {
            let rest = beats[0];
            e.opacity(rest.opacity)
        }
    }
}

fn layer(source: &'static Icon, size: f32, ink: Color) -> El {
    icon(source, size).color(ink).absolute(0.0, 0.0)
}

fn group(size: f32) -> El {
    el().size(size, size).absolute(0.0, 0.0)
}

pub(super) fn draw(event: Event, size: f32, inks: Inks, motion: Motion) -> El {
    let Inks { body, accent, light } = inks;
    let base = el().size(size, size);
    match event {
        Event::Fish => base
            .child(play(
                group(size)
                    .child(play(layer(&FISH_TAIL, size, accent), TAIL, (5.0, 8.0), motion))
                    .child(layer(&FISH_BODY, size, body))
                    .child(play(layer(&FISH_FIN, size, accent), FIN, (8.5, 9.4), motion)),
                SWIM,
                (8.0, 8.0),
                motion,
            ))
            .child(play(layer(&FISH_BUBBLE, size, accent), BUBBLE, (14.8, 5.0), motion)),
        Event::Bell => base
            .child(play(
                group(size).child(layer(&BELL_BODY, size, body)).child(play(layer(&BELL_CLAPPER, size, accent), CLAPPER, (8.0, 9.0), motion)),
                SWING,
                (8.0, 1.5),
                motion,
            ))
            .child(play(layer(&BELL_RING, size, accent), RINGING, (8.0, 8.0), motion)),
        Event::Pumpkin => base
            .child(layer(&PUMPKIN_BODY, size, body))
            .child(layer(&PUMPKIN_STEM, size, accent))
            .children(light.map(|ink| play(layer(&PUMPKIN_LIGHT, size, ink), FLICKER, (8.0, 10.0), motion))),
        Event::Gift => base
            .child(play(
                group(size)
                    .child(layer(&GIFT_BOX, size, body))
                    .child(layer(&GIFT_BAND, size, accent))
                    .child(play(
                        group(size).child(layer(&GIFT_LID, size, body)).child(layer(&GIFT_BOW, size, accent)),
                        LID,
                        (8.0, 7.8),
                        motion,
                    )),
                SHIVER,
                (8.0, 15.0),
                motion,
            ))
            .child(play(layer(&GIFT_SPARKS, size, accent), SPARKS, (8.0, 3.0), motion)),
    }
}
