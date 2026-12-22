//! The achievements page: the rank on top, a tab per branch, the branch's tree on a canvas to
//! drag and zoom, and the chosen achievement on the right (below in a narrow window).

mod detail;
mod header;
mod node;
mod search;
pub mod toast;
mod tree;

use opencode_feature_achievements::{Branch, Record, Search};
use opencode_ui::palette::Pal;
use rune::{Color, El, TextStyle, col, el, row};

use super::{ACHIEVEMENTS, Chosen, State, store};
use crate::App;

const TITLE: TextStyle = TextStyle::new(16.0, 600.0).lh(22.0).tracking(-0.1);
const STRONG: TextStyle = TextStyle::new(13.0, 530.0).lh(18.0).tracking(-0.04);
const BODY: TextStyle = TextStyle::new(13.0, 440.0).lh(19.0).tracking(-0.04);
const SMALL: TextStyle = TextStyle::new(12.0, 440.0).lh(16.0);

/// Under this width the detail goes below the tree.
const WIDE: f32 = 760.0;
const DETAIL_W: f32 = 300.0;
const DETAIL_H: f32 = 220.0;

/// The colour of `branch` on the page's background.
fn tint(p: &Pal, branch: Branch) -> Color {
    let (light, dark) = branch.color();
    Color::srgb(if p.dark { dark } else { light })
}

fn rule(p: &Pal) -> El {
    el().fill(p.border_muted).a11y_hidden()
}

pub fn page(s: &App, p: &Pal, panel: [f32; 2]) -> El {
    let st = s.kernel.slots.get(&ACHIEVEMENTS);
    match &st.sample {
        Some(record) => draw(s, p, st, record, panel),
        None => store::read(|record| draw(s, p, st, record, panel)),
    }
}

fn draw(s: &App, p: &Pal, st: &State, record: &Record, panel: [f32; 2]) -> El {
    let w = if panel[0] > 0.0 { panel[0] } else { 1080.0 };
    let h = if panel[1] > 0.0 { panel[1] } else { 720.0 };
    let wide = w >= WIDE;
    let (at, found) = match st.chosen {
        Chosen::Latest => (record.latest(st.branch).unwrap_or_else(|| tree::first(st.branch)), false),
        Chosen::Node(at) => (at, false),
        Chosen::Found(at) => (at, true),
    };

    let top = header::HEIGHT + header::TABS_H;
    let pane = if wide { [w - DETAIL_W, h - top] } else { [w, h - top - DETAIL_H] };
    let canvas = match &st.search {
        Search::Idle => tree::canvas(p, st, record, at, [pane[0].max(120.0), pane[1].max(120.0)]),
        Search::Active { query, highlighted } => search::list(p, record, query, *highlighted),
    };
    let detail = detail::panel(p, record, at, found, wide);
    let body = if wide {
        row()
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .child(canvas)
            .child(rule(p).w(0.5).h_full())
            .child(col().key("achievements-detail").w(DETAIL_W).h_full().min_h(0.0).child(detail))
    } else {
        col()
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .child(canvas)
            .child(rule(p).w_full().h(0.5))
            .child(col().key("achievements-detail").w_full().h(DETAIL_H).child(detail))
    };
    col()
        .w_full()
        .h_full()
        .min_h(0.0)
        .child(header::header(s, p, st, record, w))
        .child(header::tabs(p, st, record, w))
        .child(rule(p).w_full().h(0.5))
        .child(body)
}
