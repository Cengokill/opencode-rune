#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

#[test]
fn glass_rounds_every_menu_look_and_keeps_its_own_padding() {
    crate::style::set_glass(true);
    let card = fit(crate::popup::CARD);
    assert_eq!((menu_look().radius(), card.radius(), card.pad_l), (16.0, 16.0, crate::popup::CARD.pad_l));
    crate::style::set_glass(false);
}

#[test]
fn glass_off_keeps_the_menus_as_before() {
    crate::style::set_glass(false);
    assert_eq!(menu_look().radius(), MENU.radius());
    assert_eq!(fit(crate::popup::SELECT).inset, crate::popup::SELECT.inset);
}
