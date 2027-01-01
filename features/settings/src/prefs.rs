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

impl crate::Settings {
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
    /// flatten Code Mode scripts into native timeline rows instead of flat `Execute` blocks (on by
    /// default unless turned off).
    pub fn new_code_mode_timeline(&self) -> bool {
        self.new_code_mode_timeline.unwrap_or(true)
    }

    /// Experimental › Media in the timeline (`general.transcriptMedia`, `opencode#68464`):
    /// show images, video, and audio a reply names in inline code (off by default).
    pub fn transcript_media(&self) -> bool {
        self.transcript_media.unwrap_or(false)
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

    /// Experimental › Sources (`sources`): show the pages a reply searched or read (off by default).
    pub fn sources(&self) -> bool {
        self.sources.unwrap_or(false)
    }

    /// Experimental › Find previews (`findPreviews`): hover the match count in Find to preview
    /// results before jumping (off by default).
    pub fn find_previews(&self) -> bool {
        self.find_previews.unwrap_or(false)
    }

    /// Experimental › Unified search (`unifiedSearch`): one Search dialog with type tabs. On by
    /// default in dev builds, off in stable and beta until it graduates.
    pub fn unified_search(&self) -> bool {
        self.unified_search.unwrap_or(!matches!(option_env!("OPENCODE_RUNE_BUILD_CHANNEL"), Some("stable" | "beta")))
    }

    /// Experimental › Project and model mentions affects discovery only. Saved pills always resolve.
    pub fn catalog_mentions(&self) -> bool {
        self.catalog_mentions.unwrap_or(!matches!(option_env!("OPENCODE_RUNE_BUILD_CHANNEL"), Some("stable" | "beta")))
    }

    /// Experimental › Home folder (`homeFolder`): Home pinned in the project picker and the default
    /// for new sessions. On by default in dev builds, off in stable and beta until it graduates.
    pub fn home_folder(&self) -> bool {
        self.home_folder.unwrap_or(!matches!(option_env!("OPENCODE_RUNE_BUILD_CHANNEL"), Some("stable" | "beta")))
    }

    /// Experimental › Full panel (`fullPanel`): the side panel fills the session row with a
    /// floating composer. On by default in dev builds, off in stable and beta until it graduates.
    pub fn full_panel(&self) -> bool {
        self.full_panel.unwrap_or(!matches!(option_env!("OPENCODE_RUNE_BUILD_CHANNEL"), Some("stable" | "beta")))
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
    /// Volume of each event's sound, 0 to 100 percent, in [`SOUND_EVENTS`] order
    /// (Cengokill's fork).
    pub volume: [u8; 6],
    /// How an earned achievement shows (Cengokill's fork).
    pub achievement_display: AchievementDisplay,
    /// Internal custom-sound ids (`custom:<event>`), in [`SOUND_EVENTS`] order.
    pub custom: [Option<String>; 6],
    /// Original file name of each custom sound, for display only; never a path.
    pub custom_name: [Option<String>; 6],
}

/// Maximum size of a custom sound file, in bytes (5 MiB).
pub const MAX_CUSTOM_SOUND_BYTES: u64 = 5 * 1024 * 1024;
/// Extensions accepted for a custom sound file.
pub const CUSTOM_SOUND_EXTENSIONS: &[&str] = &["wav", "mp3", "ogg", "flac", "m4a", "opus", "aac"];

/// Why a picked custom sound file was refused, before any setting changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomSoundError {
    Format,
    TooLarge,
    Unreadable,
    Undecodable,
}

/// The extension of `name` (without the dot), when the name is a bare file name with a
/// non-empty stem and an extension in [`CUSTOM_SOUND_EXTENSIONS`] (case-insensitive).
pub fn custom_sound_extension(name: &str) -> Option<&str> {
    if name.is_empty() || name.contains('/') || name.contains('\\') {
        return None;
    }
    let (stem, ext) = name.rsplit_once('.')?;
    if stem.is_empty() || ext.is_empty() {
        return None;
    }
    CUSTOM_SOUND_EXTENSIONS.iter().copied().find(|e| ext.eq_ignore_ascii_case(e))
}

/// Whether `name` is a bare file name with an accepted audio extension.
pub fn is_custom_file_name(name: &str) -> bool {
    custom_sound_extension(name).is_some()
}

/// Validates a picked file's name and known size before it is copied and decoded.
pub fn validate_custom_sound(name: &str, size: Option<u64>) -> Result<(), CustomSoundError> {
    if custom_sound_extension(name).is_none() {
        return Err(CustomSoundError::Format);
    }
    match size {
        None => Err(CustomSoundError::Unreadable),
        Some(n) if n > MAX_CUSTOM_SOUND_BYTES => Err(CustomSoundError::TooLarge),
        Some(_) => Ok(()),
    }
}

/// The achievements' sound volume by default, in percent.
pub const ACHIEVEMENT_VOLUME: u8 = 5;
/// The agent's alerts play at full volume by default.
const ALERT_VOLUME: u8 = 100;
/// [`Sounds::volume`] of a fresh install.
const USUAL_VOLUME: [u8; 6] = [ALERT_VOLUME, ALERT_VOLUME, ALERT_VOLUME, ALERT_VOLUME, ACHIEVEMENT_VOLUME, ACHIEVEMENT_VOLUME];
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
            volume: USUAL_VOLUME,
            achievement_display: AchievementDisplay::Normal,
            custom: [None, None, None, None, None, None],
            custom_name: [None, None, None, None, None, None],
        }
    }
}

impl Sounds {
    /// The index of `event` in [`SOUND_EVENTS`], if it is one of the six sound events.
    pub fn custom_index(event: &str) -> Option<usize> {
        SOUND_EVENTS.iter().position(|(name, _)| *name == event)
    }

    /// The original file name of the custom sound set for `event`, if any.
    pub fn custom_file(&self, event: &str) -> Option<&str> {
        Self::custom_index(event).and_then(|i| self.custom_name[i].as_deref())
    }

    /// Whether `event` currently has a custom sound id persisted.
    pub fn has_custom(&self, event: &str) -> bool {
        Self::custom_index(event).is_some_and(|i| self.custom[i].is_some())
    }

    /// Sets or clears the custom sound of `event` (internal id and display name only).
    pub fn set_custom(&mut self, event: &str, file: Option<String>) {
        let Some(i) = Self::custom_index(event) else { return };
        match file {
            Some(name) if is_custom_file_name(&name) => {
                self.custom[i] = Self::custom_static_id(event).map(str::to_owned);
                self.custom_name[i] = Some(name);
            }
            _ => {
                self.custom[i] = None;
                self.custom_name[i] = None;
            }
        }
    }

    /// `event` plays its default sound: no custom one, and the built-in of a fresh install.
    pub fn is_default_sound(&self, event: &str) -> bool {
        self.custom_file(event).is_none() && self.builtin(event) == Sounds::default().builtin(event)
    }

    /// Puts `event` back on its default sound, dropping its custom one.
    pub fn reset_sound(&mut self, event: &str) {
        let Some((_, of)) = SOUND_EVENTS.iter().find(|(name, _)| *name == event) else { return };
        *of(self) = of(&mut Sounds::default()).take();
        self.set_custom(event, None);
    }

    /// The built-in sound id currently chosen for `event`, if any (the dropdown's value).
    pub fn builtin(&self, event: &str) -> Option<&str> {
        match event {
            "agent" => self.agent.as_deref(),
            "permissions" => self.permissions.as_deref(),
            "questions" => self.questions.as_deref(),
            "errors" => self.errors.as_deref(),
            "achievement" => self.achievement.as_deref(),
            "finale" => self.finale.as_deref(),
            _ => None,
        }
    }

    /// The internal playback id of `event`'s custom sound (`custom:<event>`).
    pub fn custom_id(event: &str) -> String {
        format!("custom:{event}")
    }

    /// The `'static` playback id of `event`'s custom sound, if `event` is one of the six.
    pub fn custom_static_id(event: &str) -> Option<&'static str> {
        match event {
            "agent" => Some("custom:agent"),
            "permissions" => Some("custom:permissions"),
            "questions" => Some("custom:questions"),
            "errors" => Some("custom:errors"),
            "achievement" => Some("custom:achievement"),
            "finale" => Some("custom:finale"),
            _ => None,
        }
    }

    /// The event named by a `custom:<event>` playback id, if it is one of the six.
    pub fn custom_id_event(id: &str) -> Option<&str> {
        id.strip_prefix("custom:").filter(|event| Self::custom_index(event).is_some())
    }

    /// The id the dropdown shows for `event`: its custom sound while one is set, else its
    /// built-in sound (or `None`).
    pub fn display_id(&self, event: &str) -> Option<&str> {
        if self.custom_file(event).is_some() {
            Self::custom_static_id(event)
        } else {
            self.builtin(event)
        }
    }

    /// Whether `id` is a valid dropdown pick for `event`: a built-in sound, `none`, or the
    /// event's own custom sound (never another event's).
    pub fn is_sound_choice(event: &str, id: &str) -> bool {
        id == "none" || SOUNDS.iter().any(|(clip, _)| *clip == id) || Self::custom_static_id(event) == Some(id)
    }

    /// Applies a dropdown pick for `event`. A custom pick keeps the custom sound (and the
    /// built-in underneath); any other pick replaces the custom sound with the built-in chosen
    /// (or none), so the dropdown always shows what plays. Unknown ids change nothing.
    /// Returns whether the pick was applied.
    pub fn apply_sound_choice(&mut self, event: &str, id: &str) -> bool {
        if Some(id) == Self::custom_static_id(event) {
            return self.custom_file(event).is_some();
        }
        if !Self::is_sound_choice(event, id) {
            return false;
        }
        let Some((_, of)) = SOUND_EVENTS.iter().find(|(name, _)| *name == event) else {
            return false;
        };
        *of(self) = (id != "none").then(|| id.to_owned());
        self.set_custom(event, None);
        true
    }

    /// The dropdown's options for `event`: its custom sound first (labelled by file name)
    /// while one is set, then `none`, then every built-in sound.
    pub fn sound_options(sounds: &Sounds, event: &str) -> Vec<(String, String)> {
        let mut options = Vec::with_capacity(SOUNDS.len() + 2);
        if let (Some(id), Some(file)) = (Self::custom_static_id(event), sounds.custom_file(event)) {
            options.push((id.to_owned(), short_file_name(file)));
        }
        options.push(("none".to_owned(), opencode_i18n::I18N.text(opencode_i18n::key!("sound.option.none")).to_owned()));
        options.extend(SOUNDS.iter().map(|(id, label)| ((*id).to_owned(), opencode_i18n::I18N.text(*label).to_owned())));
        options
    }

    /// The volume `event`'s slider is set to.
    pub fn volume(&self, event: &str) -> u8 {
        Self::custom_index(event).map_or(ALERT_VOLUME, |i| self.volume[i])
    }

    pub fn set_volume(&mut self, event: &str, percent: u8) {
        if let Some(i) = Self::custom_index(event) {
            self.volume[i] = percent.min(100);
        }
    }

    /// The discreet display plays the achievements' two sounds at its own volume.
    pub fn volume_locked(&self, event: &str) -> bool {
        self.achievement_display == AchievementDisplay::Discreet && matches!(event, "achievement" | "finale")
    }

    /// The volume `event`'s sound plays at.
    pub fn percent(&self, event: &str) -> u8 {
        if self.volume_locked(event) { DISCREET_VOLUME } else { self.volume(event) }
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
        // The two achievement sounds are always written: a file without `finaleVolume` gives the
        // finale the achievements'.
        for (i, (event, _)) in SOUND_EVENTS.iter().enumerate() {
            if self.volume[i] != USUAL_VOLUME[i] || matches!(*event, "achievement" | "finale") {
                json.insert(format!("{event}Volume"), self.volume[i].into());
            }
        }
        json.insert("achievementDisplay".to_owned(), self.achievement_display.name().into());
        // Only set custom sounds are written, so old files gain no keys until one is picked.
        for (i, (event, _)) in SOUND_EVENTS.iter().enumerate() {
            if let Some(id) = &self.custom[i] {
                json.insert(format!("{event}Custom"), id.clone().into());
                if let Some(name) = &self.custom_name[i] {
                    json.insert(format!("{event}CustomName"), name.clone().into());
                }
            }
        }
        json.into()
    }

    /// Desktop's shape: each event's `<kind>Enabled` and its sound id.
    pub fn from_json(v: &serde_json::Value) -> Sounds {
        let mut sounds = Sounds {
            interface: v["interfaceEnabled"].as_bool().unwrap_or(true),
            achievement_display: AchievementDisplay::parse(v["achievementDisplay"].as_str()),
            ..Sounds::default()
        };
        for (i, (event, _)) in SOUND_EVENTS.iter().enumerate() {
            let stored = v[format!("{event}Volume")].as_u64();
            let stored = stored.or_else(|| (*event == "finale").then(|| v["achievementVolume"].as_u64()).flatten());
            sounds.volume[i] = stored.map_or(USUAL_VOLUME[i], |n| n.min(100) as u8);
        }
        for (event, of) in SOUND_EVENTS {
            let sound = of(&mut sounds);
            if v[format!("{event}Enabled")].as_bool() == Some(false) {
                *sound = None;
            } else if let Some(id) = v[event].as_str().filter(|id| SOUNDS.iter().any(|(s, _)| s == id)) {
                *sound = Some(id.to_owned());
            }
        }
        for (i, (event, _)) in SOUND_EVENTS.iter().enumerate() {
            let expected = Sounds::custom_static_id(event);
            if v[format!("{event}Custom")].as_str() == expected {
                sounds.custom[i] = expected.map(str::to_owned);
                sounds.custom_name[i] = v[format!("{event}CustomName")]
                    .as_str()
                    .filter(|name| is_custom_file_name(name))
                    .map(str::to_owned);
            }
        }
        sounds
    }

    /// Whether the person gave an event another sound than its usual one; turning one off is not.
    pub fn personal(&self) -> bool {
        if self.custom.iter().any(Option::is_some) {
            return true;
        }
        let (mut now, mut usual) = (self.clone(), Sounds::default());
        SOUND_EVENTS.iter().any(|(_, of)| of(&mut now).is_some() && of(&mut now) != of(&mut usual))
    }
}

/// The longest file name the sounds' dropdown shows, in characters.
const SHOWN_NAME_CHARS: usize = 40;

/// `name` with its middle cut out when it is too long for the dropdown; its end, and so its
/// extension, stays.
fn short_file_name(name: &str) -> String {
    let len = name.chars().count();
    if len <= SHOWN_NAME_CHARS {
        return name.to_owned();
    }
    const TAIL: usize = 12;
    let head = name.chars().take(SHOWN_NAME_CHARS - TAIL - 1);
    head.chain(std::iter::once('…')).chain(name.chars().skip(len - TAIL)).collect()
}

#[cfg(test)]
#[path = "prefs_tests.rs"]
mod tests;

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
