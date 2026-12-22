//! Achievements page (Cengokill's fork, no counterpart in the official app): a tree per branch,
//! each achievement opening the next ones. `opencode-feature-achievements` holds the catalogue
//! and counts; here are the page, what the app reports to it, and the toast an achievement earns.

// `deny`, not `forbid`: the story registration (`story.rs`) emits a linker section under `allow(unsafe_code)`.
#![deny(unsafe_code)]

pub mod announce;
pub mod beacon;
pub mod events;
mod glance;
pub mod report;
pub mod store;
#[cfg(not(target_arch = "wasm32"))]
mod story;
pub mod view;

use opencode_feature_achievements::{Branch, Record, Search, Signal, icons};
use opencode_kernel::{CommandEntry, Feature, KernelBuilder, Slot};
use rune::{Icon, TextEdit, Tx};
use rune_kit::ZoomPan;

use crate::{App, Route};

/// The page's glyph in the sidebar, the titlebar and on Home.
pub static TROPHY: &Icon = &icons::TROPHY;

/// The achievement the panel details.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Chosen {
    /// Follows the latest one earned.
    #[default]
    Latest,
    /// Picked in the tree, or gone to from elsewhere.
    Node(usize),
    /// Picked among search results, which names it even when the tree does not yet.
    Found(usize),
}

/// One window's page.
#[derive(Default)]
pub struct State {
    pub branch: Branch,
    pub chosen: Chosen,
    pub search: Search,
    /// What the search field holds.
    pub field: TextEdit,
    pub canvas: ZoomPan,
    /// A story's record, shown in place of the saved one.
    pub sample: Option<Record>,
}

impl State {
    /// Turns to `branch`, whose tree starts where it was made to, on achievement `selected`.
    fn show(&mut self, branch: Branch, chosen: Chosen) {
        if self.branch != branch {
            self.canvas = ZoomPan::default();
        }
        self.branch = branch;
        self.chosen = chosen;
    }
}

pub(crate) static ACHIEVEMENTS: Slot<State> = Slot::new();
/// The sidebar button's state (`beacon`).
pub(crate) static BEACON: Slot<beacon::Beacon> = Slot::new();

/// Opens the page, or goes back to the tab it was opened from when it already shows.
pub fn toggle(s: &mut App, tx: &mut Tx) {
    if *s.route != Route::Achievements || s.settings_open() {
        return open(s, tx);
    }
    if let Some(uid) = s.gestures.home_return_tab.take()
        && s.tabs.iter().any(|tab| tab.uid() == uid && s.tab_visible(tab))
    {
        s.select_tab(&uid, tx);
        return;
    }
    s.go_home(tx);
}

pub fn open(s: &mut App, tx: &mut Tx) {
    s.close_settings();
    if let Some(cur) = s.current_tab() {
        *s.gestures.home_return_tab = Some(cur);
    }
    *s.route = Route::Achievements;
    beacon::send(s, beacon::Event::Opened, tx);
    report::signal(s, Signal::Did("curieux"));
    if !rune::Tracked::untracked(&s.running).is_empty() {
        report::signal(s, Signal::Did("touriste"));
    }
    tx.instant();
}

/// Shows achievement `at` on the page.
pub fn reveal(s: &mut App, at: usize, tx: &mut Tx) {
    if *s.route != Route::Achievements || s.settings_open() {
        open(s, tx);
    }
    if let Some(a) = opencode_feature_achievements::all().get(at) {
        let st = s.kernel.slots.get_mut(&ACHIEVEMENTS);
        st.show(a.branch, Chosen::Node(at));
    }
}

pub struct AchievementsFeature;

impl Feature<App> for AchievementsFeature {
    fn id(&self) -> &'static str {
        "feature.achievements"
    }

    fn register(&self, builder: &mut KernelBuilder<App>) {
        builder.register_slot(&ACHIEVEMENTS);
        builder.register_slot(&BEACON);
        builder.register_slot(&glance::GLANCE);
        builder.add_command(
            CommandEntry::<App>::from_key(
                "achievements.open",
                opencode_i18n::key!("rune.achievements.title"),
                crate::commands::order::ACHIEVEMENTS,
                toggle,
            )
            .section("view"),
        );
        builder.schedule(crate::tick::stage::REACT_STATUS, "achievements.poll", glance::poll);
    }
}
