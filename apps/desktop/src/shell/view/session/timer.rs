//! Cengokill's fork (issue #7): how long the reply takes, in a pill left of the conversation-width
//! slider. It runs from the prompt while the session works, then keeps the last turn's time.
//! Left of it, `total` adds up every turn's time (issue #13), and left of that counts the
//! compactions.
//!
//! Nothing is stored: the server keeps each message's `time.created` and `time.completed`, and a
//! fork copies them (`packages/core/src/session/projector.ts`, `projectFork`), so a forked
//! conversation shows the same times. A settled turn counts as the reply footer does
//! (`session_view::timeline::parts`).

pub(crate) mod total;

use opencode_kit::model::{self, Message, Transcript};
use opencode_ui::palette::Pal;
use rune::{El, Icon, TextStyle, icon, row, text};

use crate::App;

/// What the pill shows this frame, derived from the transcript.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Clock {
    Hidden,
    /// The session works on the prompt sent at `since` (Unix ms).
    Running { since: i64 },
    Settled { secs: i64 },
}

fn clock(s: &App, id: &str) -> Clock {
    let Some(shown) = s.displayed_session(id) else { return Clock::Hidden };
    let Some(t) = rune::Tracked::untracked(&s.transcripts).get(shown) else { return Clock::Hidden };
    let revert = s.session_untracked(shown).and_then(|i| i.revert());
    read(t, t.visible_len(revert), s.busy(shown))
}

fn read(t: &Transcript, visible: usize, busy: bool) -> Clock {
    let messages = &t.messages[..visible];
    // A shell command (`!`) is a turn of its own with no reply to time.
    let Some(at) = messages.iter().rposition(|m| matches!(m, Message::User { .. } | Message::Note { .. })) else {
        return Clock::Hidden;
    };
    let Message::User { id, .. } = &messages[at] else { return Clock::Hidden };
    let sent = model::user_created(id);
    let turn = &messages[at + 1..];
    // A `/compact` run keeps the session busy without the last prompt being answered again.
    let compacting = matches!(turn.last(), Some(Message::Compaction(c)) if c.manual && c.status == model::CompactionStatus::Running);
    if busy && !compacting {
        return sent.map_or(Clock::Hidden, |since| Clock::Running { since });
    }
    let first_step = turn.iter().find_map(|m| match m {
        Message::Assistant(a) if a.created > 0 => Some(a.created),
        _ => None,
    });
    let done = turn.iter().rev().find_map(|m| match m {
        Message::Assistant(a) => a.completed.get(),
        _ => None,
    });
    done.zip(sent.or(first_step)).map_or(Clock::Hidden, |(done, since)| Clock::Settled {
        secs: ((done - since).max(0) as f64 / 1000.0).round() as i64,
    })
}

fn label(secs: i64) -> String {
    use opencode_i18n::{integer, t};
    match secs {
        ..60 => t!("ui.message.duration.seconds", count = integer(secs)),
        60..3600 => t!("ui.message.duration.minutesSeconds", minutes = integer(secs / 60), seconds = integer(secs % 60)),
        _ => t!("ui.message.duration.hoursMinutes", hours = integer(secs / 3600), minutes = integer(secs / 60 % 60)),
    }
}

/// The pill, or none while there is no turn to time. It has its own region, so the running
/// second rebuilds it alone.
pub(in crate::shell::view) fn pill(s: &App, p: &Pal, id: &str) -> Option<El> {
    let clock = clock(s, id);
    if clock == Clock::Hidden {
        return None;
    }
    let inputs = (look(p), clock);
    Some(rune::region_with(format!("turn-timer-{id}"), inputs, move || {
        let secs = match clock {
            // The second is read here alone: reading it arms the 1 Hz wake, which stops once
            // no turn is running.
            Clock::Running { since } => (s.now_second_ms() - since).max(0) / 1000,
            Clock::Settled { secs } => secs,
            Clock::Hidden => 0,
        };
        capsule(
            p,
            "turn-timer",
            opencode_i18n::t!("rune.session.timer"),
            opencode_i18n::t!("rune.session.timer.help"),
            None,
            label(secs),
        )
    }))
}

/// What any pill's region depends on besides its figures.
fn look(p: &Pal) -> impl std::hash::Hash + use<> {
    ((p.theme, p.generation, p.dark), opencode_i18n::locale().id(), rune::text::font_epoch())
}

fn capsule(p: &Pal, key: &'static str, name: &str, help: &str, mark: Option<&'static Icon>, figures: String) -> El {
    let pill = row()
        .key(key)
        .role("group")
        .label(name.to_owned())
        .help(help.to_owned())
        .h(30.0)
        .px(10.0)
        .center_y()
        .gap(6.0)
        .radius(15.0)
        .box_shadow(Pal::ring_in(p.border_muted))
        .children(mark.map(|mark| icon(mark, 14.0).color(p.icon_muted)))
        .child(text(figures).color(p.icon_muted).font(TextStyle::new(13.0, 440.0).lh(16.0).features("\"tnum\"")));
    // Opaque under the glass, as the slider's pill is.
    opencode_ui::style::capsule_glass(pill, false).fill(p.bg_base)
}
