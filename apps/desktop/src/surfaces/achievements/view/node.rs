//! An achievement's badge: a pixel frame whose shape says its grade, with its icon inside.

use opencode_feature_achievements::{Node, Record, Seen, all};
use opencode_i18n::{I18N, t};
use opencode_ui::focus::FocusExt as _;
use opencode_ui::palette::Pal;
use rune::{Align, Color, El, Icon, col, el, icon, text};

use super::{SMALL, STRONG, tint};
use crate::App;
use crate::achievements::{ACHIEVEMENTS, Chosen};

/// The frames are 14 pixels wide, each drawn as 4 points.
pub(super) const SIZE: f32 = 56.0;
pub(super) const CELL: [f32; 2] = [166.0, 106.0];
const PIXEL: f32 = SIZE / 14.0;

/// `glyph` in `ink` in the middle of a badge of `size`.
fn middle(glyph: &'static Icon, size: f32, ink: Color) -> El {
    let inner = (size * 0.43).round();
    let pad = (size - inner) / 2.0;
    icon(glyph, inner).color(ink).absolute(pad, pad)
}

/// `glyph` in `frame`, filled with `fill`.
pub(super) fn badge(frame: &'static Icon, glyph: &'static Icon, size: f32, fill: Color, ink: Color) -> El {
    el()
        .size(size, size)
        .child(icon(frame, size).color(fill).absolute(0.0, 0.0))
        .child(middle(glyph, size, ink))
        .a11y_hidden()
}

/// `frame` as an outline of `edge` around `fill`, with nothing in it.
fn outline(frame: &'static Icon, size: f32, edge: Color, fill: Color) -> El {
    let rim = size / 14.0;
    el()
        .size(size, size)
        .child(icon(frame, size).color(edge).absolute(0.0, 0.0))
        .child(icon(frame, size - 2.0 * rim).color(fill).absolute(rim, rim))
        .a11y_hidden()
}

/// The badge of achievement `at`, as `seen` lets it show.
pub(super) fn art(p: &Pal, at: usize, seen: Seen, size: f32) -> El {
    let a = &all()[at];
    let tone = tint(p, a.branch);
    match seen {
        Seen::Earned => badge(a.grade.frame(), a.icon, size, tone, p.bg_base),
        Seen::Open => outline(a.grade.frame(), size, tone.mix(p.bg_base, 0.45), p.layer1).child(middle(a.icon, size, p.icon)),
        Seen::Glimpse | Seen::Fog | Seen::Secret => outline(a.grade.frame(), size, p.layer3, p.bg_base).child(
            col().absolute(0.0, 0.0).size(size, size).center().child(text("?").font(STRONG).color(p.faint)),
        ),
    }
}

/// `node` at its place in the tree.
pub(super) fn node(p: &Pal, record: &Record, node: &Node, on: bool) -> El {
    let a = &all()[node.at];
    let at = node.at;
    let (name, state, color) = match node.seen {
        Seen::Earned => (I18N.text(a.name), t!("rune.achievements.state.earned"), p.text),
        Seen::Open => (I18N.text(a.name), t!("rune.achievements.state.open"), p.muted),
        _ => (t!("rune.achievements.unknown"), t!("rune.achievements.state.locked"), p.faint),
    };
    let mut face = el().size(SIZE, SIZE).child(art(p, at, node.seen, SIZE));
    if on {
        // The chosen badge is ringed by one more row of pixels, in the text's colour.
        face = el()
            .size(SIZE, SIZE)
            .child(icon(a.grade.frame(), SIZE + 2.0 * PIXEL).color(p.text).absolute(-PIXEL, -PIXEL))
            .child(art(p, at, node.seen, SIZE).absolute(0.0, 0.0));
    }
    if let (Seen::Open, Some((have, want))) = (node.seen, record.progress(at))
        && have > 0
    {
        let full = SIZE - 2.0 * PIXEL;
        face = face.child(
            el()
                .absolute(PIXEL, SIZE - 2.0 * PIXEL)
                .size((full * have as f32 / want.max(1) as f32).min(full).max(PIXEL), PIXEL)
                .fill(tint(p, a.branch))
                .a11y_hidden(),
        );
    }
    col()
        .key(format!("achievement-{}", a.id))
        .role("button")
        .label(format!("{name}, {state}"))
        .a11y_selected(on)
        .absolute(node.column * CELL[0], node.row * CELL[1])
        .w(CELL[0])
        .h(CELL[1])
        .pt(8.0)
        .px(8.0)
        .gap(7.0)
        .items_center()
        .focus_inset(p)
        .child(face)
        .child(text(name).font(SMALL).color(color).align(Align::Center).wrap().max_lines(2))
        .on_press(move |s: &mut App| s.kernel.slots.get_mut(&ACHIEVEMENTS).chosen = Chosen::Node(at))
}
