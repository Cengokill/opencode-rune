//! Settings › Notifications (`settings/notifications/notifications.tsx`): Desktop notifications
//! (Agent, Permissions, Questions, Errors) and Sound effects (a sound or None for each, and the
//! interface's sounds).

use opencode_i18n::{key, t};
use opencode_ui::palette::{Pal, kit};
use opencode_ui::popup::PopupHost;
use opencode_ui::widgets;
use rune::{Color, Drag, El, Key, KeyEvent, Phase, TextStyle, Tx, col, el, row, text};
use opencode_ui::focus::FocusExt;
use rune_kit::ButtonVariant;

use super::{header, page_with, select_choice};
use crate::host::SettingsHost;
use crate::preferences::{self, ChoiceCurrent, ChoiceWrite, PreferenceControl, PreferenceKey, PreferencePage, PreferenceRow, RowDescription};
use crate::prefs::{self, AchievementDisplay, Choice as _, CustomSoundError, CUSTOM_SOUND_EXTENSIONS};
use crate::types::NotifyKind;
use crate::{change_settings, list, setting_stacked};

const NOTIFICATIONS: opencode_i18n::Key = key!("settings.general.section.notifications");
const SOUNDS: opencode_i18n::Key = key!("settings.general.section.sounds");

fn preview_sound(s: &mut dyn SettingsHost, event: &str, id: &str) {
    if id != "none" {
        s.play_sound(event, id);
    }
}

fn preview_agent(s: &mut dyn SettingsHost, id: &str) { preview_sound(s, "agent", id) }
fn preview_permissions(s: &mut dyn SettingsHost, id: &str) { preview_sound(s, "permissions", id) }
fn preview_questions(s: &mut dyn SettingsHost, id: &str) { preview_sound(s, "questions", id) }
fn preview_errors(s: &mut dyn SettingsHost, id: &str) { preview_sound(s, "errors", id) }
fn preview_achievement(s: &mut dyn SettingsHost, id: &str) { preview_sound(s, "achievement", id) }
fn preview_finale(s: &mut dyn SettingsHost, id: &str) { preview_sound(s, "finale", id) }

/// The dropdown's options for `event`: its custom sound first while one is set, then `none`
/// and the built-in sounds (see [`prefs::Sounds::sound_options`]).
fn sound_options_for(s: &dyn SettingsHost, event: &str) -> Vec<(String, String)> {
    prefs::Sounds::sound_options(&s.settings().sounds, event)
}

fn agent_options(s: &dyn SettingsHost) -> Vec<(String, String)> { sound_options_for(s, "agent") }
fn permissions_options(s: &dyn SettingsHost) -> Vec<(String, String)> { sound_options_for(s, "permissions") }
fn questions_options(s: &dyn SettingsHost) -> Vec<(String, String)> { sound_options_for(s, "questions") }
fn errors_options(s: &dyn SettingsHost) -> Vec<(String, String)> { sound_options_for(s, "errors") }
fn achievement_options(s: &dyn SettingsHost) -> Vec<(String, String)> { sound_options_for(s, "achievement") }
fn finale_options(s: &dyn SettingsHost) -> Vec<(String, String)> { sound_options_for(s, "finale") }

/// The id the dropdown shows for `event`: its custom sound while one is set, else its
/// built-in sound (or `none`).
fn sound_current<'a>(s: &'a dyn SettingsHost, event: &str) -> &'a str {
    s.settings().sounds.display_id(event).unwrap_or("none")
}

fn agent_sound(s: &dyn SettingsHost) -> &str { sound_current(s, "agent") }
fn permissions_sound(s: &dyn SettingsHost) -> &str { sound_current(s, "permissions") }
fn questions_sound(s: &dyn SettingsHost) -> &str { sound_current(s, "questions") }
fn errors_sound(s: &dyn SettingsHost) -> &str { sound_current(s, "errors") }
fn achievement_sound(s: &dyn SettingsHost) -> &str { sound_current(s, "achievement") }
fn finale_sound(s: &dyn SettingsHost) -> &str { sound_current(s, "finale") }

/// Picks sound `id` (or none) for `event` and plays it, as Desktop previews a pick.
/// A custom pick keeps the custom sound; any other pick replaces it (see
/// [`prefs::Sounds::apply_sound_choice`]).
fn set_sound(s: &mut dyn SettingsHost, event: &'static str, id: &str) {
    if !prefs::Sounds::is_sound_choice(event, id) {
        return;
    }
    let replacing_custom = s.settings().sounds.has_custom(event) && prefs::Sounds::custom_static_id(event) != Some(id);
    change_settings(s, |x| {
        x.sounds.apply_sound_choice(event, id);
    });
    if replacing_custom {
        s.clear_custom_sound_file(event);
    }
    if s.settings().sounds.display_id(event) == Some(id) {
        s.play_sound(event, id);
    }
}

fn set_notify(s: &mut dyn SettingsHost, kind: NotifyKind, on: bool) {
    let enabling = on && !s.settings().notify.get(kind);
    change_settings(s, |x| x.notify.set(kind, on));
    if enabling {
        s.request_notification_permission();
    }
}

const fn notify_row(
    target: &'static str,
    control: &'static str,
    title: opencode_i18n::Key,
    description: opencode_i18n::Key,
    get: fn(&crate::Settings) -> bool,
    write: fn(&mut dyn SettingsHost, bool),
    keywords: &'static str,
) -> PreferenceRow {
    PreferenceRow::switch_host(
        PreferencePage::Notifications,
        PreferenceKey::new(target, control),
        title,
        description,
        get,
        write,
    )
    .section(NOTIFICATIONS)
    .keywords(keywords)
}

#[allow(clippy::too_many_arguments)]
const fn sound_row(
    target: &'static str,
    control: &'static str,
    title: opencode_i18n::Key,
    description: opencode_i18n::Key,
    options: fn(&dyn SettingsHost) -> Vec<(String, String)>,
    current: fn(&dyn SettingsHost) -> &str,
    write: fn(&mut dyn SettingsHost, &str, &mut rune::Tx),
    preview: fn(&mut dyn SettingsHost, &str),
    keywords: &'static str,
) -> PreferenceRow {
    PreferenceRow::select(
        PreferencePage::Notifications,
        PreferenceKey::new(target, control),
        title,
        RowDescription::Static(description),
        options,
        ChoiceCurrent::Borrowed(current),
        ChoiceWrite::Host(write),
    )
    .section(SOUNDS)
    .keywords(keywords)
    .preview(preview)
}

pub(crate) const NOTIFY_PREFERENCES: &[PreferenceRow] = &[
    notify_row(
        "settings-notifications-agent",
        "notify-agent",
        key!("settings.general.notifications.agent.title"),
        key!("settings.general.notifications.agent.description"),
        |s| s.notify.get(NotifyKind::Agent),
        |s, on| set_notify(s, NotifyKind::Agent, on),
        "desktop notifications agent",
    ),
    notify_row(
        "settings-notifications-permissions",
        "notify-permissions",
        key!("settings.general.notifications.permissions.title"),
        key!("settings.general.notifications.permissions.description"),
        |s| s.notify.get(NotifyKind::Permission),
        |s, on| set_notify(s, NotifyKind::Permission, on),
        "desktop notifications permissions",
    ),
    notify_row(
        "settings-notifications-questions",
        "notify-questions",
        key!("settings.general.notifications.questions.title"),
        key!("settings.general.notifications.questions.description"),
        |s| s.notify.get(NotifyKind::Question),
        |s, on| set_notify(s, NotifyKind::Question, on),
        "desktop notifications questions mcp elicitation input",
    ),
    notify_row(
        "settings-notifications-errors",
        "notify-errors",
        key!("settings.general.notifications.errors.title"),
        key!("settings.general.notifications.errors.description"),
        |s| s.notify.get(NotifyKind::Error),
        |s, on| set_notify(s, NotifyKind::Error, on),
        "desktop notifications errors",
    ),
    PreferenceRow::switch(
        PreferencePage::Notifications,
        PreferenceKey::new("settings-notifications-previews", "notify-previews"),
        key!("rune.settings.notifications.previews.title"),
        key!("rune.settings.notifications.previews.description"),
        |s| s.notify.previews,
        |x, on| x.notify.previews = on,
    )
    .section(NOTIFICATIONS)
    .keywords("desktop notifications message previews reply error privacy screen share"),
];

pub(crate) const SOUND_PREFERENCES: &[PreferenceRow] = &[
    sound_row("settings-sounds-agent", "settings-sounds-agent-select", key!("settings.general.sounds.agent.title"), key!("settings.general.sounds.agent.description"), agent_options, agent_sound, |s, id, _| set_sound(s, "agent", id), preview_agent, "volume sound audio agent custom browse file"),
    sound_row("settings-sounds-permissions", "settings-sounds-permissions-select", key!("settings.general.sounds.permissions.title"), key!("settings.general.sounds.permissions.description"), permissions_options, permissions_sound, |s, id, _| set_sound(s, "permissions", id), preview_permissions, "volume sound audio permissions custom browse file"),
    sound_row("settings-sounds-questions", "settings-sounds-questions-select", key!("settings.general.sounds.questions.title"), key!("settings.general.sounds.questions.description"), questions_options, questions_sound, |s, id, _| set_sound(s, "questions", id), preview_questions, "volume sound audio questions mcp elicitation input custom browse file"),
    sound_row("settings-sounds-errors", "settings-sounds-errors-select", key!("settings.general.sounds.errors.title"), key!("settings.general.sounds.errors.description"), errors_options, errors_sound, |s, id, _| set_sound(s, "errors", id), preview_errors, "volume sound audio errors custom browse file"),
    sound_row("settings-sounds-achievement", "settings-sounds-achievement-select", key!("rune.settings.sounds.achievement.title"), key!("rune.settings.sounds.achievement.description"), achievement_options, achievement_sound, |s, id, _| set_sound(s, "achievement", id), preview_achievement, "volume sound audio achievements trophy custom browse file"),
    sound_row("settings-sounds-finale", "settings-sounds-finale-select", key!("rune.settings.sounds.finale.title"), key!("rune.settings.sounds.finale.description"), finale_options, finale_sound, |s, id, _| set_sound(s, "finale", id), preview_finale, "volume sound audio achievements trophy category custom browse file"),
    PreferenceRow::choice::<AchievementDisplay>(
        PreferencePage::Notifications,
        PreferenceKey::new("settings-achievement-display", "settings-achievement-display-select"),
        key!("rune.settings.achievementDisplay.title"),
        RowDescription::Static(key!("rune.settings.achievementDisplay.description")),
        |s| s.sounds.achievement_display.name(),
        |x, id| x.sounds.achievement_display = AchievementDisplay::parse(Some(id)),
    )
    .section(SOUNDS)
    .keywords("achievements trophy toast discreet quiet display"),
    PreferenceRow::switch(
        PreferencePage::Notifications,
        PreferenceKey::new("settings-sounds-interface", "sounds-interface-switch"),
        key!("settings.general.sounds.interface.title"),
        key!("settings.general.sounds.interface.description"),
        |s| s.sounds.interface,
        |x, on| x.sounds.interface = on,
    )
    .section(SOUNDS)
    .keywords("sound audio interface effects wordmark logo"),
];

pub fn view<H: SettingsHost + PopupHost + 'static>(s: &H, p: &Pal) -> El {
    let notify = preferences::render_rows(s, p, NOTIFY_PREFERENCES);
    let sounds = SOUND_PREFERENCES.iter().filter(|row| row.is_visible(s)).map(|row| {
        if let Some(event) = sound_event(row.key.target) {
            (row.key.target, sound_effect_row(s, p, row, event))
        } else {
            preferences::render_row(s, p, row)
        }
    }).collect::<Vec<_>>();
    let body = col()
        .w_full()
        .gap(32.0)
        .child(super::section(p, "settings-notifications-section", Some(t!("settings.general.section.notifications")), list(p, "notifications-list", super::rows(s, p, 20.0, notify))))
        .child(super::section(p, "settings-sounds-section", Some(t!("settings.general.section.sounds")), list(p, "sounds-list", super::rows(s, p, 20.0, sounds))));
    page_with(p, "settings-notifications-page", header(p, t!("settings.tab.notifications"), t!("settings.notifications.description")), body, true)
}

const BODY: TextStyle = TextStyle::new(13.0, 440.0).lh(20.0).tracking(-0.04);
const VALUE: TextStyle = TextStyle::new(13.0, 530.0).lh(16.0).tracking(-0.04);
/// The slider's width, track and thumb included.
const SLIDER_W: f32 = 180.0;

/// An event's volume, under its sound in the same row: a title and description, then a slider
/// and its value in percent (Cengokill's fork, no counterpart in the official app).
fn volume_block<H: SettingsHost + 'static>(s: &H, p: &Pal, event: &'static str) -> El {
    let pct = s.settings().sounds.volume(event);
    // The discreet display plays at its own volume, so the slider has nothing to set.
    let locked = s.settings().sounds.volume_locked(event);
    let (title, about) = match event {
        "achievement" => (t!("rune.settings.achievementVolume.title"), t!("rune.settings.achievementVolume.description")),
        "finale" => (t!("rune.settings.sounds.volume.title"), t!("rune.settings.achievementVolume.description")),
        _ => (t!("rune.settings.sounds.volume.title"), t!("rune.settings.sounds.volume.description")),
    };
    let frac = f32::from(pct) / 100.0;
    let accent = p.bg_accent.mix(Color::WHITE, 0.1);
    let track_bg = if p.dark { p.layer2 } else { p.q.layer4 };
    let track = el()
        .key(format!("{event}-volume-track"))
        .pin(Some(8.0), Some(13.0), Some(8.0), None)
        .h(2.0)
        .radius(1.0)
        .fill(track_bg)
        .child(el().key("progress").pin(Some(0.0), Some(0.0), None, Some(0.0)).w_frac(frac).radius(1.0).fill(accent));
    let thumb = row()
        .key("thumb-lane")
        .pin(Some(0.0), Some(6.0), Some(0.0), None)
        .h(16.0)
        .child(el().grow(frac))
        .child(
            el().key("thumb")
                .size(16.0, 16.0)
                .radius(8.0)
                .center()
                .gradient(p.bg_accent.mix(Color::WHITE, 0.2), p.bg_accent)
                .border(0.5, p.q.border_strong)
                .child(el().size(8.0, 8.0).radius(4.0).fill(p.switch_thumb).border(0.5, p.q.border_strong)),
        )
        .child(el().grow(1.0 - frac));
    let slider = el()
        .key(format!("{event}-volume-slider"))
        .role("slider")
        .label_static(title)
        .range_value(f64::from(pct), 0.0, 100.0)
        .range_step(5.0)
        .focusable(true)
        .focus_default(p)
        .radius(4.0)
        .w(SLIDER_W)
        .h(28.0)
        .on_drag(move |s: &mut H, g: &mut Drag, tx: &mut Tx| drag_volume(s, event, g, tx))
        .on_key(move |s: &mut H, ev: &KeyEvent, tx: &mut Tx| key_volume(s, event, ev, tx))
        .child(row().key(format!("{event}-volume-scale")).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).child(track).child(thumb));
    let slider = if locked { slider.disabled(true).opacity(0.5) } else { slider };
    let control = row().gap(12.0).center_y().child(slider).child(text(format!("{pct} %")).font(VALUE).color(p.text).w(40.0));
    let words = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(4.0)
        .child(text(title).font(opencode_ui::style::UI_MED).color(p.text).wrap())
        .child(text(about).font(BODY).color(p.muted).wrap());
    let block = row().key(format!("{event}-volume")).w_full().gap(16.0).items_start().child(words).child(control);
    if locked { block.opacity(0.5) } else { block }
}

fn set_volume(s: &mut dyn SettingsHost, event: &str, pct: u8) {
    change_settings(s, |x| x.sounds.set_volume(event, pct));
}

/// Plays the event's sound at the volume just set.
fn preview_volume(s: &mut dyn SettingsHost, event: &str) {
    let sounds = &s.settings().sounds;
    let id = if sounds.has_custom(event) { Some(prefs::Sounds::custom_id(event)) } else { sounds.builtin(event).map(str::to_owned) };
    if let Some(id) = id {
        s.play_sound(event, &id);
    }
}

fn sound_event(target: &str) -> Option<&'static str> {
    match target {
        "settings-sounds-agent" => Some("agent"),
        "settings-sounds-permissions" => Some("permissions"),
        "settings-sounds-questions" => Some("questions"),
        "settings-sounds-errors" => Some("errors"),
        "settings-sounds-achievement" => Some("achievement"),
        "settings-sounds-finale" => Some("finale"),
        _ => None,
    }
}

fn builtin_label(s: &dyn SettingsHost, event: &str) -> String {
    match s.settings().sounds.builtin(event) {
        None => t!("sound.option.none").to_owned(),
        Some(id) => prefs::SOUNDS.iter().find(|(clip, _)| *clip == id).map(|(_, key)| opencode_i18n::I18N.text(*key).to_owned()).unwrap_or_else(|| id.to_owned()),
    }
}

fn sound_effect_row<H: SettingsHost + PopupHost + 'static>(s: &H, p: &Pal, pref: &PreferenceRow, event: &'static str) -> El {
    let title = pref.title_text();
    let description = pref.description_text(s);
    let PreferenceControl::Choice(ch) = pref.control else { return el() };
    let select = select_choice(s, p, pref.key.control, title, &ch);
    let mut controls = row().w_full().gap(8.0).center_y().justify_end().flex_wrap().child(select);
    if s.custom_sounds_supported() {
        controls = controls.child(
            widgets::button(t!("rune.settings.sounds.browse"), ButtonVariant::Neutral)
                .on_press(move |host: &mut H, tx: &mut Tx| browse_custom(host, event, tx))
                .build(&kit(p))
                .key(format!("{}-browse", pref.key.target)),
        );
        if s.settings().sounds.has_custom(event) {
            controls = controls
                .child(
                    widgets::button(t!("rune.settings.sounds.listen"), ButtonVariant::Neutral)
                        .on_press(move |host: &mut H, _tx: &mut Tx| host.play_sound(event, &prefs::Sounds::custom_id(event)))
                        .build(&kit(p))
                        .key(format!("{}-listen", pref.key.target)),
                )
                .child(
                    widgets::button(t!("rune.settings.sounds.removeCustom"), ButtonVariant::Neutral)
                        .on_press(move |host: &mut H, _tx: &mut Tx| remove_custom(host, event))
                        .build(&kit(p))
                        .key(format!("{}-remove", pref.key.target)),
                );
        }
    }
    if !s.settings().sounds.is_default_sound(event) {
        controls = controls.child(
            widgets::button(t!("rune.settings.sounds.reset"), ButtonVariant::Neutral)
                .on_press(move |host: &mut H, _tx: &mut Tx| reset_sound(host, event))
                .build(&kit(p))
                .key(format!("{}-reset", pref.key.target)),
        );
    }
    let status = if let Some(file) = s.settings().sounds.custom_file(event) {
        t!("rune.settings.sounds.custom", file = file)
    } else {
        t!("rune.settings.sounds.builtin", name = builtin_label(s, event))
    };
    let about = col().gap(4.0).child(text(description.as_ref()).font(BODY).color(p.muted).wrap()).child(text(status).font(BODY).color(p.muted).wrap());
    let both = col().w_full().gap(20.0).child(controls).child(volume_block(s, p, event));
    setting_stacked(p, pref.key.target, title, about, both)
}

fn browse_custom<H: SettingsHost + 'static>(s: &mut H, event: &'static str, tx: &mut Tx) {
    let options = rune::FileDialogOptions { title: t!("rune.settings.sounds.pickerTitle").into(), ..Default::default() }
        .filter(t!("rune.settings.sounds.filter"), CUSTOM_SOUND_EXTENSIONS);
    tx.pick_file(options, move |host: &mut H, result, _tx: &mut Tx| match result {
        Ok(None) => {}
        Err(why) => host.toast_fail(t!("rune.settings.sounds.error.unreadable").into(), why.to_string()),
        Ok(Some(handle)) => apply_custom(host, event, handle),
    });
    let _ = s;
}

fn apply_custom(s: &mut dyn SettingsHost, event: &str, handle: rune::FileHandle) {
    let name = handle.name().to_owned();
    if let Err(err) = prefs::validate_custom_sound(&name, handle.size()) {
        toast_custom_error(s, err);
        return;
    }
    let Ok(bytes) = handle.read_bytes() else {
        toast_custom_error(s, CustomSoundError::Unreadable);
        return;
    };
    if let Err(err) = prefs::validate_custom_sound(&name, Some(bytes.len() as u64)) {
        toast_custom_error(s, err);
        return;
    }
    if let Err(err) = s.begin_custom_sound_import(event, &name, bytes) {
        toast_custom_error(s, err);
    }
}

/// Applies a finished background import: persist the custom name, or toast the refusal.
pub fn poll_custom_import(s: &mut dyn SettingsHost) -> bool {
    let Some((event, name, result)) = s.take_custom_sound_import() else { return false };
    match result {
        Ok(()) => {
            change_settings(s, |x| x.sounds.set_custom(&event, Some(name)));
            s.play_sound(&event, &prefs::Sounds::custom_id(&event));
        }
        Err(err) => toast_custom_error(s, err),
    }
    true
}

fn remove_custom(s: &mut dyn SettingsHost, event: &str) {
    s.clear_custom_sound_file(event);
    change_settings(s, |x| x.sounds.set_custom(event, None));
}

fn reset_sound(s: &mut dyn SettingsHost, event: &str) {
    s.clear_custom_sound_file(event);
    change_settings(s, |x| x.sounds.reset_sound(event));
    if let Some(id) = s.settings().sounds.builtin(event).map(str::to_owned) {
        s.play_sound(event, &id);
    }
}

fn toast_custom_error(s: &mut dyn SettingsHost, err: CustomSoundError) {
    let key = match err {
        CustomSoundError::Format => t!("rune.settings.sounds.error.format"),
        CustomSoundError::TooLarge => t!("rune.settings.sounds.error.tooLarge"),
        CustomSoundError::Unreadable => t!("rune.settings.sounds.error.unreadable"),
        CustomSoundError::Undecodable => t!("rune.settings.sounds.error.undecodable"),
    };
    s.toast_fail(key.into(), String::new());
}

fn drag_volume(s: &mut dyn SettingsHost, event: &str, g: &Drag, tx: &mut Tx) {
    if s.settings().sounds.volume_locked(event) {
        return;
    }
    tx.instant();
    if matches!(g.phase, Phase::Down | Phase::Move) {
        let x = ((g.x - 8.0) / (g.w - 16.0).max(1.0)).clamp(0.0, 1.0);
        let x = if opencode_i18n::direction() == opencode_i18n::Direction::Rtl { 1.0 - x } else { x };
        set_volume(s, event, (x * 20.0).round() as u8 * 5);
    } else if g.phase == Phase::Up {
        preview_volume(s, event);
    }
}

fn key_volume(s: &mut dyn SettingsHost, event: &str, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.settings().sounds.volume_locked(event) {
        return false;
    }
    let at = s.settings().sounds.volume(event);
    let rtl = opencode_i18n::direction() == opencode_i18n::Direction::Rtl;
    let to = match ev.key {
        Key::Left if rtl => at.saturating_add(5),
        Key::Right if rtl => at.saturating_sub(5),
        Key::Left | Key::Down => at.saturating_sub(5),
        Key::Right | Key::Up => at.saturating_add(5),
        Key::Home => 0,
        Key::End => 100,
        _ => return false,
    };
    tx.instant();
    set_volume(s, event, to);
    preview_volume(s, event);
    true
}
