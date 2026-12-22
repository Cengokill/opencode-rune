//! The rank reached with the way to the next one, and the branches' tabs.

use opencode_feature_achievements::{Branch, Record, all, icons, rank, tally};
use opencode_i18n::{I18N, t};
use opencode_ui::focus::FocusExt as _;
use opencode_ui::palette::Pal;
use rune::{El, Shape, Tx, canvas, col, icon, row, spacer, text};

use super::{SMALL, STRONG, TITLE, search, tint};
use crate::App;
use crate::achievements::{ACHIEVEMENTS, Chosen, State, TROPHY};

pub(super) const HEIGHT: f32 = 76.0;
pub(super) const TABS_H: f32 = 44.0;
/// Every tab shows its name from this width; under it only the chosen one does.
const NAMES: f32 = 1280.0;
/// The header's counts need this width.
const COUNTS: f32 = 760.0;

/// Segments of the bar to the next rank, with their width, height and gap.
const SEGMENTS: u32 = 24;
const SEGMENT: [f32; 2] = [8.0, 8.0];
const GAP: f32 = 2.0;

pub(super) fn header(s: &App, p: &Pal, st: &State, record: &Record, w: f32) -> El {
    let points = record.points();
    let (here, next) = rank(points);
    let aim = match next {
        Some(next) => t!("rune.achievements.next", points = next.from - points, rank = I18N.text(next.name)),
        None => t!("rune.achievements.top").to_owned(),
    };
    let lit = match next {
        Some(next) => (points - here.from) * SEGMENTS / (next.from - here.from).max(1),
        None => SEGMENTS,
    };
    let mut out = row()
        .key("achievements-header")
        .w_full()
        .h(HEIGHT)
        .px(16.0)
        .gap(12.0)
        .center_y()
        .window_drag()
        .child(crate::view::sidebar::collapsed_slot(s))
        .child(super::node::badge(&icons::FRAME_FEAT, TROPHY, 42.0, p.accent, p.bg_base))
        .child(
            col()
                .gap(4.0)
                .child(text(I18N.text(here.name)).font(TITLE).color(p.text).truncate())
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(bar(p, lit))
                        .child(text(aim.clone()).font(SMALL).color(p.muted).truncate()),
                )
                .role("group")
                .label(format!("{}, {aim}", I18N.text(here.name))),
        )
        .child(spacer())
        .child(search::field(p, st));
    if w >= COUNTS {
        out = out.child(
            col()
                .gap(4.0)
                .items_end()
                .child(text(t!("rune.achievements.points", points = points)).font(STRONG).color(p.text))
                .child(
                    text(t!("rune.achievements.count", earned = record.earned_count(), total = all().len()))
                        .font(SMALL)
                        .color(p.muted),
                ),
        );
    }
    out
}

/// A bar of square segments, the first `lit` of them full.
fn bar(p: &Pal, lit: u32) -> El {
    let shape = (0..SEGMENTS).fold(Shape::with_capacity(SEGMENTS as usize), |shape, i| {
        let x = i as f32 * (SEGMENT[0] + GAP);
        shape.rect([x, 0.0, SEGMENT[0], SEGMENT[1]], if i < lit { p.accent } else { p.layer3 })
    });
    canvas(shape).size(SEGMENTS as f32 * (SEGMENT[0] + GAP) - GAP, SEGMENT[1]).a11y_hidden()
}

pub(super) fn tabs(p: &Pal, st: &State, record: &Record, w: f32) -> El {
    row()
        .key("achievements-tabs")
        .role("tablist")
        .label(t!("rune.achievements.title"))
        .w_full()
        .h(TABS_H)
        .px(12.0)
        .gap(4.0)
        .center_y()
        .children(Branch::ALL.map(|branch| tab(p, record, branch, branch == st.branch, w >= NAMES)))
}

fn tab(p: &Pal, record: &Record, branch: Branch, on: bool, named: bool) -> El {
    let (have, want) = tally(record, branch);
    let name = I18N.text(branch.name());
    let count = format!("{have}/{want}");
    let mut out = row()
        .key(format!("achievements-tab-{branch:?}"))
        .role("tab")
        .a11y_selected(on)
        .label(format!("{name}, {count}"))
        .h(32.0)
        .px(10.0)
        .gap(7.0)
        .center_y()
        .radius(6.0)
        .hover(p.hover)
        .focus_inset(p)
        .child(icon(branch.icon(), 16.0).color(tint(p, branch)));
    if on {
        out = out.fill(p.layer2);
    }
    if on || named {
        out = out.child(text(name).font(STRONG).color(if on { p.text } else { p.muted }));
    } else {
        out = out.help(name);
    }
    if on {
        out = out.child(text(count).font(SMALL).color(p.muted));
    }
    out.on_press(move |s: &mut App, tx: &mut Tx| {
        search::leave(s, tx);
        let st = s.kernel.slots.get_mut(&ACHIEVEMENTS);
        if st.branch != branch {
            st.show(branch, Chosen::Latest);
        }
    })
}
