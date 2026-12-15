//! Cengokill's fork (issue #10): hold a prompt down and it lifts, then drag it to fork the
//! conversation. The bubble only reports its gesture to the host (`TimelineHost::message_lift`).

use std::time::Duration;

use rune::El;

use crate::TimelineHost;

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
    face.long_press_delay(HOLD).on_long_press_drag(move |s: &mut S, d: &mut rune::Drag, tx: &mut rune::Tx| s.message_lift(&session, &id, &kept, false, d, tx))
}

/// `face` (a delivered reply's text) reports the same gesture for the reply `id`: held, the whole
/// reply lifts and a drop forks the conversation with that reply kept.
pub(super) fn on_lift_reply<S: TimelineHost>(face: El, session: &str, id: &str, body: &str) -> El {
    if session.is_empty() {
        return face;
    }
    let (session, id) = (session.to_owned(), id.to_owned());
    let kept: String = body.chars().take(KEPT).collect();
    face.long_press_delay(HOLD).on_long_press_drag(move |s: &mut S, d: &mut rune::Drag, tx: &mut rune::Tx| s.message_lift(&session, &id, &kept, true, d, tx))
}
