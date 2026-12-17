//! A branch's tree on its canvas: links, nodes, and what is still hidden.

use opencode_feature_achievements::{Branch, Layout, Record, Seen, all, hidden, layout};
use opencode_i18n::{I18N, t};
use opencode_ui::palette::{Pal, kit};
use rune::{Color, El, Icon, Shape, Tx, canvas as draw, col, el, row, text};
use rune_kit::{Canvas, ControlSize, IconButton, IconButtonVariant, ZoomPan};

use super::node::{CELL, SIZE, node};
use super::{SMALL, tint};
use crate::App;
use crate::achievements::{ACHIEVEMENTS, State};

const LINK: f32 = 4.0;
const DOTS: f32 = 20.0;
/// Where a badge's middle is under its cell's top.
const MIDDLE: f32 = 8.0 + SIZE / 2.0;
const PADDING: f32 = 28.0;
const STEP: f32 = 1.25;

/// The first achievement of `branch`.
pub(super) fn first(branch: Branch) -> usize {
    all().iter().position(|a| a.branch == branch).unwrap_or(0)
}

pub(super) fn canvas(p: &Pal, st: &State, record: &Record, chosen: usize, size: [f32; 2]) -> El {
    let tree = layout(record, st.branch);
    let content = [tree.columns * CELL[0], tree.rows * CELL[1]];
    let inner = el()
        .child(draw(links(p, &tree, tint(p, st.branch))).absolute(0.0, 0.0).size(content[0], content[1]).a11y_hidden())
        .children(tree.nodes.iter().map(|n| node(p, record, n, n.at == chosen)));
    let pane = Canvas::new(|s: &mut App| &mut s.kernel.slots.get_mut(&ACHIEVEMENTS).canvas, content, inner)
        .key("achievements-canvas")
        .label(t!("rune.achievements.tree", branch = I18N.text(st.branch.name())))
        .padding(PADDING)
        .min_scale(0.7)
        .max_scale(2.0)
        .build(&st.canvas, size);
    col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .min_h(0.0)
        .h_full()
        .clip_soft(0.0)
        .child(draw(dots(size, p.text.alpha(if p.dark { 0.07 } else { 0.09 }))).absolute(0.0, 0.0).size(size[0], size[1]).a11y_hidden())
        .child(pane)
        .children(count(p, record, st.branch).map(|chip| chip.absolute(14.0, size[1] - 40.0)))
        .child(zoom(p).absolute(size[0] - 110.0, size[1] - 44.0))
}

/// A grid of square dots behind the tree.
fn dots(size: [f32; 2], color: Color) -> Shape {
    let (columns, rows) = ((size[0] / DOTS) as usize, (size[1] / DOTS) as usize);
    let mut shape = Shape::with_capacity(columns * rows);
    for y in 0..rows {
        for x in 0..columns {
            shape = shape.rect([(x as f32 + 0.5) * DOTS, (y as f32 + 0.5) * DOTS, 2.0, 2.0], color);
        }
    }
    shape
}

/// How bright a link is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Glow {
    Off,
    /// Its start is earned.
    Half,
    /// Both ends are.
    Full,
}

impl Glow {
    fn of(from: Seen, to: Seen) -> Self {
        match (from, to) {
            (Seen::Earned, Seen::Earned) => Self::Full,
            (Seen::Earned, _) => Self::Half,
            _ => Self::Off,
        }
    }
}

/// Square-cornered links from each achievement to the next ones: lit once it is earned.
fn links(p: &Pal, tree: &Layout, tone: Color) -> Shape {
    let middle = |column: f32, row: f32| [(column + 0.5) * CELL[0], row * CELL[1] + MIDDLE];
    let mut shape = Shape::new();
    // The brightest links come last, over those they share a stem with.
    for (lit, color) in [(Glow::Off, p.layer3), (Glow::Half, tone.mix(p.bg_base, 0.4)), (Glow::Full, tone)] {
        for n in &tree.nodes {
            let Some(up) = n.up.map(|up| &tree.nodes[up]) else { continue };
            if Glow::of(up.seen, n.seen) != lit {
                continue;
            }
            let (from, to) = (middle(up.column, up.row), middle(n.column, n.row));
            let (start, end) = (from[0] + SIZE / 2.0, to[0] - SIZE / 2.0);
            let half = LINK / 2.0;
            if from[1] == to[1] {
                shape = shape.rect([start, from[1] - half, end - start, LINK], color);
                continue;
            }
            let turn = ((start + end) / 2.0).round();
            shape = shape
                .rect([start, from[1] - half, turn - start + half, LINK], color)
                .rect([turn - half, from[1].min(to[1]) - half, LINK, (to[1] - from[1]).abs() + LINK], color)
                .rect([turn - half, to[1] - half, end - turn + half, LINK], color);
        }
    }
    shape
}

/// How many achievements of the branch the tree does not show yet.
fn count(p: &Pal, record: &Record, branch: Branch) -> Option<El> {
    let words = match hidden(record, branch) {
        (0, 0) => return None,
        (0, secrets) => t!("rune.achievements.secretsOnly", secrets = secrets),
        (fog, 0) => t!("rune.achievements.fog", hidden = fog),
        (fog, secrets) => t!("rune.achievements.fogSecrets", hidden = fog, secrets = secrets),
    };
    Some(
        row()
            .key("achievements-hidden")
            .h(26.0)
            .px(10.0)
            .center_y()
            .radius(6.0)
            .fill(p.layer2)
            .child(text(words).font(SMALL).color(p.muted)),
    )
}

fn zoom(p: &Pal) -> El {
    row()
        .key("achievements-zoom")
        .px(2.0)
        .py(2.0)
        .radius(8.0)
        .fill(p.layer2)
        .child(button(p, "achievements-zoom-out", &rune_theme_opencode::icons::MINUS, t!("rune.achievements.zoomOut"), |z, tx| z.zoom_by(1.0 / STEP, tx)))
        .child(button(p, "achievements-fit", &opencode_feature_achievements::icons::SCAN, t!("rune.achievements.fit"), ZoomPan::fit))
        .child(button(p, "achievements-zoom-in", &rune_theme_opencode::icons::PLUS, t!("rune.achievements.zoomIn"), |z, tx| z.zoom_by(STEP, tx)))
}

fn button(p: &Pal, key: &'static str, glyph: &'static Icon, label: &'static str, run: fn(&mut ZoomPan, &mut Tx)) -> El {
    IconButton::new(glyph)
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Large)
        .label(label)
        .on_press(move |s: &mut App, tx: &mut Tx| run(&mut s.kernel.slots.get_mut(&ACHIEVEMENTS).canvas, tx))
        .build(&kit(p))
        .key(key)
        .help(label)
}
