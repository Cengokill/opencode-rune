//! What was earned and counted so far, as it is saved.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::catalog::{Achievement, Branch, Goal, Grade, Rule, all, find, parent};
use crate::meter::Meter;
use crate::signal::Now;
use crate::talk::{Talks, hash, insert};

/// When achievements arrived (17 December 2026); whoever earns one in the month after is a pioneer.
const ARRIVAL_MS: i64 = 1_797_465_600_000;
pub(crate) const DAY_MS: i64 = 86_400_000;
/// Different values remembered of one meter, past the most any achievement asks for.
const SET: usize = 128;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Record {
    /// When each achievement was earned, by id.
    got: BTreeMap<String, i64>,
    /// Conditions met before their parent was earned.
    ready: BTreeSet<String>,
    counts: BTreeMap<String, u64>,
    sets: BTreeMap<String, Vec<u32>>,
    pub(crate) talks: Talks,
    /// Skills created here.
    pub(crate) skills: Vec<u32>,
    /// The worktrees with a session, by project.
    pub(crate) worktrees: BTreeMap<u32, Vec<u32>>,
    /// The last day counted, in days since 1970.
    pub(crate) last_day: i64,
    /// When the app was last known to be open.
    pub(crate) last_seen: i64,
    /// The last message sent.
    pub(crate) last_text: u32,
    /// Built-in themes there are.
    pub(crate) themes: u64,
}

impl Record {
    /// When achievement `at` was earned.
    pub fn earned(&self, at: usize) -> Option<i64> {
        all().get(at).and_then(|a| self.got.get(a.id)).copied()
    }

    /// How many achievements are earned, of the ones the app still has.
    pub fn earned_count(&self) -> usize {
        self.got.keys().filter(|id| find(id).is_some()).count()
    }

    pub fn points(&self) -> u32 {
        all().iter().filter(|a| self.got.contains_key(a.id)).map(|a| a.grade.points()).sum()
    }

    /// The one of `branch` earned last.
    pub fn latest(&self, branch: Branch) -> Option<usize> {
        self.latest_of(|a| a.branch == branch)
    }

    fn latest_of(&self, of: impl Fn(&Achievement) -> bool) -> Option<usize> {
        let find = |id: &str| find(id).filter(|&at| of(&all()[at]));
        self.got.iter().filter_map(|(id, ms)| Some((ms, find(id)?))).max().map(|(_, at)| at)
    }

    /// How far achievement `at` is and what it asks for, when it can be counted.
    pub fn progress(&self, at: usize) -> Option<(u64, u64)> {
        let (have, want) = self.measure(at)?;
        (want > 1).then_some((have.min(want), want))
    }

    fn measure(&self, at: usize) -> Option<(u64, u64)> {
        let a = all().get(at)?;
        match a.goal {
            Goal::Once | Goal::Rule(Rule::Branch) => None,
            // Every built-in theme, however many this version has.
            Goal::Reach(Meter::Themes, want) if a.grade == Grade::Challenge => {
                Some((self.value(Meter::Themes), if self.themes > 0 { self.themes } else { want }))
            }
            Goal::Reach(meter, want) => Some((self.value(meter), want)),
            Goal::Rule(rule) => Some(self.tally(|i| {
                let other = &all()[i];
                i != at && !other.extra && other.grade != Grade::Feat && (rule == Rule::Everything || !other.secret)
            })),
        }
    }

    fn value(&self, meter: Meter) -> u64 {
        self.counts.get(meter.key()).copied().unwrap_or(0)
    }

    fn tally(&self, of: impl Fn(usize) -> bool) -> (u64, u64) {
        all()
            .iter()
            .enumerate()
            .filter(|(i, _)| of(*i))
            .fold((0, 0), |(have, want), (_, a)| (have + u64::from(self.got.contains_key(a.id)), want + 1))
    }

    fn met(&self, at: usize) -> bool {
        let a = &all()[at];
        match a.goal {
            Goal::Once => self.ready.contains(a.id),
            // The branch of secrets holds this very achievement, so another one it is.
            Goal::Rule(Rule::Branch) => Branch::ALL.iter().any(|&b| b != Branch::Secrets && self.complete(b)),
            _ => self.measure(at).is_some_and(|(have, want)| have >= want),
        }
    }

    /// Whether every achievement of `branch` is earned, extras aside. Only the branch of secrets hides any.
    fn complete(&self, branch: Branch) -> bool {
        let (have, want) = self.tally(|i| all()[i].branch == branch && !all()[i].extra);
        have == want
    }

    /// Whether `at`, just earned, is the last one of its branch.
    pub fn completes(&self, at: usize) -> bool {
        all().get(at).is_some_and(|a| {
            self.complete(a.branch) && self.latest_of(|other| other.branch == a.branch && !other.extra) == Some(at)
        })
    }

    /// Marks the condition of achievement `id` met.
    pub(crate) fn did(&mut self, id: &str) {
        if !self.got.contains_key(id) && !self.ready.contains(id) && find(id).is_some() {
            self.ready.insert(id.to_owned());
        }
    }

    pub(crate) fn add(&mut self, meter: Meter, n: u64) {
        let value = self.value(meter).saturating_add(n);
        self.counts.insert(meter.key().to_owned(), value);
    }

    /// Raises `meter` to `n` if it is lower.
    pub(crate) fn peak(&mut self, meter: Meter, n: u64) {
        if n > self.value(meter) {
            self.counts.insert(meter.key().to_owned(), n);
        }
    }

    /// Counts `value` once.
    pub(crate) fn distinct(&mut self, meter: Meter, value: &str) {
        let size = insert(self.sets.entry(meter.key().to_owned()).or_default(), hash(value), SET);
        self.peak(meter, size);
    }

    /// When the first achievement was earned.
    pub(crate) fn first(&self) -> Option<i64> {
        self.got.values().min().copied()
    }

    /// Earns every achievement whose condition is met and whose parent is earned, the parents
    /// first, so one can bring several.
    pub(crate) fn award(&mut self, now: Now) -> Vec<usize> {
        let mut earned = Vec::new();
        loop {
            let before = earned.len();
            for (at, a) in all().iter().enumerate() {
                let open = parent(at).is_none_or(|up| self.got.contains_key(all()[up].id));
                if open && !self.got.contains_key(a.id) && self.met(at) {
                    self.ready.remove(a.id);
                    self.got.insert(a.id.to_owned(), now.ms);
                    earned.push(at);
                }
            }
            if earned.len() == before {
                return earned;
            }
            if now.ms < ARRIVAL_MS + 30 * DAY_MS {
                self.did("fondateur");
            }
        }
    }

    /// A record with `ids` earned a day apart and `counts` reached, for the app's stories.
    pub fn sample(ids: &[&str], counts: &[(Meter, u64)], now_ms: i64) -> Self {
        let mut record = Self::default();
        for (id, days) in ids.iter().zip((1..=ids.len() as i64).rev()) {
            record.got.insert((*id).to_owned(), now_ms - days * DAY_MS);
        }
        for (meter, n) in counts {
            record.peak(*meter, *n);
        }
        record
    }
}
