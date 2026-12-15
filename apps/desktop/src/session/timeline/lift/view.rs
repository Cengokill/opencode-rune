//! The lifted copy of a prompt, its drop zones, and its pop (`lift`).

use opencode_i18n::t;
use opencode_ui::palette::Pal;
use rune::{Beat, Color, Easing, El, Sequence, TextStyle, col, el, row, text};

use super::{Held, LIFT, Over, Popping, State};
use crate::App;

/// The copy's tremble: a few degrees either way, about 6 times a second, a touch larger than the bubble.
const TREMBLE: &[Beat] = &[
    Beat::new(0.0).rotate(-0.028).scale(1.045),
    Beat::new(0.085).rotate(0.028).scale(1.045),
    Beat::new(0.17).rotate(-0.028).scale(1.045),
];

/// The pop: the copy swells, then bursts down to nothing.
const POP: &[Beat] = &[Beat::new(0.0).scale(1.045), Beat::new(0.12).scale(1.2).easing(Easing::EASE_OUT), Beat::new(0.34).scale(0.15).opacity(0.0)];

/// A ring spreading from where the copy landed.
const RING: &[Beat] = &[Beat::new(0.0).scale(0.3).opacity(0.85), Beat::new(0.34).scale(2.8).opacity(0.0).easing(Easing::EASE_OUT)];

pub(super) fn overlay(s: &App, p: &Pal) -> Vec<El> {
    match s.kernel.slots.get(&LIFT) {
        State::Idle => Vec::new(),
        State::Held(h) => held(p, h),
        State::Popping(pp) => popping(p, pp),
    }
}

fn copy(p: &Pal, words: &str, size: [f32; 2], at: [f32; 2], grab: [f32; 2]) -> El {
    let (w, h) = (size[0].max(96.0), size[1].clamp(36.0, 140.0));
    col()
        .key("lift-copy")
        .inert()
        .pin(Some(at[0] - grab[0]), Some(at[1] - grab[1]), None, None)
        .w(w)
        .h(h)
        .px(12.0)
        .pt(8.0)
        .corners([10.0; 4])
        .fill(p.layer2)
        .clip_rounded(10.0)
        .shadow(8.0, 22.0, Color::BLACK.alpha(0.30))
        .box_shadow(Pal::ring_in(p.accent.alpha(0.55)))
        .child(text(words.to_owned()).font(opencode_ui::style::bubble_font(p.dark)).color(p.text).wrap_anywhere())
}

fn held(p: &Pal, h: &Held) -> Vec<El> {
    let mut out = vec![top_strip(p, h.over == Over::Top)];
    if let Some(r) = h.side {
        out.push(side_block(p, r, h.over == Over::Side));
    }
    out.push(copy(p, &h.text, h.size, h.at, h.grab).sequence(Sequence::new(TREMBLE).repeating()));
    out
}

fn popping(p: &Pal, pp: &Popping) -> Vec<El> {
    let burst = el()
        .key("lift-ring")
        .inert()
        .pin(Some(pp.at[0] - 20.0), Some(pp.at[1] - 20.0), None, None)
        .size(40.0, 40.0)
        .radius(20.0)
        .border(2.0, p.accent)
        .sequence(Sequence::new(RING));
    vec![copy(p, &pp.text, pp.size, pp.at, pp.grab).sequence(Sequence::new(POP)), burst]
}

/// The strip along the top of the window: forks what lands on it.
fn top_strip(p: &Pal, active: bool) -> El {
    let fill = if active { p.accent.alpha(0.24) } else { p.layer1.alpha(0.94) };
    let ring = Pal::ring_in(p.accent.alpha(if active { 0.9 } else { 0.4 }));
    let label = text(t!("rune.session.lift.top")).font(TextStyle::new(13.0, 530.0).lh(18.0)).color(if active { p.text } else { p.muted }).single_line();
    let pill = row().h(34.0).px(18.0).center().radius(17.0).fill(fill).box_shadow(ring).child(label);
    row().key("lift-top").inert().pin(Some(0.0), Some(10.0), Some(0.0), None).justify_center().child(pill)
}

/// The conversation's own folder in the side bar: the only place of the bar that forks.
fn side_block(p: &Pal, r: [f32; 4], active: bool) -> El {
    el().key("lift-side")
        .inert()
        .pin(Some(r[0] - 2.0), Some(r[1] - 2.0), None, None)
        .size(r[2] + 4.0, r[3] + 4.0)
        .radius(10.0)
        .fill(p.accent.alpha(if active { 0.16 } else { 0.05 }))
        .box_shadow(Pal::ring_in(p.accent.alpha(if active { 0.95 } else { 0.45 })))
        .child(
            row()
                .pin(Some(0.0), None, Some(0.0), Some(6.0))
                .justify_center()
                .child(text(t!("rune.session.lift.side")).font(TextStyle::new(11.0, 530.0).lh(14.0)).color(if active { p.text } else { p.muted }).single_line()),
        )
}
