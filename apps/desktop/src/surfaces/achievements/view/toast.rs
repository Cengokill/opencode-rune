//! The toast of an achievement just earned, in its branch's colour: the badge bursts into pixels,
//! a light crosses the card and its edge glows. Every move is a one-shot [`Sequence`] on the
//! renderer's clock: the toast rebuilds nothing while it plays, and Reduce Motion lands on the
//! last pose. The close button, the press and the time it shows are the toast's own
//! (`opencode_ui::toast`).

use std::f32::consts::FRAC_PI_2;

use opencode_feature_achievements::all;
use opencode_i18n::{I18N, t};
use opencode_ui::palette::Pal;
use rune::{Beat, Color, Easing, El, Icon, Sequence, Shadow, ShadowBeat, ShadowSequence, TextStyle, col, el, icon, row, text};

use super::{BODY, node, tint};
use crate::achievements::announce::{Earned, Moment, Style};

const OVER: TextStyle = TextStyle::new(12.0, 600.0).lh(16.0);
const NAME: TextStyle = TextStyle::new(15.0, 600.0).lh(20.0).tracking(-0.1);

const BADGE: f32 = 52.0;
/// The discreet card's own sizes.
const QUIET_BADGE: f32 = 24.0;
const QUIET_NAME: TextStyle = TextStyle::new(13.0, 530.0).lh(18.0);
const QUIET_OVER: TextStyle = TextStyle::new(12.0, 600.0).lh(16.0);
const PAD: f32 = 14.0;
/// One pixel of the burst; the frames' own are 52 / 14 points.
const PIXEL: f32 = 4.0;
const RADIUS: f32 = 10.0;

const OUT: Easing = Easing::cubic(0.16, 1.0, 0.3, 1.0);

const fn at(t: f64) -> Beat {
    Beat::new(t).easing(OUT)
}

/// The badge drops in, overshoots and settles.
const POP: &[Beat] = &[
    at(0.0).opacity(0.0).scale(0.2).rotate(-0.5),
    at(0.22).scale(1.22).rotate(0.1),
    at(0.38).scale(0.94).rotate(-0.04),
    at(0.54),
];
/// White over the badge as it lands.
const FLASH: &[Beat] = &[at(0.0).opacity(0.0), at(0.2).scale(1.22), at(0.75).opacity(0.0)];
/// The badge's own frame, thrown outward.
const RING: &[Beat] = &[at(0.0).opacity(0.0).scale(0.7), at(0.06).opacity(0.75).scale(0.9), at(0.85).opacity(0.0).scale(2.5)];
/// The band of light's way across the card.
const SHEEN: &[Beat] = &[Beat::new(0.0).translate(-160.0, 0.0), Beat::new(1.0).translate(440.0, 0.0)];
const WORDS: &[Beat] = &[at(0.0).opacity(0.0).translate(14.0, 0.0), at(0.45)];
const GLOW: &[ShadowBeat] = &[
    ShadowBeat::new(0.0).blur(0.0).alpha(0.0),
    ShadowBeat::new(0.3).blur(56.0).spread(4.0),
    ShadowBeat::new(1.8).blur(26.0).alpha(0.5),
];

/// When the badge lands: everything it sets off starts here.
const LANDS: f64 = 0.28;

/// A pixel of the burst, thrown `x`, `y` points from the badge's middle and falling as it fades.
const fn thrown(x: f32, y: f32) -> [Beat; 4] {
    [
        Beat::new(0.0).opacity(0.0).scale(0.5),
        at(0.04).translate(x * 0.2, y * 0.2),
        at(0.5).translate(x, y),
        Beat::new(1.05).opacity(0.0).scale(0.3).translate(x * 1.08, y + 22.0),
    ]
}

static BURST: [[Beat; 4]; 14] = [
    thrown(0.0, -54.0),
    thrown(26.0, -46.0),
    thrown(50.0, -30.0),
    thrown(62.0, -4.0),
    thrown(46.0, 24.0),
    thrown(22.0, 40.0),
    thrown(-4.0, 46.0),
    thrown(-26.0, 36.0),
    thrown(-44.0, 16.0),
    thrown(-52.0, -10.0),
    thrown(-40.0, -34.0),
    thrown(-18.0, -42.0),
    thrown(36.0, -62.0),
    thrown(-30.0, -60.0),
];

/// Confetti over the whole card when a branch is complete: where each starts, then how it falls.
const fn dropped(sway: f32, fall: f32) -> [Beat; 4] {
    [
        Beat::new(0.0).opacity(0.0),
        at(0.25).translate(sway * 0.5, -34.0).rotate(1.0),
        Beat::new(1.1).translate(sway, fall * 0.45).rotate(2.6),
        Beat::new(2.0).opacity(0.0).translate(sway * 0.4, fall).rotate(4.4),
    ]
}

static CONFETTI: [(f32, [Beat; 4]); 12] = [
    (18.0, dropped(-16.0, 70.0)),
    (44.0, dropped(12.0, 92.0)),
    (72.0, dropped(-10.0, 80.0)),
    (98.0, dropped(18.0, 64.0)),
    (126.0, dropped(-14.0, 96.0)),
    (152.0, dropped(10.0, 76.0)),
    (180.0, dropped(-18.0, 88.0)),
    (206.0, dropped(14.0, 68.0)),
    (232.0, dropped(-12.0, 94.0)),
    (258.0, dropped(16.0, 78.0)),
    (284.0, dropped(-16.0, 84.0)),
    (304.0, dropped(8.0, 72.0)),
];

fn play(e: El, beats: &'static [Beat], delay: f64) -> El {
    e.sequence(Sequence::new(beats).delay(delay))
}

/// Over the whole of the card, taking no press.
fn cover() -> El {
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).a11y_hidden()
}

/// What the card shows for `earned`; `title` and `about` are the toast's words.
pub fn card(p: &Pal, earned: Earned, title: &str, about: Option<&str>) -> El {
    if earned.style == Style::Quiet {
        return quiet(p, earned, title);
    }
    let a = &all()[earned.at];
    let tone = tint(p, a.branch);
    let (over, name, about) = match earned.moment {
        Moment::One => (title.to_owned(), I18N.text(a.name).to_owned(), I18N.text(a.how)),
        Moment::Last => (t!("rune.achievements.branchDone", branch = I18N.text(a.branch.name())), I18N.text(a.name).to_owned(), I18N.text(a.how)),
        Moment::Several => (String::new(), title.to_owned(), about.unwrap_or_default()),
    };
    let glyph = if earned.moment == Moment::Several { crate::achievements::TROPHY } else { a.icon };
    let points = a.grade.points();
    let worth = (earned.moment != Moment::Several && points > 0).then(|| text(format!("+{points}")).font(OVER).color(tone));

    let words = col()
        .key("achievement-toast-words")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(2.0)
        // The close button's room, on the first line.
        .child(row().pr(24.0).gap(6.0).children((!over.is_empty()).then(|| text(over).font(OVER).color(tone).wrap().shrink())).children(worth))
        .child(text(name).font(NAME).color(p.text).wrap().pr(24.0))
        .child(text(about.to_owned()).font(BODY).color(p.muted).wrap());

    let mut card = el()
        .key("achievement-toast")
        .w_full()
        .child(ground(p, tone))
        .child(sheen(p))
        .child(
            row()
                .w_full()
                .gap(PAD)
                .padding(PAD)
                .center_y()
                .child(badge(p, a.grade.frame(), glyph, tone, earned.moment))
                .child(play(words, WORDS, 0.2)),
        );
    if earned.moment == Moment::Last {
        card = card.children(CONFETTI.iter().enumerate().map(|(i, (x, beats))| {
            play(el().size(PIXEL, PIXEL * 1.5).fill(ink(p, tone, i)), beats, LANDS + 0.05 * (i % 4) as f64).absolute(*x, 4.0).a11y_hidden()
        }));
    }
    card
}

/// The card's own surface: the branch's colour fading from the badge over the toast's, its edge
/// and the glow around it.
fn ground(p: &Pal, tone: Color) -> El {
    cover()
        .radius(RADIUS)
        .fill(p.layer1)
        .linear_gradient(FRAC_PI_2, [(0.0, tone.alpha(0.24)), (0.75, tone.alpha(0.03))])
        .border(1.0, tone.alpha(0.5))
        .box_shadow(Shadow { blur: 26.0, color: tone.alpha(if p.dark { 0.6 } else { 0.45 }), ..Shadow::default() })
        .shadow_sequence(ShadowSequence::new(GLOW).delay(LANDS))
}

fn sheen(p: &Pal) -> El {
    let light = Color::WHITE.alpha(if p.dark { 0.16 } else { 0.7 });
    let clear = light.alpha(0.0);
    let band = el()
        .absolute(0.0, -60.0)
        .size(70.0, 260.0)
        .rotate(0.35)
        .linear_gradient(FRAC_PI_2, [(0.0, clear), (0.5, light), (1.0, clear)]);
    cover().clip_rounded(RADIUS).child(play(band, SHEEN, LANDS + 0.1))
}

fn badge(p: &Pal, frame: &'static Icon, glyph: &'static Icon, tone: Color, moment: Moment) -> El {
    let layer = |color: Color| icon(frame, BADGE).color(color).absolute(0.0, 0.0);
    let mut stage = el().key("achievement-toast-badge").size(BADGE, BADGE).a11y_hidden().child(play(layer(tone), RING, LANDS));
    if moment == Moment::Last {
        stage = stage.child(play(layer(tone), RING, LANDS + 0.22)).child(play(layer(tone), RING, LANDS + 0.44));
    }
    let middle = (BADGE - PIXEL) / 2.0;
    stage
        .children(BURST.iter().enumerate().map(|(i, beats)| {
            play(el().size(PIXEL, PIXEL).fill(ink(p, tone, i)).absolute(middle, middle), beats, LANDS)
        }))
        .child(play(node::badge(frame, glyph, BADGE, tone, p.bg_base).absolute(0.0, 0.0), POP, 0.1))
        .child(play(layer(Color::WHITE), FLASH, 0.1))
}

/// The colour of pixel `i`: the branch's, a lighter and a deeper one.
fn ink(p: &Pal, tone: Color, i: usize) -> Color {
    match i % 3 {
        0 => tone,
        1 => tone.mix(Color::WHITE, 0.55),
        _ => tone.mix(p.text, 0.25),
    }
}

/// The discreet display: one line in a small card, its badge and edge in the branch's colour, and
/// none of the full toast's burst, light or glow. `title` is the toast's own first line.
fn quiet(p: &Pal, earned: Earned, title: &str) -> El {
    let a = &all()[earned.at];
    let tone = tint(p, a.branch);
    let several = earned.moment == Moment::Several;
    let name = if several { title.to_owned() } else { I18N.text(a.name).to_owned() };
    let glyph = if several { crate::achievements::TROPHY } else { a.icon };
    let frame = a.grade.frame();
    let points = a.grade.points();
    let worth = (!several && points > 0).then(|| text(format!("+{points}")).font(QUIET_OVER).color(tone));
    row()
        .key("achievement-toast-quiet")
        .w_full()
        .gap(8.0)
        .px(10.0)
        .py(6.0)
        .center_y()
        .radius(RADIUS)
        .fill(p.layer1)
        .border(1.0, tone.alpha(0.35))
        .child(node::badge(frame, glyph, QUIET_BADGE, tone, p.bg_base))
        .child(text(name).font(QUIET_NAME).color(p.text).truncate().grow(1.0).shrink().min_w(0.0).pr(20.0))
        .children(worth)
}
