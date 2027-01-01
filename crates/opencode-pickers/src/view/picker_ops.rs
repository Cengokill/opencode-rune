//! What the drawn menu asks of its host, without the host's type.

use std::rc::Rc;

use opencode_ui::palette::Pal;
use opencode_ui::popover::{self as pop, Opt};
use rune::{El, Tx};
use rune_knobs::Knobs;
use super::super::{Kind, PickerHost, PickerItems, Pickers};
use super::search;

pub(super) trait PickerOps {
    fn pickers(&self) -> &Pickers;
    fn knobs(&self) -> &Knobs;
    fn picker_active(&self) -> Option<String>;
    fn picker_current(&self, kind: Kind) -> String;
    fn picker_anchor(&self, kind: Kind) -> std::borrow::Cow<'static, str>;
    fn picker_items(&self) -> PickerItems;
    fn project_lead(&self, p: &Pal, key: &str, label: &str) -> Option<El>;
    fn surface(&self, p: &Pal, kind: Kind) -> El;
    fn search_field(&self, p: &Pal) -> Option<El>;
    fn option(&self, p: &Pal, opt: Opt, key: Rc<str>) -> El;
}

const _: Option<&dyn PickerOps> = None;

impl<S: PickerHost> PickerOps for S {
    fn pickers(&self) -> &Pickers { <S as PickerHost>::pickers(self) }
    fn knobs(&self) -> &Knobs { <S as PickerHost>::knobs(self) }
    fn picker_active(&self) -> Option<String> { <S as PickerHost>::picker_active(self) }
    fn picker_current(&self, kind: Kind) -> String { <S as PickerHost>::picker_current(self, kind) }
    fn picker_anchor(&self, kind: Kind) -> std::borrow::Cow<'static, str> { <S as PickerHost>::picker_anchor(self, kind) }
    fn picker_items(&self) -> PickerItems { <S as PickerHost>::picker_items(self) }
    fn project_lead(&self, p: &Pal, key: &str, label: &str) -> Option<El> { self.picker_project_lead(p, key, label) }
    fn surface(&self, p: &Pal, kind: Kind) -> El {
        let surface = opencode_ui::popup::menu_surface::<S>(p, &["picker-", kind.key()].concat(), kind.choose_label());
        // A searchable menu's keys go through its field, where a space is typed.
        if search::searchable(<S as PickerHost>::pickers(self)) {
            surface
        } else {
            surface.on_key(|s: &mut S, ev, tx| s.picker_key(ev, tx))
        }
    }
    fn search_field(&self, p: &Pal) -> Option<El> {
        search::field(self, p)
    }
    fn option(&self, p: &Pal, opt: Opt, key: Rc<str>) -> El {
        let hover_key = Rc::clone(&key);
        pop::option_tx(p, opencode_ui::popup::menu_look(), opt, move |s: &mut S, tx: &mut Tx| s.hover_picker_option(String::from(&*hover_key), tx), move |s: &mut S, tx: &mut Tx| s.choose_picker_tx(&key, tx))
    }
}
