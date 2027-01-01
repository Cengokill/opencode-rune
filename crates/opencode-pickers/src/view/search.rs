//! The searchable agent menu's field (`crate::agent_menu`): it keeps the focus while the arrows
//! light the rows below it.

use opencode_ui::palette::Pal;
use opencode_ui::popover::{self as pop, LIST};
use rune::{Easing, El, Key, KeyEvent, LoopSpec, Tx, col, el, row, text};

use crate::{Kind, PickerHost, Pickers, menu};

pub(super) const WIDTH: f32 = 280.0;

/// Cengokill's fork: a hint too long for the field goes round in it instead of being cut off.
/// Its speed (pt a second), the room between two turns, and the rest before the first one.
const SPEED: f32 = 30.0;
const GAP: f32 = 40.0;
const REST: f64 = 1.5;
/// What the field leaves the hint: the row's insets, the glass and its gap, and the row's end.
const ROOM: f32 = WIDTH - 2.0 * LIST.inset - 24.0 - 6.0 - 2.0;

/// Seconds a turn takes for a hint `wide` points; none while it fits.
fn turn(wide: f32, room: f32) -> Option<f64> {
    (wide > room).then(|| f64::from((wide + GAP) / SPEED))
}

/// Whether the open menu has a field.
pub(super) fn searchable(pk: &Pickers) -> bool {
    matches!(pk.menu, menu::State::Menu { query: Some(_), .. })
}

fn keys(s: &dyn super::picker_ops::PickerOps) -> Vec<String> {
    s.picker_items().iter().map(|i| i.key.clone()).collect()
}

fn typed<S: PickerHost>(s: &mut S, _: &mut Tx) {
    let text = s.pickers().search.text.clone();
    let _ = menu::step(&mut s.pickers_mut().menu, menu::Event::Query { text: &text, items: &[] });
    let items = keys(s);
    let _ = menu::step(&mut s.pickers_mut().menu, menu::Event::Query { text: &text, items: &items });
}

fn on_key<S: PickerHost>(s: &mut S, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.pickers().search.is_composing() {
        return false;
    }
    match ev.key {
        Key::Escape => s.close_picker_with(menu::CloseReason::Escape, tx),
        Key::Tab => s.close_picker_with(menu::CloseReason::Tab, tx),
        _ => {
            let Some(by) = pop::nav_step_tx(ev, false, tx) else { return false };
            let items = keys(s);
            let effect = menu::step(&mut s.pickers_mut().menu, menu::Event::Step { step: by, items: &items });
            s.apply_menu_effect(effect, tx);
        }
    }
    tx.instant();
    true
}

/// Enter picks the lit row only: a typed query lights its first result, and a menu opened with
/// the mouse lights none, so Enter there changes nothing.
fn submit<S: PickerHost>(s: &mut S, tx: &mut Tx) {
    if let Some(key) = s.picker_active() {
        s.choose_picker_tx(&key, tx);
    }
}

/// The field, when the open menu is searchable.
pub(super) fn field<S: PickerHost>(s: &S, p: &Pal) -> Option<El> {
    let pk = s.pickers();
    if pk.open() != Some(Kind::Agent) || !searchable(pk) {
        return None;
    }
    let hint = opencode_i18n::t!("rune.agentMenu.search");
    let mut field = pop::search_field(p, menu::SEARCH_KEY, &pk.search, hint)
        .on_edit(|s: &mut S| &mut s.pickers_mut().search)
        .on_input_change(typed::<S>)
        .on_input_key(on_key::<S>)
        .on_submit(submit::<S>);
    // Under reduced motion the field's own hint stays, faded at its end.
    let period = (pk.search.text.is_empty() && !opencode_ui::odometer::reduced_motion())
        .then(|| turn(rune::text::measure(hint, &[], opencode_ui::style::UI, None).0, ROOM))
        .flatten();
    if let Some(period) = period {
        field = going_round(p, field.placeholder("", p.faint), hint, period);
    }
    // The field is made to sit in a row: the row gives it its height, padding and divider.
    Some(pop::search_row(p, "picker-menu-search-row", field, Vec::new()))
}

/// `field` with `hint` going round behind it: two copies, slid by one turn and back again unseen.
/// The field stays on top so its caret is not covered by the hint.
fn going_round(p: &Pal, field: El, hint: &str, period: f64) -> El {
    let spec = LoopSpec::slide(period, [0.0, 0.0], [-0.5, 0.0]).easing(Easing::LINEAR).fps(30.0);
    let copy = || text(hint.to_owned()).font(opencode_ui::style::UI).color(p.faint);
    let strip = row().absolute(0.0, 0.0).h_full().center_y().gap(GAP).pr(GAP).looping(LoopSpec { delay: REST, ..spec }).child(copy()).child(copy());
    let window = el().key("hint-round").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).clip_rounded(0.0).clip_fade_x_linear(0.0, 12.0).inert().a11y_hidden().child(strip);
    row().key("search-hint").grow(1.0).shrink().min_w(0.0).h_full().center_y().child(window).child(field)
}

pub(super) fn none(p: &Pal) -> El {
    col()
        .key("picker-menu-none")
        .w_full()
        .px(opencode_ui::popup::menu_look().pad_l)
        .py(8.0)
        .child(el().child(text(opencode_i18n::t!("rune.agentMenu.none")).font(opencode_ui::style::UI).color(p.muted)))
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
