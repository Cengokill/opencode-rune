//! Counting signals: what each one adds to the record, and what is followed of a run meanwhile.

use rustc_hash::FxHashMap;

use crate::meter::Meter;
use crate::record::{DAY_MS, Record};
use crate::signal::{Edit, End, Now, Plan, Sent, Signal};
use crate::talk::{hash, insert};
use crate::words;

const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
/// A new session shows a moment after its run starts: this much unwatched still counts as all of it.
const SETTLE: i64 = 2 * SECOND;
/// Runs and messages followed at once; past it the app is not counting a person's work.
const FOLLOWED: usize = 256;

/// A run at work.
#[derive(Debug)]
struct Run {
    root: bool,
    started: i64,
    added: u64,
    removed: u64,
    files: Vec<u32>,
    visits: u64,
}

/// A message sent whose run has not ended.
#[derive(Clone, Copy, Debug)]
struct Pending {
    at: i64,
    chars: usize,
}

/// What is followed while the app runs, and forgotten with it.
#[derive(Debug, Default)]
pub struct Live {
    runs: FxHashMap<u32, Run>,
    sent: FxHashMap<u32, Pending>,
    /// The session whose message was just undone.
    undone: Option<u32>,
    /// When a reply last finished.
    finished: i64,
}

impl Record {
    /// Counts `signal`; the achievements it earned, by their place in [`crate::all`].
    pub fn step(&mut self, live: &mut Live, signal: Signal<'_>, now: Now) -> Vec<usize> {
        match signal {
            Signal::Here => self.here(now),
            Signal::Did(id) => self.did(id),
            Signal::Sent(sent) => self.sent(live, &sent, now),
            Signal::Created => self.add(Meter::Talks, 1),
            Signal::Forked { session, from } => {
                self.did("fork");
                let parent = self.talks.of(from);
                parent.forks += 1;
                let (forks, depth) = (parent.forks, parent.depth + 1);
                self.talks.of(session).depth = depth;
                self.peak(Meter::Forks, forks);
                self.peak(Meter::ForkDepth, depth);
            }
            Signal::Started { session, root } => {
                // The message a new session starts with went out before the session had a name.
                if root && let Some(sent) = live.sent.remove(&hash("")).filter(|s| now.ms - s.at < MINUTE) {
                    live.sent.entry(hash(session)).or_insert(sent);
                }
                if live.runs.len() < FOLLOWED {
                    let run = Run { root, started: now.ms, added: 0, removed: 0, files: Vec::new(), visits: 0 };
                    live.runs.insert(hash(session), run);
                }
                self.here(now);
                self.worked_on(now);
            }
            Signal::Ended { session, end, watched_ms } => self.ended(live, session, end, watched_ms, now),
            Signal::Step { session, model, input, output, cached, cache_written } => {
                if !model.is_empty() {
                    self.distinct(Meter::Models, model);
                }
                let read = input.saturating_add(cached).saturating_add(cache_written);
                let talk = self.talks.of(session);
                talk.read = talk.read.saturating_add(read);
                talk.cached = talk.cached.saturating_add(cached);
                self.add(Meter::Tokens, read.saturating_add(output));
            }
            Signal::Compacted { session, by_hand } => {
                self.did(if by_hand { "compact" } else { "auto" });
                let talk = self.talks.of(session);
                talk.compactions += 1;
                let compactions = talk.compactions;
                self.peak(Meter::Compactions, compactions);
            }
            Signal::Undone { session } => {
                live.undone = Some(hash(session));
                self.did("undo");
            }
            Signal::Redone { session } => {
                if live.undone.take() == Some(hash(session)) {
                    self.did("redo");
                }
            }
            Signal::Tool { session, name } => {
                self.did("outil");
                let tools = self.talks.of(session).tool(name);
                self.peak(Meter::Tools, tools);
            }
            Signal::Edited { session, edits } => self.edited(live, session, edits, now),
            Signal::Tests { session, passed } => {
                let talk = self.talks.of(session);
                let failures = talk.failures;
                talk.failures = if passed { 0 } else { failures + 1 };
                if passed && failures >= 1 {
                    self.did("vert");
                }
                if passed && failures >= 5 {
                    self.did("phenix");
                }
            }
            Signal::Skill { name } => {
                self.did("kungfu");
                if self.skills.contains(&hash(name)) {
                    self.distinct(Meter::OwnSkills, name);
                }
            }
            Signal::Plan { session, plan } => {
                let followed = std::mem::replace(&mut self.talks.of(session).planned, plan == Plan::Open);
                match plan {
                    Plan::Open => self.did("plan"),
                    Plan::Done if followed => self.did("etapes"),
                    Plan::Done | Plan::Dropped => {}
                }
            }
            Signal::Visited { session } => {
                if let Some(run) = live.runs.get_mut(&hash(session)) {
                    run.visits += 1;
                    self.peak(Meter::Visits, run.visits);
                }
            }
            Signal::Back { away_ms } => {
                if live.finished > now.ms - away_ms {
                    if away_ms >= 10 * MINUTE {
                        self.did("cafe");
                    }
                    if away_ms >= 60 * MINUTE {
                        self.did("sieste");
                    }
                }
            }
            Signal::Shortcut(id) => self.distinct(Meter::Shortcuts, id),
            Signal::Theme { id, provided } => {
                self.themes = provided;
                self.distinct(Meter::Themes, id);
            }
            Signal::SideQuestion => self.add(Meter::Asides, 1),
            Signal::Subagents(n) => self.peak(Meter::Subagents, n),
            Signal::McpServers(n) => self.peak(Meter::McpServers, n),
            Signal::Queued(n) => self.peak(Meter::Queued, n),
            Signal::Running(n) => self.peak(Meter::Running, n),
            Signal::Tabs(n) => self.peak(Meter::Tabs, n),
            Signal::BrickScore(n) => self.peak(Meter::BrickScore, n),
            Signal::Combo(n) => self.peak(Meter::Combo, n),
        }
        self.award(now)
    }

    /// Marks the ones whose condition holds.
    fn did_each(&mut self, conditions: &[(bool, &str)]) {
        for (_, id) in conditions.iter().filter(|(met, _)| *met) {
            self.did(id);
        }
    }

    /// The app is open now: a week since the last time is a breath of fresh air.
    fn here(&mut self, now: Now) {
        if self.last_seen > 0 && now.ms - self.last_seen >= 7 * DAY_MS {
            self.did("air");
        }
        self.last_seen = self.last_seen.max(now.ms);
        if now.day() > self.last_day {
            self.last_day = now.day();
            self.add(Meter::Days, 1);
        }
        if self.first().is_some_and(|first| now.ms - first >= 365 * DAY_MS) {
            self.did("an");
        }
    }

    fn worked_on(&mut self, now: Now) {
        let (year, month, day) = (now.local.year, now.local.month, now.local.day);
        match (month, day) {
            (4, 1) => self.did("poisson"),
            (10, 31) => self.did("citrouille"),
            (12, 24) => self.did("cadeau"),
            _ => {}
        }
        if (month, day) == easter(year) {
            self.did("oeufs");
        }
    }

    fn sent(&mut self, live: &mut Live, sent: &Sent<'_>, now: Now) {
        let text = sent.text.trim();
        let chars = text.chars().count();
        live.undone = None;
        if live.sent.len() < FOLLOWED {
            live.sent.insert(hash(sent.session), Pending { at: now.ms, chars });
        }
        self.did("hello");
        self.did_each(&[
            (sent.images > 0, "image"),
            (sent.files > 0, "fichier"),
            (sent.images + sent.files >= 5, "valise"),
            (sent.mentions > 0, "mention"),
            (sent.plans, "architecte"),
            (sent.quotes, "citer"),
            (sent.line_comment, "lynx"),
            (chars > 10_000, "roman"),
            (now.local.hour == 3, "hibou"),
            (now.local.hour == 5, "coq"),
        ]);
        if chars > 0 {
            let said = hash(text);
            if said == self.last_text {
                self.did("deja");
            }
            self.last_text = said;
        }
        if words::thanks(text) {
            self.add(Meter::Thanks, 1);
        }
        if !sent.project.is_empty() {
            self.did("projet");
            self.distinct(Meter::Projects, sent.project);
            if let Some(folder) = sent.worktree {
                self.did("worktree");
                let n = insert(self.worktrees.entry(hash(sent.project)).or_default(), hash(folder), 8);
                self.peak(Meter::Worktrees, n);
            }
        }
    }

    fn edited(&mut self, live: &mut Live, session: &str, edits: &[Edit<'_>], now: Now) {
        if edits.is_empty() {
            return;
        }
        self.did("pierre");
        let (mut added, mut removed) = (0, 0);
        for edit in edits {
            added += edit.added;
            removed += edit.removed;
            let files = self.talks.of(session).file(edit.path);
            self.peak(Meter::TalkFiles, files);
            if let Some(language) = words::language(edit.path) {
                self.distinct(Meter::Languages, language);
            }
            if edit.created && let Some(skill) = words::skill_of(edit.path) {
                self.did("forge");
                insert(&mut self.skills, hash(skill), 64);
            }
        }
        self.add(Meter::LinesAdded, added);
        let talk = self.talks.of(session);
        talk.added += added;
        talk.removed += removed;
        let cut = talk.removed.saturating_sub(talk.added);
        self.peak(Meter::TalkCut, cut);
        if let Some(run) = live.runs.get_mut(&hash(session)) {
            run.added += added;
            run.removed += removed;
            for edit in edits {
                insert(&mut run.files, hash(edit.path), 16);
            }
            if run.files.len() >= 10 && now.is_friday() && now.local.hour >= 17 {
                self.did("vendredi");
            }
        }
    }

    fn ended(&mut self, live: &mut Live, session: &str, end: End, watched_ms: i64, now: Now) {
        let id = hash(session);
        let sent = live.sent.remove(&id);
        if end == End::Stopped {
            self.did("stop");
            if sent.is_some_and(|s| now.ms - s.at < 3 * SECOND) {
                self.did("non");
            }
        }
        let Some(run) = live.runs.remove(&id).filter(|run| run.root) else { return };
        let took = now.ms - run.started;
        self.peak(Meter::ReplyMinutes, u64::try_from(took / MINUTE).unwrap_or(0));
        if sent.is_some_and(|s| s.chars == 2) && took >= 10 * MINUTE {
            self.did("ok");
        }
        if end != End::Done {
            return;
        }
        live.finished = now.ms;
        self.did("tour");
        self.peak(Meter::ReplyCut, run.removed.saturating_sub(run.added));
        let talk = self.talks.of(session);
        talk.replies += 1;
        let thrifty = talk.replies >= 10 && talk.read > 0 && talk.cached.saturating_mul(10) >= talk.read.saturating_mul(9);
        self.did_each(&[
            (took < 3 * SECOND, "fusee"),
            (took / SECOND == 42, "h42"),
            (run.files.len() == 1 && run.added.max(run.removed) == 1, "chirurgien"),
            (took >= 2 * MINUTE && watched_ms + SETTLE >= took, "zen"),
            (thrifty, "cache"),
        ]);
    }
}

/// `(month, day)` of Gregorian Easter Sunday (Meeus/Jones/Butcher).
fn easter(year: i32) -> (u32, u32) {
    let a = year.rem_euclid(19);
    let (b, c) = (year.div_euclid(100), year.rem_euclid(100));
    let (d, e) = (b.div_euclid(4), b.rem_euclid(4));
    let g = (b - (b + 8).div_euclid(25) + 1).div_euclid(3);
    let h = (19 * a + b - d - g + 15).rem_euclid(30);
    let l = (32 + 2 * e + 2 * (c / 4) - h - c % 4).rem_euclid(7);
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    ((n / 31) as u32, (n % 31 + 1) as u32)
}
