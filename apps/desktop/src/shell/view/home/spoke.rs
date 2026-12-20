//! Cengokill's fork: the time a conversation last spoke, at the end of its home row.

use rune::{El, text};
use opencode_ui::palette::Pal;
use opencode_kit::model::SessionInfo;

use super::HOME;

/// Cengokill's fork (`HomeSessionTime`, `home/sessions/view.tsx`): when the conversation last spoke, either
/// way. `updated` moves when a prompt is admitted and `idle` when its reply lands, so neither alone is
/// the last message. A fixed `dd/mm/yyyy hh:mm:ss` on a 24-hour clock keeps a column of them comparable.
pub(super) fn at(p: &Pal, ses: &SessionInfo) -> El {
    let t = rune::LocalTime::at(ses.updated.max(ses.idle.unwrap_or(0)));
    let at = format!("{:02}/{:02}/{} {:02}:{:02}:{:02}", t.day, t.month, t.year, t.hour, t.minute, t.second);
    text(at).key("time").font(HOME.features("\"tnum\"")).color(p.muted).single_line()
}
