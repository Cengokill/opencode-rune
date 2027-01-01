//! Announces the achievements earned: a toast (`view::toast` draws it) and a sound.

use opencode_feature_achievements::{all, find};
use opencode_feature_settings::AchievementDisplay;
use opencode_i18n::{I18N, t};

use super::store;
use crate::App;
use crate::status_toast::{self, DesktopToastAction, Entry};

/// Seconds an achievement's toast shows.
const TOAST_SECS: f64 = 8.0;
/// Seconds a discreet toast shows.
const QUIET_SECS: f64 = 4.0;
/// Past this many at once, one toast says how many.
const TOASTS: usize = 3;

/// An achievement to announce, by its place in the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Earned {
    pub at: usize,
    pub moment: Moment,
    pub style: Style,
}

/// How the toast draws, from Settings › Notifications › Achievement display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// The whole card, and the sidebar button lights up.
    Full,
    /// A small quiet card, and nothing else.
    Quiet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    One,
    /// The last one of its branch.
    Last,
    /// Too many at once for a toast each: `at` is the last of them.
    Several,
}

/// Announces the achievements earned since the last time, in the window the person is in.
pub(super) fn earned(s: &mut App) -> bool {
    let earned = store::take_unsaid();
    tell(s, &earned, |at| store::read(|record| record.completes(at)))
}

/// Announces achievements `ids` without earning them, for a scene; those in `last` complete their
/// branch.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn say(s: &mut App, ids: &[&str], last: &[&str]) {
    let earned: Vec<_> = ids.iter().filter_map(|id| find(id)).collect();
    tell(s, &earned, |at| last.contains(&all()[at].id));
}

/// One toast each, or one for all when they are many; a press on it shows the achievement, the
/// last of them when they are many. One sound for all, in the variant of its branch: that of a
/// completed branch before others, then that of the last one.
fn tell(s: &mut App, earned: &[usize], completes: impl Fn(usize) -> bool) -> bool {
    let Some(&last) = earned.last() else { return false };
    let moment = |at| if completes(at) { Moment::Last } else { Moment::One };
    let style = match s.settings.sounds.achievement_display {
        AchievementDisplay::Normal => Style::Full,
        AchievementDisplay::Discreet => Style::Quiet,
    };
    if earned.len() > TOASTS {
        let names: Vec<_> = earned.iter().map(|&at| I18N.text(all()[at].name)).collect();
        toast(s, t!("rune.achievements.severalEarned", total = earned.len()), names.join(" · "), Earned { at: last, moment: Moment::Several, style });
    } else {
        for &at in earned {
            let a = &all()[at];
            let about = format!("{} · {}", I18N.text(a.name), I18N.text(a.how));
            toast(s, I18N.text(a.grade.earned()).to_owned(), about, Earned { at, moment: moment(at), style });
        }
    }
    if style == Style::Full {
        let _ = super::beacon::step(s.kernel.slots.get_mut(&super::BEACON), super::beacon::Event::Earned);
    }
    let sounds = &s.settings.sounds;
    let completed = earned.iter().copied().rfind(|&at| moment(at) == Moment::Last);
    let event = if completed.is_some() { "finale" } else { "achievement" };
    if sounds.has_custom(event) && crate::sounds::clip_for(sounds, event) == crate::settings::Sounds::custom_static_id(event) {
        if let Some(id) = crate::settings::Sounds::custom_static_id(event) {
            crate::sounds::play_at(id, sounds.achievement_percent());
        }
    } else if let Some(id) = if completed.is_some() { sounds.finale.as_deref() } else { sounds.achievement.as_deref() } {
        crate::sounds::play_variant_at(id, all()[completed.unwrap_or(last)].branch.key(), sounds.achievement_percent());
    }
    true
}

/// Its words are for a screen reader too; `view::toast` draws them.
fn toast(s: &mut App, title: String, about: String, earned: Earned) {
    let entry = Entry { press: Some(DesktopToastAction::Achievement(earned)), ..Entry::new(title, Some(about), false) };
    let secs = if earned.style == Style::Quiet { QUIET_SECS } else { TOAST_SECS };
    status_toast::show(s, entry, Some(secs));
}
