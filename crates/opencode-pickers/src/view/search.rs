//! The searchable agent menu's field (`crate::agent_menu`): it keeps the focus while the arrows
//! light the rows below it.

use opencode_ui::palette::Pal;
use opencode_ui::popover::{self as pop, MENU};
use rune::{El, Key, KeyEvent, Tx, col, el, text};

use crate::{Kind, PickerHost, Pickers, menu};

pub(super) const WIDTH: f32 = 280.0;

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
    let field = pop::search_field(p, menu::SEARCH_KEY, &pk.search, opencode_i18n::t!("rune.agentMenu.search"))
        .on_edit(|s: &mut S| &mut s.pickers_mut().search)
        .on_input_change(typed::<S>)
        .on_input_key(on_key::<S>)
        .on_submit(submit::<S>);
    // The field is made to sit in a row: the row gives it its height, padding and divider.
    Some(pop::search_row(p, "picker-menu-search-row", field, Vec::new()))
}

pub(super) fn none(p: &Pal) -> El {
    col()
        .key("picker-menu-none")
        .w_full()
        .px(MENU.pad_l)
        .py(8.0)
        .child(el().child(text(opencode_i18n::t!("rune.agentMenu.none")).font(opencode_ui::style::UI).color(p.muted)))
}
