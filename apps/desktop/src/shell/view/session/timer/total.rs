//! Cengokill's fork (issue #13): every turn's response time added up, in a pill left of the last
//! turn's.
//!
//! The transcript holds only the history's tail, so the whole history's times are read once from
//! the server (`opencode_kit::session_times`), then kept current from the transcript. The official
//! app shows no such total.

#[cfg(feature = "perf-monitor")]
use std::mem::size_of;

use opencode_kernel::Slot;
use opencode_kit::model::{self, Message, Transcript};
use opencode_kit::session_times::{Compacted, History, TurnTime};
use opencode_ui::palette::Pal;
use rune::{El, Tracked, Tx};
use rustc_hash::FxHashMap;

use super::Clock;
use crate::{App, Route};

pub(crate) static TOTALS: Slot<Totals> = Slot::new();

/// The totals of the sessions whose transcript is held.
#[derive(Default)]
pub(crate) struct Totals {
    sessions: FxHashMap<String, State>,
    shown: Option<String>,
}

impl Totals {
    #[cfg(feature = "perf-monitor")]
    pub(crate) fn retained_bytes(&self) -> usize {
        let turns: usize = self.sessions.iter().map(|(id, state)| id.capacity() + state.heap_bytes()).sum();
        turns + self.sessions.capacity() * size_of::<(String, State)>()
    }
}

/// The transcript the kept turns were last brought up to: its structure, and whether it worked.
type Stamp = (u64, bool);

enum State {
    /// `failures` reads in a row failed before this one.
    Reading { failures: u32 },
    Known { history: History, seen: Option<Stamp> },
    /// Read again at `retry_at` (the frame clock, seconds): at launch the server may not answer yet.
    Failed { failures: u32, retry_at: f64 },
}

/// The wait after `failures` earlier failed reads: 1 s, doubling up to 30 s.
fn retry_delay(failures: u32) -> f64 {
    f64::from((1u32 << failures.min(5)).min(30))
}

enum Event {
    /// The session is shown again.
    Reshown,
    Read { history: Option<History>, now: f64 },
    /// The time passed, for a failed read.
    Tick { now: f64 },
    Changed { tail: Tail, stamp: Stamp },
}

enum Effect {
    None,
    Read,
}

impl State {
    fn step(&mut self, event: Event) -> Effect {
        match (&mut *self, event) {
            (Self::Failed { .. }, Event::Reshown) => {
                *self = Self::Reading { failures: 0 };
                return Effect::Read;
            }
            (&mut Self::Failed { failures, retry_at }, Event::Tick { now }) if now >= retry_at => {
                *self = Self::Reading { failures };
                return Effect::Read;
            }
            (Self::Reading { .. }, Event::Read { history: Some(history), .. }) => *self = Self::Known { history, seen: None },
            (&mut Self::Reading { failures }, Event::Read { history: None, now }) => {
                *self = Self::Failed { failures: failures.saturating_add(1), retry_at: now + retry_delay(failures) };
            }
            (Self::Known { history, seen }, Event::Changed { tail, stamp }) => {
                tail.merge_into(history);
                *seen = Some(stamp);
            }
            _ => {}
        }
        Effect::None
    }

    #[cfg(feature = "perf-monitor")]
    fn heap_bytes(&self) -> usize {
        match self {
            Self::Known { history, .. } => {
                history.turns.capacity() * size_of::<TurnTime>()
                    + history.compactions.capacity() * size_of::<Compacted>()
                    + history.compactions.iter().map(|c| c.id.capacity()).sum::<usize>()
            }
            Self::Reading { .. } | Self::Failed { .. } => 0,
        }
    }
}

/// The turns the loaded transcript holds, and the last step ending before its first prompt (a long
/// turn whose prompt is no longer loaded).
#[derive(Default)]
struct Tail {
    lead: i64,
    turns: Vec<TurnTime>,
    compactions: Vec<Compacted>,
}

impl Tail {
    fn read(t: &Transcript) -> Self {
        let mut tail = Self::default();
        // Whether a step still belongs to the last prompt: a shell command (`!`) ends its turn.
        let mut open = true;
        for m in &t.messages {
            match m {
                Message::User { id, .. } => {
                    let sent = model::user_created(id);
                    open = sent.is_some();
                    tail.turns.extend(sent.map(|sent| TurnTime { sent, done: 0 }));
                }
                Message::Note { .. } => open = false,
                Message::Assistant(a) if open => {
                    let Some(done) = a.completed.get() else { continue };
                    match tail.turns.last_mut() {
                        Some(turn) => turn.done = done,
                        None => tail.lead = done,
                    }
                }
                Message::Compaction(c) if c.status == model::CompactionStatus::Completed => {
                    tail.compactions.push(Compacted { id: c.id.clone(), at: c.created });
                }
                _ => {}
            }
        }
        tail
    }

    /// The transcript speaks for everything from its first prompt on, a committed revert included.
    fn merge_into(self, history: &mut History) {
        let turns = &mut history.turns;
        if let Some(first) = self.turns.first() {
            turns.truncate(turns.partition_point(|t| t.sent < first.sent));
            history.compactions.retain(|c| c.at < first.sent);
        }
        // Before the first loaded prompt the history may hold the same ones.
        for c in self.compactions {
            if !history.compactions.iter().any(|known| known.id == c.id) {
                history.compactions.push(c);
            }
        }
        if let Some(last) = turns.last_mut() {
            last.done = last.done.max(self.lead);
        }
        turns.extend(self.turns);
    }
}

/// Time covered by `turns` (oldest first) sent before `cutoff`, a stretch two prompts share counted
/// once, and where the last one ends.
fn covered(turns: &[TurnTime], cutoff: i64) -> (i64, i64) {
    turns.iter().take_while(|t| t.sent < cutoff).filter(|t| t.done > t.sent).fold((0, 0), |(total, end), t| {
        (total + (t.done - t.sent.max(end)).max(0), end.max(t.done))
    })
}

const RETRY_WAKE_KEY: rune::WakeKey = rune::WakeKey::new(0x544f_5441_4c52_4554);

/// Runs every tick: reads the shown session's history once, again after a failure, and keeps the
/// read ones current.
pub(crate) fn sync(s: &mut App, tx: &mut Tx) -> bool {
    let shown = match &*s.route {
        Route::Session { id, .. } if !s.narrow() => s.displayed_session(id).map(str::to_owned),
        _ => None,
    };
    let transcripts = Tracked::untracked(&s.transcripts);
    let shown = shown.filter(|id| transcripts.contains_key(id));
    let totals = s.kernel.slots.untracked(&TOTALS);
    let reshown = totals.shown != shown;
    let unread = shown.as_ref().is_some_and(|id| !totals.sessions.contains_key(id));
    let gone: Vec<String> = totals.sessions.keys().filter(|id| !transcripts.contains_key(*id)).cloned().collect();
    let changed: Vec<(String, Tail, Stamp)> = totals
        .sessions
        .iter()
        .filter_map(|(id, state)| {
            let State::Known { seen, .. } = state else { return None };
            let t = transcripts.get(id)?;
            let stamp = (t.structural_rev(), s.busy(id));
            (*seen != Some(stamp)).then(|| (id.clone(), Tail::read(t), stamp))
        })
        .collect();
    let retry_at = shown.as_ref().and_then(|id| match totals.sessions.get(id) {
        Some(&State::Failed { retry_at, .. }) => Some(retry_at),
        _ => None,
    });
    let due = retry_at.is_some_and(|at| tx.clock() >= at);
    if !reshown && !unread && !due && gone.is_empty() && changed.is_empty() {
        if let Some(at) = retry_at {
            tx.wake_at_key(RETRY_WAKE_KEY, at);
        }
        return false;
    }
    let now = tx.clock();

    let totals = s.kernel.slots.get_mut(&TOTALS);
    for id in &gone {
        totals.sessions.remove(id);
    }
    if totals.sessions.capacity() > totals.sessions.len() * 2 + 16 {
        totals.sessions.shrink_to_fit();
    }
    for (id, tail, stamp) in changed {
        if let Some(state) = totals.sessions.get_mut(&id) {
            state.step(Event::Changed { tail, stamp });
        }
    }
    totals.shown.clone_from(&shown);
    let read = shown.filter(|id| match totals.sessions.get_mut(id) {
        Some(state) => {
            let event = if reshown { Event::Reshown } else { Event::Tick { now } };
            matches!(state.step(event), Effect::Read)
        }
        None => {
            totals.sessions.insert(id.clone(), State::Reading { failures: 0 });
            true
        }
    });
    if let Some(id) = read {
        fetch(s, id, now);
    }
    true
}

fn fetch(s: &mut App, id: String, now: f64) {
    let key = (*crate::servers::runtime::active(s)).clone();
    let Some(server) = crate::plugin_host::services::session_peer::live_server(s, &key) else {
        return arrived(s, &id, None, now);
    };
    let deliver = s.deliverer();
    let job = id.clone();
    let spawned = rune::task::spawn("session-total", move || {
        let history = opencode_kit::async_task::block_on_fast(server.history_times(&job)).ok();
        deliver(Box::new(move |s: &mut App, tx: &mut Tx| {
            arrived(s, &job, history, tx.clock());
            // The next tick arms the retry of a failed read.
            tx.wake_at_key(RETRY_WAKE_KEY, tx.clock());
        }));
    });
    if spawned.is_err() {
        arrived(s, &id, None, now);
    }
}

fn arrived(s: &mut App, id: &str, history: Option<History>, now: f64) {
    if let Some(state) = s.kernel.slots.get_mut(&TOTALS).sessions.get_mut(id) {
        state.step(Event::Read { history, now });
    }
}

/// The read history of session `shown`, and the moment from which a staged revert hides it.
fn known<'a>(s: &'a App, shown: &str) -> Option<(&'a History, i64)> {
    let State::Known { history, .. } = s.kernel.slots.get(&TOTALS).sessions.get(shown)? else { return None };
    let t = Tracked::untracked(&s.transcripts).get(shown)?;
    let revert = s.session_untracked(shown).and_then(|i| i.revert());
    let cutoff = t.messages[t.visible_len(revert)..]
        .iter()
        .find_map(|m| match m {
            Message::User { id, .. } => model::user_created(id),
            _ => None,
        })
        .unwrap_or(i64::MAX);
    Some((history, cutoff))
}

/// How many compactions succeeded before `cutoff`.
fn compacted(history: &History, cutoff: i64) -> usize {
    history.compactions.iter().filter(|c| c.at < cutoff).count()
}

/// How many times the session was compacted, left of the total; none before the first.
pub(in crate::shell::view) fn compactions_pill(s: &App, p: &Pal, id: &str) -> Option<El> {
    let shown = s.displayed_session(id)?;
    let (history, cutoff) = known(s, shown)?;
    let count = compacted(history, cutoff);
    if count == 0 {
        return None;
    }
    let inputs = (super::look(p), count);
    Some(rune::region_with(format!("session-compactions-{id}"), inputs, move || {
        super::capsule(
            p,
            "session-compactions",
            opencode_i18n::t!("rune.session.compactions"),
            opencode_i18n::t!("rune.session.compactions.help"),
            Some(&opencode_feature_achievements::icons::PACKAGE),
            opencode_i18n::integer(count as i64).to_string(),
        )
    }))
}

/// The pill, once the history is read and some reply took time.
pub(in crate::shell::view) fn pill(s: &App, p: &Pal, id: &str) -> Option<El> {
    let shown = s.displayed_session(id)?;
    let (history, cutoff) = known(s, shown)?;
    let (ms, end) = covered(&history.turns, cutoff);
    let since = match super::clock(s, id) {
        Clock::Running { since } => Some(since.max(end)),
        Clock::Settled { .. } | Clock::Hidden => None,
    };
    if ms == 0 && since.is_none() {
        return None;
    }
    let inputs = (super::look(p), ms, since);
    Some(rune::region_with(format!("session-total-{id}"), inputs, move || {
        let secs = match since {
            Some(since) => (ms + (s.now_second_ms() - since).max(0)) / 1000,
            None => (ms as f64 / 1000.0).round() as i64,
        };
        super::capsule(
            p,
            "session-total",
            opencode_i18n::t!("rune.session.timer.total"),
            opencode_i18n::t!("rune.session.timer.total.help"),
            None,
            format!("Σ {}", super::label(secs)),
        )
    }))
}

#[cfg(test)]
#[path = "total_tests.rs"]
mod tests;
