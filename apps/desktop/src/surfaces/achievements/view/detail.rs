//! The chosen achievement: what it asks, how far along it is, and what it leads to.

use opencode_feature_achievements::{Record, Seen, all, parent, seen};
use opencode_i18n::date::{self, Style};
use opencode_i18n::{I18N, t};
use opencode_ui::focus::FocusExt as _;
use opencode_ui::palette::Pal;
use rune::{El, LocalTime, Tx, col, el, row, spacer, text};

use super::{BODY, SMALL, STRONG, TITLE, node, tint};
use crate::App;

pub(super) fn panel(p: &Pal, record: &Record, at: usize, found: bool, tall: bool) -> El {
    let viewport = col().w_full().grow(1.0).shrink().min_h(0.0);
    let inner = col().w_full().px(20.0).py(20.0).gap(16.0).child(card(p, record, at, found, tall));
    session_view::scroller::scroller("achievements-detail-scroll").build::<App>(p, viewport, inner)
}

/// `tall` puts the badge over the name; else it goes beside it. A search result is `found`: named
/// even when the tree does not name it yet.
fn card(p: &Pal, record: &Record, at: usize, found: bool, tall: bool) -> El {
    let a = &all()[at];
    let seen = seen(record, at);
    let known = seen.named() || found;
    let (name, how) = if known {
        (I18N.text(a.name), I18N.text(a.how).to_owned())
    } else {
        let before = parent(at).map_or(a.name, |up| all()[up].name);
        (t!("rune.achievements.unknown"), t!("rune.achievements.after", name = I18N.text(before)))
    };
    let state = match (seen, record.earned(at)) {
        // The exact moment, seconds included (Cengokill's fork).
        (_, Some(ms)) => {
            let at = LocalTime::at(ms);
            t!(
                "rune.achievements.earnedOn",
                date = date::format(Style::MonthDayYear, opencode_ui::style::moment(at)),
                time = format!("{:02}:{:02}:{:02}", at.hour, at.minute, at.second)
            )
        }
        (Seen::Open, None) => t!("rune.achievements.state.open").to_owned(),
        _ => t!("rune.achievements.state.locked").to_owned(),
    };
    let words = col()
        .gap(4.0)
        .child(text(name).font(TITLE).color(p.text).wrap())
        .child(text(state).font(SMALL).color(if seen == Seen::Earned { tint(p, a.branch) } else { p.muted }).wrap());
    let top = if tall {
        col().w_full().gap(14.0).child(node::art(p, at, seen, 84.0)).child(words.w_full())
    } else {
        row().w_full().gap(14.0).center_y().child(node::art(p, at, seen, 42.0)).child(words.grow(1.0).shrink().min_w(0.0))
    };
    let mut out = col()
        .key(format!("achievements-card-{}", a.id))
        .w_full()
        .gap(14.0)
        .child(top)
        .child(text(how).font(BODY).color(p.text).wrap());
    if let (Seen::Open, Some((have, want))) = (seen, record.progress(at)) {
        out = out.child(progress(p, have, want, tint(p, a.branch)));
    }
    out = out.child(
        col()
            .w_full()
            .gap(6.0)
            .child(fact(p, t!("rune.achievements.detail.grade"), I18N.text(a.grade.name()).to_owned()))
            .child(fact(p, t!("rune.achievements.detail.value"), t!("rune.achievements.points", points = a.grade.points())))
            .child(fact(p, t!("rune.achievements.detail.branch"), I18N.text(a.branch.name()).to_owned())),
    );
    let next: Vec<_> = if known {
        (0..all().len()).filter(|&c| parent(c) == Some(at) && !matches!(self::seen(record, c), Seen::Secret)).collect()
    } else {
        Vec::new()
    };
    if !next.is_empty() {
        out = out.child(
            col()
                .w_full()
                .gap(6.0)
                .child(text(t!("rune.achievements.detail.opens")).font(SMALL).color(p.muted))
                .children(next.into_iter().map(|c| follow(p, record, c))),
        );
    }
    out.child(text(t!("rune.achievements.private")).font(SMALL).color(p.faint).wrap())
}

fn progress(p: &Pal, have: u64, want: u64, tone: rune::Color) -> El {
    let part = (have as f32 / want.max(1) as f32).clamp(0.0, 1.0);
    col()
        .w_full()
        .gap(6.0)
        .child(fact(p, t!("rune.achievements.detail.progress"), format!("{} / {}", grouped(have), grouped(want))))
        .child(
            row()
                .w_full()
                .h(8.0)
                .fill(p.layer3)
                .a11y_hidden()
                .children((part > 0.0).then(|| el().h_full().grow(part).fill(tone)))
                .children((part < 1.0).then(|| el().h_full().grow(1.0 - part))),
        )
}

/// `n` in groups of three digits, apart by a narrow space that no line breaks at.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    out
}

fn fact(p: &Pal, what: &'static str, value: String) -> El {
    row()
        .w_full()
        .gap(12.0)
        .child(text(what).font(BODY).color(p.muted))
        .child(spacer())
        .child(text(value).font(STRONG).color(p.text))
}

/// A row that goes to achievement `at`.
fn follow(p: &Pal, record: &Record, at: usize) -> El {
    let a = &all()[at];
    let seen = seen(record, at);
    let name = if seen.named() { I18N.text(a.name) } else { t!("rune.achievements.unknown") };
    row()
        .key(format!("achievements-next-{}", a.id))
        .role("button")
        .label(name)
        .w_full()
        .px(6.0)
        .py(6.0)
        .gap(10.0)
        .center_y()
        .radius(6.0)
        .hover(p.hover)
        .focus_inset(p)
        .child(node::art(p, at, seen, 28.0))
        .child(text(name).font(STRONG).color(p.text).truncate())
        .on_press(move |s: &mut App, tx: &mut Tx| crate::achievements::reveal(s, at, tx))
}
