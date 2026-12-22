//! The page's search: its field in the header, and the results standing in for the tree.

use opencode_feature_achievements::{Record, SearchEffect, SearchEvent, all, search, seen};
use opencode_i18n::{I18N, t};
use opencode_ui::focus::FocusExt as _;
use opencode_ui::palette::Pal;
use rune::{El, Key, KeyEvent, TextEdit, Tx, col, el, row, text};

use super::{BODY, SMALL, STRONG, detail, node, tint};
use crate::App;
use crate::achievements::{ACHIEVEMENTS, Chosen, State};

const FIELD_W: f32 = 320.0;
/// The field's row, above the branches' tabs.
pub(super) const ROW_H: f32 = 36.0;

/// What `query` finds, in the words of the app's language.
fn results(record: &Record, query: &str) -> Vec<usize> {
    search(record, query, |a| (I18N.text(a.name), I18N.text(a.how)))
}

/// The results for what the field holds now, against the record the page shows.
fn current(s: &App) -> Vec<usize> {
    let st = s.kernel.slots.get(&ACHIEVEMENTS);
    let query = st.field.text.as_str();
    match &st.sample {
        Some(record) => results(record, query),
        None => crate::achievements::store::read(|record| results(record, query)),
    }
}

fn run(s: &mut App, event: SearchEvent<'_>, tx: &mut Tx) {
    let st = s.kernel.slots.get_mut(&ACHIEVEMENTS);
    match st.search.step(event) {
        SearchEffect::None => {}
        SearchEffect::Show(at) => tx.scroll_into_view_in("achievements-results", key(at)),
        SearchEffect::Empty => empty(st),
        SearchEffect::Open(at) => {
            empty(st);
            if let Some(a) = all().get(at) {
                st.show(a.branch, Chosen::Node(at));
            }
        }
    }
}

fn empty(st: &mut State) {
    let focused = st.field.focused;
    st.field = TextEdit::new("");
    st.field.focused = focused;
}

/// Leaves the search, for a branch's tab.
pub(super) fn leave(s: &mut App, tx: &mut Tx) {
    run(s, SearchEvent::Clear, tx);
}

fn on_key(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let st = s.kernel.slots.get(&ACHIEVEMENTS);
    if st.field.is_composing() {
        return false;
    }
    if ev.key == Key::Escape {
        // An empty field leaves Escape to the window.
        if st.field.text.is_empty() {
            return false;
        }
        run(s, SearchEvent::Clear, tx);
        return true;
    }
    let Some(by) = opencode_ui::popover::nav_step_tx(ev, false, tx) else { return false };
    let found = current(s);
    run(s, SearchEvent::Move { by, results: &found }, tx);
    true
}

fn field(p: &Pal, st: &State) -> El {
    let placeholder = t!("rune.achievements.search.placeholder");
    let input = opencode_ui::dialog::compact_search_field(&st.field, p, "achievements-search", placeholder)
        .label(placeholder)
        .on_edit(|s: &mut App| &mut s.kernel.slots.get_mut(&ACHIEVEMENTS).field)
        .on_input_change(|s: &mut App, tx: &mut Tx| {
            let text = s.kernel.slots.get(&ACHIEVEMENTS).field.text.clone();
            run(s, SearchEvent::Typed(&text), tx);
        })
        .on_input_key(on_key)
        .on_submit(|s: &mut App, tx: &mut Tx| {
            let found = current(s);
            run(s, SearchEvent::Submit { results: &found }, tx);
        });
    let clear = (!st.field.text.is_empty()).then(|| {
        opencode_ui::dialog::compact_clear_button(p, "achievements-search-clear", &rune_theme_opencode::icons::CIRCLE_XMARK)
            .label(t!("rune.achievements.search.clear"))
            .focus_inset(p)
            .on_press(|s: &mut App, tx: &mut Tx| run(s, SearchEvent::Clear, tx))
    });
    row()
        .key("achievements-search-box")
        .role("search")
        .w(FIELD_W)
        .shrink()
        .min_w(0.0)
        .h(28.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .radius(6.0)
        .fill(p.layer2)
        .child(opencode_ui::dialog::compact_search_icon(p))
        .child(input)
        .children(clear)
}

pub(super) fn bar(p: &Pal, st: &State) -> El {
    row().key("achievements-search-row").w_full().h(ROW_H).px(12.0).center_y().child(field(p, st))
}

fn key(at: usize) -> String {
    format!("achievements-result-{}", all()[at].id)
}

/// The list for `query`, with `highlighted` lit.
pub(super) fn list(p: &Pal, record: &Record, query: &str, highlighted: usize) -> El {
    let found = results(record, query);
    let body = if found.is_empty() {
        col()
            .key("achievements-results-none")
            .w_full()
            .py(24.0)
            .items_center()
            .child(text(t!("rune.achievements.search.none")).font(BODY).color(p.muted).wrap())
    } else {
        col().w_full().gap(2.0).children(found.into_iter().enumerate().map(|(n, at)| entry(p, record, at, n == highlighted)))
    };
    let viewport = col().grow(1.0).shrink().min_w(0.0).min_h(0.0).h_full();
    let inner = col().w_full().px(12.0).py(12.0).child(body);
    session_view::scroller::scroller("achievements-results").build::<App>(p, viewport, inner)
}

fn entry(p: &Pal, record: &Record, at: usize, lit: bool) -> El {
    let a = &all()[at];
    let seen = seen(record, at);
    // Masked as on the tree until the one before it is earned.
    let (name, how) = if seen.named() {
        (I18N.text(a.name), I18N.text(a.how).to_owned())
    } else {
        (t!("rune.achievements.unknown"), detail::after(at))
    };
    let branch = I18N.text(a.branch.name());
    let mut out = row()
        .key(key(at))
        .role("button")
        .label(format!("{name}, {branch}"))
        .a11y_selected(lit)
        .w_full()
        .px(8.0)
        .py(6.0)
        .gap(10.0)
        .center_y()
        .radius(6.0)
        .hover(p.hover)
        .focus_inset(p)
        .child(node::art(p, at, seen, 28.0))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(text(name).font(STRONG).color(p.text).truncate())
                .child(text(how).font(SMALL).color(p.muted).wrap().max_lines(2)),
        )
        .child(el().child(text(branch).font(SMALL).color(tint(p, a.branch))))
        .on_press(move |s: &mut App, tx: &mut Tx| run(s, SearchEvent::Pick(at), tx));
    if lit {
        out = out.fill(p.hover);
    }
    out
}
