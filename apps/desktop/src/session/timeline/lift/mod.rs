//! Cengokill's fork (issue #10): a prompt held down lifts and trembles like an iPhone icon, and
//! dropped on the top of the window or on its own folder in the side bar it forks the
//! conversation from that message, with a pop.
//!
//! One explicit state machine: `Idle`, then `Held` (the lifted copy follows the pointer, over a
//! drop zone or not), then, when it lands on a zone, `Popping` (the copy bursts, the fork starts)
//! and back to `Idle` when the pop has played. [`step`] is the only transition; the gesture, the
//! pop's end and the pointer arrive as events and the fork comes back as an effect.

mod view;

use opencode_kernel::{Feature, KernelBuilder, OverlayRegistration, Slot};
use rune::time::Instant;
use rune::{Drag, Phase, Tx};

use session_view::LiftKind;

use crate::App;

pub(crate) static LIFT: Slot<State> = Slot::new();

const OVERLAY_ID: &str = "session.message_lift";
/// The strip along the top of the window that forks what lands on it.
const TOP_H: f32 = 72.0;
/// How long the pop plays before the lifted copy is gone.
const POP_SECS: f32 = 0.36;

#[derive(Default)]
pub(crate) enum State {
    #[default]
    Idle,
    Held(Held),
    Popping(Popping),
}

/// A prompt lifted by the pointer, and where it hovers.
pub(crate) struct Held {
    session: String,
    id: String,
    /// A reply (`id` is the assistant message) rather than one of the user's prompts.
    reply: bool,
    text: String,
    size: [f32; 2],
    /// Where in the copy the pointer holds it.
    grab: [f32; 2],
    at: [f32; 2],
    over: Over,
    /// The side bar's block for the conversation's own folder, when the bar shows it.
    side: Option<[f32; 4]>,
}

/// A dropped copy bursting where it landed.
pub(crate) struct Popping {
    text: String,
    size: [f32; 2],
    at: [f32; 2],
    grab: [f32; 2],
    since: Instant,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Over {
    #[default]
    Nowhere,
    Top,
    Side,
}

enum Event {
    Lifted { session: String, id: String, reply: bool, text: String, size: [f32; 2], grab: [f32; 2], at: [f32; 2], side: Option<[f32; 4]> },
    Moved { at: [f32; 2] },
    Dropped { at: [f32; 2], cancelled: bool, now: Instant },
    PopEnded,
}

enum Effect {
    Nothing,
    Fork { session: String, id: String, reply: bool },
}

fn over(at: [f32; 2], side: Option<[f32; 4]>) -> Over {
    if at[1] < TOP_H {
        Over::Top
    } else if side.is_some_and(|r| at[0] >= r[0] && at[0] <= r[0] + r[2] && at[1] >= r[1] && at[1] <= r[1] + r[3]) {
        Over::Side
    } else {
        Over::Nowhere
    }
}

fn step(state: &mut State, ev: Event) -> Effect {
    match (std::mem::take(state), ev) {
        (_, Event::Lifted { session, id, reply, text, size, grab, at, side }) => {
            let over = over(at, side);
            *state = State::Held(Held { session, id, reply, text, size, grab, at, over, side });
            Effect::Nothing
        }
        (State::Held(mut h), Event::Moved { at }) => {
            h.at = at;
            h.over = over(at, h.side);
            *state = State::Held(h);
            Effect::Nothing
        }
        (State::Held(h), Event::Dropped { at, cancelled, now }) => {
            if cancelled || over(at, h.side) == Over::Nowhere {
                return Effect::Nothing;
            }
            *state = State::Popping(Popping { text: h.text, size: h.size, at, grab: h.grab, since: now });
            Effect::Fork { session: h.session, id: h.id, reply: h.reply }
        }
        (State::Popping(_), Event::PopEnded) => Effect::Nothing,
        (other, _) => {
            *state = other;
            Effect::Nothing
        }
    }
}

/// The conversation's own folder in the side bar: the block of the section (a section of its own,
/// or its project's group) that lists it.
fn side_zone(s: &App, session: &str) -> Option<[f32; 4]> {
    use crate::tabs::sections::{self as sec, Entry};
    if s.sidebar_shown_w() <= 0.0 || !sec::on(s) {
        return None;
    }
    let laid = sec::laid(s);
    let id = laid.entries.iter().find_map(|e| match e {
        Entry::Section(section, tabs) if tabs.iter().any(|&i| s.tabs.get(i).is_some_and(|t| t.id == session)) => Some(section.id.as_str()),
        _ => None,
    })?;
    s.kernel.slots.untracked(&sec::LIVE).rects.borrow().get(&format!("block:{id}")).copied()
}

/// The prompt held over the conversation's own folder in the side bar (the section listing `tabs`):
/// its words, for the preview row the section shows while the copy hovers it.
pub(crate) fn preview_in<'a>(s: &'a App, tabs: &[usize]) -> Option<&'a str> {
    let State::Held(h) = s.kernel.slots.untracked(&LIFT) else { return None };
    let own = tabs.iter().any(|&i| s.tabs.get(i).is_some_and(|t| t.id == h.session));
    (h.over == Over::Side && own).then_some(h.text.as_str())
}

/// Changes only when the preview row appears or goes, so the side bar's cached list rebuilds then
/// and not on every pointer move.
pub(crate) fn preview_stamp(s: &App) -> bool {
    matches!(s.kernel.slots.untracked(&LIFT), State::Held(h) if h.over == Over::Side)
}

/// The lifted copy's box and where the pointer holds it, so it stays under the pointer however tall
/// the block it came from: the copy is at most 420 x 140 pt and the pointer keeps its place along it
/// (a grip, which is only a handle, holds the copy by its top-left corner).
fn copy_box(kind: LiftKind, d: &Drag) -> ([f32; 2], [f32; 2]) {
    if kind == LiftKind::Grip {
        return ([360.0, 64.0], [24.0, 20.0]);
    }
    let size = [d.w.clamp(96.0, 420.0), d.h.clamp(36.0, 140.0)];
    let x = if d.w > size[0] { d.x / d.w * size[0] } else { d.x };
    let y = if d.h > size[1] { d.y.min(28.0) } else { d.y };
    (size, [x.clamp(0.0, size[0]), y.clamp(0.0, size[1])])
}

/// A held prompt's gesture (`TimelineHost::message_lift`).
pub(crate) fn on_gesture(s: &mut App, session: &str, id: &str, text: &str, kind: LiftKind, d: &mut Drag, tx: &mut Tx) {
    let reply = kind != LiftKind::Prompt;
    let at = d.window_point();
    let ev = match d.phase {
        Phase::Down => {
            let (size, grab) = copy_box(kind, d);
            Event::Lifted { session: session.to_owned(), id: id.to_owned(), reply, text: text.to_owned(), size, grab, at, side: side_zone(s, session) }
        }
        Phase::Move => Event::Moved { at },
        Phase::Up => Event::Dropped { at, cancelled: d.cancelled(), now: Instant::now() },
    };
    tx.instant();
    if let Effect::Fork { session, id, reply } = step(s.kernel.slots.get_mut(&LIFT), ev) {
        let _ = if reply { fork_after(s, &session, &id, tx) } else { s.fork_from(&session, &id, tx) };
    }
}

/// Forks `session` keeping reply `reply`: before the user prompt that follows it, or whole when it
/// closes the conversation. (The server forks only up to a boundary, never past a given message.)
fn fork_after(s: &mut App, session: &str, reply: &str, tx: &mut Tx) -> bool {
    use opencode_kit::model::Message;
    s.unpack_all_cold(session);
    let next = s.transcripts.get(session).and_then(|t| {
        let at = t.messages.iter().position(|m| matches!(m, Message::Assistant(a) if a.id == reply))?;
        Some(t.messages[at + 1..].iter().find_map(|m| match m {
            Message::User { id, .. } => Some(id.clone()),
            _ => None,
        }))
    });
    match next {
        Some(Some(user)) => s.fork_from(session, &user, tx),
        Some(None) => s.fork_whole(session, tx),
        None => false,
    }
}

/// The pop's end: a timer event, polled once a frame while a pop plays.
fn poll(s: &mut App) -> bool {
    let over = matches!(s.kernel.slots.get(&LIFT), State::Popping(p) if p.since.elapsed().as_secs_f32() >= POP_SECS);
    if over {
        step(s.kernel.slots.get_mut(&LIFT), Event::PopEnded);
    }
    over
}

pub struct LiftFeature;

impl Feature<App> for LiftFeature {
    fn id(&self) -> &'static str {
        "feature.message_lift"
    }

    fn register(&self, builder: &mut KernelBuilder<App>) {
        builder.register_slot(&LIFT);
        builder.register_overlay(OverlayRegistration::<App>::new(OVERLAY_ID).with_render(crate::overlays::layer::FLOATING_CHROME, |s, cx| {
            let p = crate::palette::pal(s.dark(cx));
            view::overlay(s, &p)
        }));
        builder.schedule(crate::tick::stage::INGEST_LOCAL, "session.message_lift", |s, _, _| poll(s));
    }
}
