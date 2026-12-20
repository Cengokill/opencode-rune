//! A deleted session leaves its tab and the archived list at once, not only when its server has
//! deleted it, which is after the undo toast (issue #15). As Archive does, what it left is kept:
//! Undo, or a delete the server refuses, puts it back.

use opencode_kernel::Slot;
use opencode_kit::model::SessionInfo;
use opencode_kit::servers::ServerKey;
use rune::Tx;

use crate::archive_trail::TabWas;
use crate::{App, Route};

/// What one session awaiting its delete showed as.
pub struct Gone {
    server: ServerKey,
    id: String,
    was: TabWas,
    /// Its place in the archived list, if it was in it.
    filed: Option<(usize, SessionInfo)>,
}

pub static DELETED: Slot<Vec<Gone>> = Slot::new();

/// Sessions `ids` of `server` (a session and its subagents) were just taken off the list: their
/// tabs close, and the open page moves off them.
pub(crate) fn hide(s: &mut App, server: &ServerKey, ids: &[String], tx: &mut Tx) {
    let open = match &*s.route {
        Route::Session { id, server: on } if on == server && !s.settings_open() && ids.contains(id) => Some(id.clone()),
        _ => None,
    };
    let current = s.current_tab();
    let mut gone = Vec::new();
    // The tabs to close, and whether each is the page's.
    let mut tabs = Vec::new();
    for id in ids {
        let uid = s.tabs.iter().find(|t| !t.is_draft() && t.is(server, id)).map(crate::tabs::Tab::uid);
        let shown = open.as_deref() == Some(id.as_str()) || (uid.is_some() && uid == current);
        let was = match (shown, &uid) {
            (true, _) => TabWas::Shown,
            (false, Some(_)) => TabWas::Behind,
            (false, None) => TabWas::Absent,
        };
        let filed = s.sidebar_inbox.archives.get_mut(server).and_then(|a| {
            let at = a.list.iter().position(|a| a.id == id.as_str())?;
            Some((at, a.list.remove(at)))
        });
        if let Some(uid) = uid {
            tabs.push((uid, shown));
        }
        if was != TabWas::Absent || filed.is_some() {
            gone.push(Gone { server: server.clone(), id: id.clone(), was, filed });
        }
    }
    let successor = open.is_some().then(|| s.pick_inbox_successor(server, ids)).flatten();
    if let Some(next) = &successor {
        // Open the successor before closing the deleted tab (`opencode#66558`).
        s.open_inbox_session(next, tx);
    }
    // With its tab among them, closing it picks the next page; without, nothing else would.
    if open.is_some() && successor.is_none() && !tabs.iter().any(|(_, shown)| *shown) {
        s.go_home(tx);
    }
    // Tabs behind the page first, so the page's next tab is none of them.
    tabs.sort_by_key(|(_, shown)| *shown);
    for (uid, _) in tabs {
        crate::tabs::strip_motion::close(s, &uid, tx);
    }
    if !gone.is_empty() {
        s.kernel.slots.get_mut(&DELETED).append(&mut gone);
    }
}

/// Sessions `ids` of `server` are listed again: each shows as it did before [`hide`].
pub(crate) fn restore(s: &mut App, server: &ServerKey, ids: &[String], tx: &mut Tx) {
    for entry in take(s, server, ids).into_iter().rev() {
        if let Some((at, info)) = entry.filed {
            let list = &mut s.sidebar_inbox.archives.entry(entry.server.clone()).or_default().list;
            if !list.iter().any(|a| a.id == info.id) {
                list.insert(at.min(list.len()), info);
            }
        }
        crate::tabs::strip_motion::restore(s, &entry.server, &entry.id, entry.was, tx);
    }
}

/// `server` deleted `ids`: nothing of theirs comes back.
pub(crate) fn forget(s: &mut App, server: &ServerKey, ids: &[String]) {
    drop(take(s, server, ids));
}

fn take(s: &mut App, server: &ServerKey, ids: &[String]) -> Vec<Gone> {
    let theirs = |g: &Gone| g.server == *server && ids.contains(&g.id);
    if !s.kernel.slots.untracked(&DELETED).iter().any(theirs) {
        return Vec::new();
    }
    let all = s.kernel.slots.get_mut(&DELETED);
    let (taken, kept): (Vec<Gone>, Vec<Gone>) = std::mem::take(all).into_iter().partition(theirs);
    *all = kept;
    taken
}
