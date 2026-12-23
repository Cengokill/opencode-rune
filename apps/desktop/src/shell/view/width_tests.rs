//! A wide table holds the conversation-width slider at the table's width.

use super::*;

#[test]
fn a_table_holds_the_slider_at_its_width() {
    assert_eq!(table_floor(Some(900.0), 1200.0), Some(900.0));
    assert_eq!(table_floor(Some(1500.0), 1200.0), Some(1200.0));
    assert_eq!(table_floor(None, 1200.0), None);
}

#[test]
fn a_move_below_the_table_is_held_and_never_widens_the_chosen_width() {
    assert_eq!(drag_value(500.0, 1100.0, Some(900.0)), (900.0, true));
    assert_eq!(drag_value(500.0, 600.0, Some(900.0)), (600.0, true));
}

#[test]
fn a_move_above_the_table_or_without_one_is_free() {
    assert_eq!(drag_value(900.0, 600.0, Some(900.0)), (900.0, false));
    assert_eq!(drag_value(400.0, 600.0, None), (400.0, false));
}
