use super::*;

#[test]
fn glass_row_cap_includes_the_rounder_inset() {
    crate::style::set_glass(true);
    assert_eq!(menu_max_h(2.0), 2.0 * menu_look().inset + 2.0 * MENU.row_h);
    crate::style::set_glass(false);
    assert_eq!(menu_max_h(2.0), 2.0 * MENU.inset + 2.0 * MENU.row_h);
}
