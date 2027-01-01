use super::*;

#[test]
fn only_a_hint_too_long_for_the_field_goes_round() {
    assert_eq!(turn(ROOM, ROOM), None);
    assert_eq!(turn(260.0, 236.0), Some(10.0));
}
