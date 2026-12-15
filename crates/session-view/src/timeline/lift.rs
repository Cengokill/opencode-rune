//! Cengokill's fork (issue #10): hold a prompt down and it lifts, then drag it to fork the
//! conversation. The bubble only reports its gesture to the host (`TimelineHost::message_lift`).

use std::time::Duration;

use rune::{El, col, el, row};

use crate::palette::Pal;
use crate::TimelineHost;

/// What a held-down gesture lifted (`TimelineHost::message_lift`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiftKind {
    /// One of the user's prompts.
    Prompt,
    /// A reply, held on its own text.
    Reply,
    /// A reply, held by the grip in its left margin (the gesture's box is the grip's).
    Grip,
}

/// How long a press stays still on a prompt before it lifts.
const HOLD: Duration = Duration::from_millis(420);
/// The words the lifted copy keeps of a long prompt.
const KEPT: usize = 240;

/// `face` (a delivered prompt's bubble) reports its held-then-dragged gesture to the host.
pub(super) fn on_lift<S: TimelineHost>(face: El, session: &str, id: &str, body: &str, pending: bool) -> El {
    if pending || session.is_empty() {
        return face;
    }
    let (session, id) = (session.to_owned(), id.to_owned());
    let kept: String = body.chars().take(KEPT).collect();
    face.long_press_delay(HOLD).on_long_press_drag(move |s: &mut S, d: &mut rune::Drag, tx: &mut rune::Tx| s.message_lift(&session, &id, &kept, LiftKind::Prompt, d, tx))
}

/// How long the grip is held before the reply lifts: shorter than the text's, it is a handle.
const GRIP_HOLD: Duration = Duration::from_millis(120);
/// The grip's box, in points.
const GRIP: [f32; 2] = [16.0, 24.0];
/// The gap between the grip and the text.
const GAP: f32 = 10.0;

/// `face` (a delivered reply's text) reports the same gesture for the reply `id`: held, the whole
/// reply lifts and a drop forks the conversation with that reply kept. A grip of six dots shows in
/// the left margin on hover, and lifts it sooner.
pub(super) fn on_lift_reply<S: TimelineHost>(face: El, p: &Pal, session: &str, id: &str, body: &str) -> El {
    if session.is_empty() {
        return face;
    }
    let (session, id) = (session.to_owned(), id.to_owned());
    let kept: String = body.chars().take(KEPT).collect();
    let (grip_session, grip_id, grip_kept) = (session.clone(), id.clone(), kept.clone());
    let dot = || el().size(3.0, 3.0).radius(1.5).fill(p.icon_muted);
    let column = || col().gap(3.0).child(dot()).child(dot()).child(dot());
    let grip = row()
        .key("lift-grip")
        .size(GRIP[0], GRIP[1])
        .gap(3.0)
        .center()
        .radius(4.0)
        .hover(p.hover)
        .child(column())
        .child(column())
        .long_press_delay(GRIP_HOLD)
        .on_long_press_drag(move |s: &mut S, d: &mut rune::Drag, tx: &mut rune::Tx| s.message_lift(&grip_session, &grip_id, &grip_kept, LiftKind::Grip, d, tx));
    // The slot fills the block's whole left margin, grip included, so the pointer never leaves the
    // hover group on its way from the text to the grip (the gap between them is part of it).
    let grip = row()
        .key("lift-grip-slot")
        .pin(Some(-(GRIP[0] + GAP)), Some(0.0), None, Some(0.0))
        .w(GRIP[0] + GAP)
        .fill(rune::Color::TRANSPARENT)
        .child(crate::style::hover_reveal(grip));
    face.long_press_delay(HOLD)
        .on_long_press_drag(move |s: &mut S, d: &mut rune::Drag, tx: &mut rune::Tx| s.message_lift(&session, &id, &kept, LiftKind::Reply, d, tx))
        .hover_group()
        .child(grip)
}
