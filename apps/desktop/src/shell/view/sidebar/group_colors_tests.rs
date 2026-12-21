#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::json;

use super::*;

#[test]
fn the_old_tab_groups_colours_carry_over() {
    let old = json!({ "mode": "project", "colors": { "project:abc": "pink", "project:C:\\code\\app": "gray", "server:local": "blue", "project:bad": "mauve" } });
    let colors = Colors::from_tab_groups(&old);
    assert_eq!(colors.of("abc", "C:\\code\\other"), Hue::Pink);
    // A group once keyed by its folder keeps its colour under the project's id.
    assert_eq!(colors.of("def", "C:\\code\\app"), Hue::Gray);
    assert_eq!(colors.to_json(), json!({ "C:\\code\\app": "gray", "abc": "pink" }));
    assert_eq!(Colors::from_json(&colors.to_json()), colors);
}

#[test]
fn a_new_project_keeps_one_colour_of_its_own() {
    let colors = Colors::default();
    let hue = colors.of("abc", "C:\\code\\app");
    assert_eq!(colors.of("abc", "D:\\moved"), hue);
    assert_ne!(hue, Hue::Gray);
}
