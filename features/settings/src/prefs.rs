//! The choices Desktop's settings model keeps (`settings/model.tsx`) beyond a switch: each a
//! closed set saved by its name, read back as Desktop's default when missing or unknown.

/// A closed choice saved by name.
pub trait Choice: Copy + PartialEq + Default + 'static {
    const ALL: &'static [Self];
    fn name(self) -> &'static str;
    /// What Settings' select shows, in the current language.
    fn label(self) -> &'static str;

    fn parse(name: Option<&str>) -> Self {
        Self::ALL.iter().copied().find(|c| Some(c.name()) == name).unwrap_or_default()
    }
}

/// Defines a closed settings choice enum implementing [`Choice`] and [`Default`].
#[macro_export]
macro_rules! choice {
    ($(#[$doc:meta])* $ty:ident { $($(#[$vdoc:meta])* $v:ident => $name:literal, $label:literal),+ $(,)? } default $d:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $ty {
            $($(#[$vdoc])* $v,)+
        }

        impl Default for $ty {
            fn default() -> Self { $ty::$d }
        }

        impl $crate::prefs::Choice for $ty {
            const ALL: &'static [Self] = &[$($ty::$v),+];
            fn name(self) -> &'static str { match self { $($ty::$v => $name),+ } }
            fn label(self) -> &'static str { match self { $($ty::$v => opencode_i18n::t!($label)),+ } }
        }
    };
}
pub use crate::choice;

/// Defines a closed settings enum with inherent `ALL`, `name`, `label`, and `parse`.
macro_rules! named_enum {
    (@count) => { 0usize };
    (@count $head:ident $($tail:ident)*) => { 1usize + $crate::prefs::named_enum!(@count $($tail)*) };
    (@base $(#[$doc:meta])* $ty:ident { $($(#[$vdoc:meta])* $v:ident => $name:literal, $label:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $ty {
            $($(#[$vdoc])* $v,)+
        }

        impl $ty {
            pub const ALL: [Self; $crate::prefs::named_enum!(@count $($v)+)] = [$(Self::$v),+];
            pub fn name(self) -> &'static str { match self { $(Self::$v => $name),+ } }
            pub fn label(self) -> &'static str { match self { $(Self::$v => opencode_i18n::t!($label)),+ } }
        }
    };
    ($(#[$doc:meta])* $ty:ident { $($body:tt)+ } default $d:ident) => {
        $crate::prefs::named_enum!(@base $(#[$doc])* $ty { $($body)+ });
        impl Default for $ty {
            fn default() -> Self { Self::$d }
        }
        impl $ty {
            pub fn parse(v: Option<&str>) -> Self {
                Self::ALL.into_iter().find(|c| Some(c.name()) == v).unwrap_or_default()
            }
        }
    };
    ($(#[$doc:meta])* $ty:ident { $($body:tt)+ } default_str $d:ident) => {
        $crate::prefs::named_enum!(@base $(#[$doc])* $ty { $($body)+ });
        impl Default for $ty {
            fn default() -> Self { Self::$d }
        }
        impl $ty {
            /// Parses a saved name, falling back to the default variant when unknown.
            pub fn parse(name: &str) -> Self {
                Self::ALL.into_iter().find(|c| c.name() == name).unwrap_or_default()
            }
        }
    };
    ($(#[$doc:meta])* $ty:ident { $($body:tt)+ } optional) => {
        $crate::prefs::named_enum!(@base $(#[$doc])* $ty { $($body)+ });
        impl $ty {
            pub fn parse(v: &str) -> Option<Self> {
                Self::ALL.into_iter().find(|c| c.name() == v)
            }
        }
    };
    ($(#[$doc:meta])* $ty:ident { $($body:tt)+ } no_parse) => {
        $crate::prefs::named_enum!(@base $(#[$doc])* $ty { $($body)+ });
    };
}
pub(crate) use named_enum;

choice! {
    /// Where Ctrl+N and New session start a draft (`workspaces.startIn`): the project on screen
    /// (or the last one looked at), or the server's default directory (`GET /api/location`).
    StartIn { Project => "project", "rune.settings.newSession.startIn.project", Directory => "directory", "rune.settings.newSession.startIn.directory" } default Project
}

choice! {
    /// Which checkout of the current project a new draft uses (`workspaces.worktree`).
    Worktree { Default => "default", "rune.settings.newSession.worktree.default", New => "new", "rune.settings.newSession.worktree.new", LastUsed => "last-used", "rune.settings.newSession.worktree.lastUsed" } default Default
}

impl Worktree {
    /// The setting this replaced (`workspaces.defaultDestination`): only an explicit New
    /// worktree carries over, since Last used was written for everyone as the old default.
    pub fn migrate(old: Option<&str>) -> Worktree {
        match old {
            Some("new") => Worktree::New,
            _ => Worktree::Default,
        }
    }
}

choice! {
    /// What Enter does while the agent works (`general.followUpBehavior`); the alternate chord does
    /// the other.
    FollowUp { Queue => "queue", "settings.general.row.followUpBehavior.queue", Steer => "steer", "settings.general.row.followUpBehavior.steer" } default Steer
}

/// The key that moves a question dock on, or submits it on the last question
/// (`general.questionSubmitKey`, anomalyco/opencode#66169); the other Enter selects an answer or
/// starts a new line in the typed one. Saved by its chord, which Settings shows as its label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum QuestionSubmitKey {
    #[default]
    Enter,
    ModEnter,
}

impl QuestionSubmitKey {
    pub const ALL: [QuestionSubmitKey; 2] = [QuestionSubmitKey::Enter, QuestionSubmitKey::ModEnter];

    /// The saved name, which is the key's chord too.
    pub fn name(self) -> &'static str {
        match self {
            QuestionSubmitKey::Enter => "enter",
            QuestionSubmitKey::ModEnter => "mod+enter",
        }
    }

    /// Desktop's default when missing or unknown.
    pub fn parse(name: Option<&str>) -> Self {
        Self::ALL.into_iter().find(|c| Some(c.name()) == name).unwrap_or_default()
    }

    /// The Enter that does the other thing, as the row's description names it
    /// (`settings/general/general.tsx:153-155`).
    pub fn other(self) -> &'static str {
        match self {
            QuestionSubmitKey::Enter => "shift+enter",
            QuestionSubmitKey::ModEnter => "enter",
        }
    }
}

choice! {
    /// The timeline's column (`general.timelineWidth`).
    TimelineWidth { Focused => "focused", "settings.timeline.row.width.focused", Comfortable => "comfortable", "settings.timeline.row.width.comfortable", Wide => "wide", "settings.timeline.row.width.wide" } default Comfortable
}

impl TimelineWidth {
    pub fn width(self) -> opencode_ui::style::Width {
        match self {
            TimelineWidth::Focused => opencode_ui::style::Width::Focused,
            TimelineWidth::Comfortable => opencode_ui::style::Width::Comfortable,
            TimelineWidth::Wide => opencode_ui::style::Width::Wide,
        }
    }
}

/// What a click on a file link in a reply does (Rune's own `fileLinks`; official always opens
/// the viewer): open it in the side panel, or reveal it in the system file manager, worded as
/// the location card's reveal (`fileManagerApp(os).actionLabel`). Never its default app
/// (`features/files/src/links.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FileLinks {
    #[default]
    SidePanel,
    FileManager,
}

impl Choice for FileLinks {
    const ALL: &'static [Self] = &[FileLinks::SidePanel, FileLinks::FileManager];

    fn name(self) -> &'static str {
        match self {
            FileLinks::SidePanel => "side-panel",
            FileLinks::FileManager => "file-manager",
        }
    }

    fn label(self) -> &'static str {
        match self {
            FileLinks::SidePanel => opencode_i18n::t!("rune.settings.timeline.row.fileLinks.sidePanel"),
            FileLinks::FileManager if cfg!(target_os = "macos") => opencode_i18n::t!("session.header.reveal.finder"),
            FileLinks::FileManager if cfg!(windows) => opencode_i18n::t!("session.header.reveal.fileExplorer"),
            FileLinks::FileManager => opencode_i18n::t!("session.header.reveal.containingFolder"),
        }
    }
}

choice! {
    /// Where running subagents and shells show over the composer (`general.backgroundActivity`).
    BackgroundActivity { Off => "off", "settings.timeline.row.backgroundActivity.off", Left => "left", "settings.timeline.row.backgroundActivity.left", Center => "center", "settings.timeline.row.backgroundActivity.center", Right => "right", "settings.timeline.row.backgroundActivity.right" } default Left
}

choice! {
    /// How side tabs list sessions (`general.sidebarOrganize`, `settings/model.tsx:141`): one
    /// list of tabs, Customize's grouped, sorted and filtered sections, Recent's pinned and recent
    /// sessions in place of tabs, or Consolidated's navigation prototype (pinned sessions & groups,
    /// and Tabs or List). `Projects` is retired (#64727) and omitted from [`Organize::options`];
    /// keeping the variant preserves a saved `"projects"` value until the user picks a new option
    /// (its label, never offered, is Home's `home.projects`: official dropped the old one)
    /// while [`Organize::effective`] resolves it to Consolidated (local/dev) or Customize.
    Organize { List => "list", "settings.experimental.sidebarOrganize.list", Projects => "projects", "home.projects", Customize => "customize", "settings.experimental.sidebarOrganize.customize", Recent => "recent", "settings.experimental.sidebarOrganize.recent", Consolidated => "consolidated", "settings.experimental.sidebarOrganize.consolidated" } default List
}

impl Organize {
    /// What Settings offers (`sidebarOrganizeOptions`, `settings/model.tsx`): Recent and
    /// Consolidated only in local and dev desktop builds (`recentSessionsAvailable`). A PR
    /// build (channel `pr-<n>`) offers what a dev build does: it is an internal build of a
    /// change on its way to `dev`, and it has to be able to show what that change does there.
    /// Official has no such channel. This is Settings' own copy of the channel
    /// (`SettingsConfig`); the updater and the app's folders read theirs and are not asked here.
    pub fn options() -> &'static [Organize] {
        let channel = crate::build_channel();
        if !cfg!(target_arch = "wasm32") && (matches!(channel, "local" | "dev") || channel.starts_with("pr-")) {
            &[Organize::List, Organize::Customize, Organize::Recent, Organize::Consolidated]
        } else {
            &[Organize::List, Organize::Customize]
        }
    }

    /// The effective mode (`resolveSidebarOrganize`, `settings/model.tsx`): retired `Projects`
    /// resolves to Consolidated where offered and Customize elsewhere; any other unsupported value
    /// falls back to One list while keeping the stored value intact on disk.
    pub fn effective(self) -> Organize {
        if self == Organize::Projects {
            return if Organize::options().contains(&Organize::Consolidated) {
                Organize::Consolidated
            } else {
                Organize::Customize
            };
        }
        if Organize::options().contains(&self) { self } else { Organize::default() }
    }
}

choice! {
    /// The navigation prototype's layout (`appearance.navigation`, Settings › Preferences ›
    /// Navigation, #64668): keep active sessions as tabs, or see every session in one list.
    Navigation { Tabs => "tabs", "settings.general.row.navigation.tabs", List => "list", "settings.general.row.navigation.list" } default Tabs
}

choice! {
    /// How Consolidated's open tabs are grouped (`appearance.tabGrouping`, Settings > Preferences >
    /// Group tabs, anomalyco/opencode#66350): not at all, by their project, or by their server.
    TabGrouping { None => "none", "settings.general.row.tabGrouping.none", Project => "project", "settings.general.row.tabGrouping.project", Server => "server", "settings.general.row.tabGrouping.server" } default None
}

/// The composer-integrated New question UI is available in every build
/// (`settings/model.tsx`, `opencode#68047`).
pub fn question_composer_available() -> bool {
    true
}

impl crate::Settings {
    /// Experimental › New question UI (`general.questionComposer`, `opencode#68047`): offered in
    /// every build, defaulting to `default` when unset.
    pub fn question_composer_with_default(&self, default: bool) -> bool {
        self.question_composer.unwrap_or(default)
    }

    /// Experimental › New question UI (`general.questionComposer`, `opencode#68047`): on by default
    /// in every build.
    pub fn question_composer(&self) -> bool {
        self.question_composer_with_default(true)
    }

    /// Appearance › Smooth timeline (`smoothTimelineV2`): on by default unless turned off.
    pub fn smooth_timeline(&self) -> bool {
        self.smooth_timeline.unwrap_or(true)
    }

    /// Effective smooth timeline state for a window on `settled_software`: honors any explicit
    /// `smoothTimelineV2` user preference (`Some(true)` / `Some(false)`), adapts unset defaults to
    /// `false` on settled software renderers, and keeps `true` on hardware GPUs and pending
    /// handover frames. Never mutates or persists `self.smooth_timeline`.
    pub fn effective_smooth_timeline(&self, settled_software: bool) -> bool {
        self.smooth_timeline.unwrap_or(!settled_software)
    }

    /// Experimental › High-readability timeline: calibrated contrast, prose measure, and tuned typography.
    pub fn readability(&self) -> bool {
        self.readability.unwrap_or(false)
    }

    /// Experimental › Styled menus (`styledMenus`, macOS): draw themed `menu-v2` popups in-window
    /// instead of native AppKit `NSMenu`s (on by default on macOS; `false` opts out).
    pub fn styled_menus(&self) -> bool {
        self.styled_menus.unwrap_or(true)
    }

    /// Experimental › Snooze tabs: a tab's menu offers Snooze (off by default).
    pub fn snooze_tabs(&self) -> bool {
        self.snooze_tabs.unwrap_or(false)
    }

    /// Experimental › New Code Mode timeline (`general.newCodeModeTimeline`, `opencode#67515`):
    /// flatten Code Mode scripts into native timeline rows even when `full_codemode` is on (on by
    /// default unless turned off).
    pub fn new_code_mode_timeline(&self) -> bool {
        self.new_code_mode_timeline.unwrap_or(true)
    }

    /// Experimental › Media in the timeline (`general.transcriptMedia`, `opencode#68464`):
    /// show images, video, and audio a reply names in inline code (off by default).
    pub fn transcript_media(&self) -> bool {
        self.transcript_media.unwrap_or(false)
    }

    /// Experimental › Model favorites (`general.modelPresets`, `opencode#69456`): composer preset
    /// menu replacing the model dialog on wider screens (off by default).
    pub fn model_presets(&self) -> bool {
        self.model_presets.unwrap_or(false)
    }

    /// Experimental › Model favorites in one list (`modelPresetsList`, Rune's own): the preset
    /// menu without its Favorites and All views. On by default while the design is tried; it
    /// shows only with Model favorites on.
    pub fn model_presets_list(&self) -> bool {
        self.model_presets_list.unwrap_or(true)
    }

    /// Experimental › Model roles (`general.modelRoles`, `opencode#69420`): dedicated Settings ›
    /// Roles page for subagent and background task models (off by default).
    pub fn model_roles(&self) -> bool {
        self.model_roles.unwrap_or(false)
    }

    /// Experimental › Timeline icon tiles (`timelineTiles`): unified 22 pt whisper-outline tiles
    /// and corner status pips for standalone subagent, script, shell, and notice rows (off by default).
    pub fn timeline_tiles(&self) -> bool {
        self.timeline_tiles.unwrap_or(false)
    }
}

/// Desktop's sound effects (`shell/notifications/sound.ts`), by id and label key.
pub const SOUNDS: &[(&str, opencode_i18n::Key)] = &[
    ("alert-01", opencode_i18n::key!("sound.option.alert01")), ("alert-02", opencode_i18n::key!("sound.option.alert02")), ("alert-03", opencode_i18n::key!("sound.option.alert03")), ("alert-04", opencode_i18n::key!("sound.option.alert04")), ("alert-05", opencode_i18n::key!("sound.option.alert05")),
    ("alert-06", opencode_i18n::key!("sound.option.alert06")), ("alert-07", opencode_i18n::key!("sound.option.alert07")), ("alert-08", opencode_i18n::key!("sound.option.alert08")), ("alert-09", opencode_i18n::key!("sound.option.alert09")), ("alert-10", opencode_i18n::key!("sound.option.alert10")),
    ("bip-bop-01", opencode_i18n::key!("sound.option.bipbop01")), ("bip-bop-02", opencode_i18n::key!("sound.option.bipbop02")), ("bip-bop-03", opencode_i18n::key!("sound.option.bipbop03")), ("bip-bop-04", opencode_i18n::key!("sound.option.bipbop04")), ("bip-bop-05", opencode_i18n::key!("sound.option.bipbop05")),
    ("bip-bop-06", opencode_i18n::key!("sound.option.bipbop06")), ("bip-bop-07", opencode_i18n::key!("sound.option.bipbop07")), ("bip-bop-08", opencode_i18n::key!("sound.option.bipbop08")), ("bip-bop-09", opencode_i18n::key!("sound.option.bipbop09")), ("bip-bop-10", opencode_i18n::key!("sound.option.bipbop10")),
    ("staplebops-01", opencode_i18n::key!("sound.option.staplebops01")), ("staplebops-02", opencode_i18n::key!("sound.option.staplebops02")), ("staplebops-03", opencode_i18n::key!("sound.option.staplebops03")), ("staplebops-04", opencode_i18n::key!("sound.option.staplebops04")),
    ("staplebops-05", opencode_i18n::key!("sound.option.staplebops05")), ("staplebops-06", opencode_i18n::key!("sound.option.staplebops06")), ("staplebops-07", opencode_i18n::key!("sound.option.staplebops07")),
    ("nope-01", opencode_i18n::key!("sound.option.nope01")), ("nope-02", opencode_i18n::key!("sound.option.nope02")), ("nope-03", opencode_i18n::key!("sound.option.nope03")), ("nope-04", opencode_i18n::key!("sound.option.nope04")), ("nope-05", opencode_i18n::key!("sound.option.nope05")), ("nope-06", opencode_i18n::key!("sound.option.nope06")),
    ("nope-07", opencode_i18n::key!("sound.option.nope07")), ("nope-08", opencode_i18n::key!("sound.option.nope08")), ("nope-09", opencode_i18n::key!("sound.option.nope09")), ("nope-10", opencode_i18n::key!("sound.option.nope10")), ("nope-11", opencode_i18n::key!("sound.option.nope11")), ("nope-12", opencode_i18n::key!("sound.option.nope12")),
    ("yup-01", opencode_i18n::key!("sound.option.yup01")), ("yup-02", opencode_i18n::key!("sound.option.yup02")), ("yup-03", opencode_i18n::key!("sound.option.yup03")), ("yup-04", opencode_i18n::key!("sound.option.yup04")), ("yup-05", opencode_i18n::key!("sound.option.yup05")), ("yup-06", opencode_i18n::key!("sound.option.yup06")),
    // The achievements' own (`scripts/achievement-sounds.mjs`).
    ("success-01", opencode_i18n::key!("rune.sound.cristal")), ("success-02", opencode_i18n::key!("rune.sound.etincelle")), ("success-03", opencode_i18n::key!("rune.sound.arcade")), ("success-04", opencode_i18n::key!("rune.sound.harpe")), ("success-05", opencode_i18n::key!("rune.sound.quete")), ("success-06", opencode_i18n::key!("rune.sound.taverne")),
    ("finale-01", opencode_i18n::key!("rune.sound.fanfare")), ("finale-02", opencode_i18n::key!("rune.sound.apotheose")), ("finale-03", opencode_i18n::key!("rune.sound.record")), ("finale-04", opencode_i18n::key!("rune.sound.carillon")),
];

/// What each event plays (`sounds`): a sound id, or `None` for none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sounds {
    pub agent: Option<String>,
    pub permissions: Option<String>,
    pub questions: Option<String>,
    pub errors: Option<String>,
    /// An achievement earned (Cengokill's fork).
    pub achievement: Option<String>,
    /// The last achievement of a branch earned (Cengokill's fork).
    pub finale: Option<String>,
    /// Interface sounds: the wordmark's.
    pub interface: bool,
    /// Volume of the achievements' sounds, 0 to 100 percent (Cengokill's fork).
    pub achievement_volume: u8,
    /// How an earned achievement shows (Cengokill's fork).
    pub achievement_display: AchievementDisplay,
}

/// The achievements' sound volume by default, in percent.
pub const ACHIEVEMENT_VOLUME: u8 = 25;
/// The achievements' volume in the discreet display, whatever the slider says.
pub const DISCREET_VOLUME: u8 = 10;

choice! {
    /// How an achievement just earned shows: the full toast and a highlighted sidebar button, or a
    /// small quiet toast (Cengokill's fork).
    AchievementDisplay { Normal => "normal", "rune.settings.achievementDisplay.normal", Discreet => "discreet", "rune.settings.achievementDisplay.discreet" } default Normal
}

/// The sound of one event, in [`Sounds`].
pub type SoundOf = fn(&mut Sounds) -> &mut Option<String>;

/// Each event with a sound of its own, by its name in the settings file.
const SOUND_EVENTS: [(&str, SoundOf); 6] = [
    ("agent", |s| &mut s.agent),
    ("permissions", |s| &mut s.permissions),
    ("questions", |s| &mut s.questions),
    ("errors", |s| &mut s.errors),
    ("achievement", |s| &mut s.achievement),
    ("finale", |s| &mut s.finale),
];

impl Default for Sounds {
    fn default() -> Self {
        let on = |id: &str| Some(id.to_owned());
        Sounds {
            agent: on("staplebops-01"),
            permissions: on("staplebops-02"),
            questions: on("staplebops-05"),
            errors: on("nope-03"),
            achievement: on("success-06"),
            finale: on("finale-01"),
            interface: true,
            achievement_volume: ACHIEVEMENT_VOLUME,
            achievement_display: AchievementDisplay::Normal,
        }
    }
}

impl Sounds {
    /// The volume an achievement's sound plays at: the slider's, or the discreet display's own.
    pub fn achievement_percent(&self) -> u8 {
        match self.achievement_display {
            AchievementDisplay::Normal => self.achievement_volume,
            AchievementDisplay::Discreet => DISCREET_VOLUME,
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        let (mut now, mut usual) = (self.clone(), Sounds::default());
        let mut json = serde_json::Map::new();
        for (event, of) in SOUND_EVENTS {
            let (now, usual) = (of(&mut now).take(), of(&mut usual).take());
            json.insert(format!("{event}Enabled"), now.is_some().into());
            json.insert(event.to_owned(), now.or(usual).unwrap_or_default().into());
        }
        json.insert("interfaceEnabled".to_owned(), self.interface.into());
        json.insert("achievementVolume".to_owned(), self.achievement_volume.into());
        json.insert("achievementDisplay".to_owned(), self.achievement_display.name().into());
        json.into()
    }

    /// Desktop's shape: each event's `<kind>Enabled` and its sound id.
    pub fn from_json(v: &serde_json::Value) -> Sounds {
        let mut sounds = Sounds {
            interface: v["interfaceEnabled"].as_bool().unwrap_or(true),
            achievement_volume: v["achievementVolume"].as_u64().map_or(ACHIEVEMENT_VOLUME, |n| n.min(100) as u8),
            achievement_display: AchievementDisplay::parse(v["achievementDisplay"].as_str()),
            ..Sounds::default()
        };
        for (event, of) in SOUND_EVENTS {
            let sound = of(&mut sounds);
            if v[format!("{event}Enabled")].as_bool() == Some(false) {
                *sound = None;
            } else if let Some(id) = v[event].as_str().filter(|id| SOUNDS.iter().any(|(s, _)| s == id)) {
                *sound = Some(id.to_owned());
            }
        }
        sounds
    }

    /// Whether the person gave an event another sound than its usual one; turning one off is not.
    pub fn personal(&self) -> bool {
        let (mut now, mut usual) = (self.clone(), Sounds::default());
        SOUND_EVENTS.iter().any(|(_, of)| of(&mut now).is_some() && of(&mut now) != of(&mut usual))
    }
}

choice! {
    /// Where a narrow window keeps its titlebar and view switcher (`general.mobileTitlebarPosition`).
    TitlebarPosition { Top => "top", "settings.general.row.mobileTitlebarBottom.title", Bottom => "bottom", "settings.general.row.mobileTitlebarBottom.title" } default Top
}

pub fn set_show_agent(host: &mut dyn crate::SettingsHost, on: bool) {
    crate::change_settings(host, |s| s.show_agent = on);
}

/// Rune's own, beside the three timeline widths: the column's width in points as the slider in a conversation
/// sets it (over the preset while it is set), whether a table wider than the column widens it, and whether
/// a running turn shows its live speed, and (issue #11) whether a thin status bar under the composer shows
/// the agent, the model and the context used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidthExtra {
    pub custom: Option<f32>,
    pub auto_tables: bool,
    pub live_speed: bool,
    pub status_bar: bool,
}

impl Default for WidthExtra {
    fn default() -> Self {
        Self { custom: None, auto_tables: true, live_speed: true, status_bar: false }
    }
}

impl WidthExtra {
    pub fn to_json(self) -> serde_json::Value {
        serde_json::json!({ "width": self.custom, "autoTables": self.auto_tables, "liveSpeed": self.live_speed, "statusBar": self.status_bar })
    }

    pub fn from_json(v: &serde_json::Value) -> Self {
        Self { custom: v["width"].as_f64().map(|w| w as f32).filter(|w| w.is_finite() && *w > 0.0), auto_tables: v["autoTables"].as_bool().unwrap_or(true), live_speed: v["liveSpeed"].as_bool().unwrap_or(true), status_bar: v["statusBar"].as_bool().unwrap_or(false) }
    }
}

pub fn set_fold_user(host: &mut dyn crate::SettingsHost, on: bool) {
    crate::change_settings(host, |s| s.fold_user = on);
}

pub fn set_liquid_glass(host: &mut dyn crate::SettingsHost, on: bool) {
    crate::change_settings(host, |s| s.liquid_glass = on);
}
