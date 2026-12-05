//! The review dialog: what an import would add, leave alone or replace.

use opencode_i18n::t;
use opencode_ui::palette::{Elevate as _, Pal, kit};
use opencode_ui::widgets::{BODY, DialogSize, Fit, button, dialog_window, sized_modal};
use rune::{Cx, El, TextStyle, Tx, col, el, icon, row, spacer, text};
use rune_kit::ButtonVariant;
use rune_theme_opencode::icons as ic;

use crate::App;

use super::plan::{Item, Kind};
use super::{Phase, SYNC};

const TITLE: TextStyle = TextStyle::new(15.0, 530.0).lh(20.0).tracking(-0.13);
const HEAD: TextStyle = TextStyle::new(12.0, 530.0).lh(16.0);
const ROW: TextStyle = TextStyle::new(13.0, 440.0).lh(18.0);

pub(super) fn view(s: &App, p: &Pal, cx: &Cx<App>) -> Vec<El> {
    match &s.kernel.slots.get(&SYNC).phase {
        Phase::Review(review) => review_card(s, p, cx, &review.items, review.unreadable.len()),
        Phase::Applying { done, total } => progress_card(s, p, cx, *done, *total),
        _ => vec![],
    }
}

fn shell(p: &Pal, key: &'static str, label: &str) -> El {
    col().key(key).role("dialog").label(label.to_owned()).radius(opencode_ui::style::r(8.0)).fill(p.layer1).elevate(p.overlay).clip_soft(0.0)
}

fn progress_card(s: &App, p: &Pal, cx: &Cx<App>, done: usize, total: usize) -> Vec<El> {
    let card = shell(p, "sync-progress", t!("rune.sync.review.title")).padding(16.0).gap(8.0).modal_tx(true, |_: &mut App, _: &mut Tx| {})
        .child(text(t!("rune.sync.applying")).font(TITLE).color(p.text))
        .child(text(t!("rune.sync.applying.count", done = done, total = total)).font(BODY).color(p.muted));
    sized_modal("sync-progress-dialog", p, DialogSize::Normal, Fit::Content, dialog_window(cx, *s.zoom), card)
}

fn review_card(s: &App, p: &Pal, cx: &Cx<App>, items: &[Item], unreadable: usize) -> Vec<El> {
    let k = kit(p);
    let chosen = items.iter().filter(|i| i.checked && i.kind != Kind::Same).count();
    let mut list = col().key("sync-list").w_full().gap(2.0);
    for (kind, title) in [(Kind::New, t!("rune.sync.review.new")), (Kind::Continued, t!("rune.sync.review.continued")), (Kind::Same, t!("rune.sync.review.same"))] {
        let group: Vec<&Item> = items.iter().filter(|i| i.kind == kind).collect();
        if group.is_empty() {
            continue;
        }
        list = list.child(text(format!("{title} ({})", group.len())).font(HEAD).color(p.muted).pt(8.0).pb(4.0));
        for item in group {
            list = list.child(item_row(p, item));
        }
    }
    if unreadable > 0 {
        list = list.child(text(t!("rune.sync.review.unreadable", count = unreadable)).font(HEAD).color(p.muted).pt(8.0));
    }
    let viewport = col().w_full().min_h(0.0).shrink().clip_soft(0.0);
    let scroll = session_view::scroller::scroller("sync-scroll").build::<App>(p, viewport, list);
    let cancel = button(t!("common.cancel"), ButtonVariant::Ghost).on_press_tx(|s: &mut App, _: &mut Tx| super::cancel(s)).build(k).key("sync-cancel");
    let go = button(t!("rune.sync.review.import", count = chosen), ButtonVariant::Submit)
        .on_press_tx(|s: &mut App, _: &mut Tx| super::confirm(s))
        .build(k)
        .key("sync-confirm")
        .autofocus();
    let card = shell(p, "sync-review", t!("rune.sync.review.title"))
        .padding(16.0)
        .gap(10.0)
        .modal_tx(true, |s: &mut App, _: &mut Tx| super::cancel(s))
        .child(text(t!("rune.sync.review.title")).font(TITLE).color(p.text))
        .child(scroll)
        .child(row().key("sync-footer").w_full().gap(8.0).child(spacer()).child(cancel).child(go));
    sized_modal("sync-review-dialog", p, DialogSize::Normal, Fit::Anchored, dialog_window(cx, *s.zoom), card)
}

fn item_row(p: &Pal, item: &Item) -> El {
    let id = item.id.clone();
    let same = item.kind == Kind::Same;
    let detail = match item.kind {
        Kind::New => t!("rune.sync.messages", count = item.in_file),
        Kind::Same => t!("rune.sync.messages", count = item.on_server),
        Kind::Continued => t!("rune.sync.messages.grew", from = item.on_server, to = item.in_file),
    };
    let mark = el().key("mark").size(16.0, 16.0).radius(opencode_ui::style::r(4.0)).border(1.0, p.border).fill(if item.checked { p.interactive } else { p.layer1 });
    let mark = if item.checked { mark.child(icon(&ic::CHECK, 12.0).color(p.layer1)) } else { mark };
    let r = row().key(format!("sync-{}", item.id)).role("checkbox").label(item.title.clone()).w_full().px(4.0).py(4.0).gap(8.0).center_y().radius(opencode_ui::style::r(6.0));
    let r = if same { r } else { r.hover(p.hover).on_press_tx(move |s: &mut App, _: &mut Tx| super::toggle(s, &id)) };
    r.child(if same { el().size(16.0, 16.0) } else { mark })
        .child(text(item.title.clone()).font(ROW).color(if same { p.muted } else { p.text }).truncate().grow(1.0).shrink().min_w(0.0))
        .child(text(detail).font(ROW).color(p.muted).single_line())
}
