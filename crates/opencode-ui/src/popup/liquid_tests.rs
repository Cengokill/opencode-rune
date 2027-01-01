#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::popup::Item;

fn nested() -> Menu {
    Menu::new("group").item(Item::new("new", "New")).submenu("hide", "Hide", Menu::new("Hide").item(Item::new("hour", "1 h")))
}

fn sub_of(menu: &Menu) -> &Menu {
    menu.entries.iter().find_map(|e| match e { Entry::Sub(sub) => Some(&sub.menu), _ => None }).expect("a submenu")
}

#[test]
fn liquid_reaches_submenus() {
    crate::style::set_glass(true);
    let menu = nested().liquid();
    assert!(menu.wears_liquid() && sub_of(&menu).wears_liquid());
    assert_eq!(menu.base_look().radius(), 16.0);
    crate::style::set_glass(false);
}

#[test]
fn unmarked_menus_and_glass_off_stay_as_before() {
    crate::style::set_glass(true);
    assert!(!nested().wears_liquid());
    crate::style::set_glass(false);
    let menu = nested().liquid();
    assert!(!menu.wears_liquid() && !sub_of(&menu).wears_liquid());
    assert_eq!(menu.base_look().radius(), MENU.radius());
}
