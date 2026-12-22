//! The fork's side tabs: the open tabs, grouped by project, kept through official's Sidebar.

use serde_json::json;

use super::*;

#[test]
fn the_sidebar_defaults_to_the_open_tabs_by_project() {
    for nav in [NavigationSettings::default(), NavigationSettings::from_json(&json!({ "mode": "tabs" }))] {
        assert_eq!(nav.mode, NavMode::Tabs);
        assert_eq!(nav.sidebar_sort, SidebarSort::Manual);
        assert_eq!(nav.manual_group_by, ManualGroupBy::Project);
    }
}

#[test]
fn saved_side_tabs_stay_the_open_tabs() {
    let nav = NavigationSettings::from_json(&json!({ "mode": "tabs", "tabPosition": "side" }));
    assert_eq!((nav.mode, nav.sidebar_sort), (NavMode::Sessions, SidebarSort::Manual));
}

#[test]
fn a_list_saved_before_the_sort_stays_a_list() {
    let nav = NavigationSettings::from_json(&json!({ "mode": "sessions" }));
    assert_eq!(nav.sidebar_sort, SidebarSort::Recent);
}

#[test]
fn what_is_saved_comes_back() {
    let nav = NavigationSettings {
        mode: NavMode::Sessions,
        sidebar_sort: SidebarSort::Recent,
        manual_group_by: ManualGroupBy::None,
        ..Default::default()
    };
    assert_eq!(NavigationSettings::from_json(&nav.to_json()), nav);
}
