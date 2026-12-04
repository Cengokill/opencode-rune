//! The live speed beside Working: an estimate of the tokens per second the model streams, from the
//! text of its deltas (the provider counts tokens only when a step ends). It shows while text or
//! thoughts arrive and goes quiet once they stop, so a tool call shows no speed.

use std::collections::{HashMap, VecDeque};

/// How far back samples count, and how long without one before the speed is gone.
const WINDOW_MS: i64 = 2000;
const QUIET_MS: i64 = 1500;
/// Samples span at least this long before a rate is read, so one burst doesn't read as a spike.
const MIN_SPAN_MS: i64 = 400;
/// A token is about this many characters of English text.
const CHARS_PER_TOKEN: f32 = 4.0;

#[derive(Default)]
pub struct Speeds(HashMap<String, VecDeque<(i64, f32)>>);

impl Speeds {
    /// Notes `delta`'s text arriving for `session` at `now` (wall clock, milliseconds).
    pub fn feed(&mut self, session: &str, delta: &str, now: i64) {
        let tokens = delta.chars().count() as f32 / CHARS_PER_TOKEN;
        let samples = self.0.entry(session.to_owned()).or_default();
        samples.push_back((now, tokens));
        while samples.front().is_some_and(|(at, _)| now - at > WINDOW_MS) {
            samples.pop_front();
        }
    }

    /// Forgets `session`'s samples once none is recent: nothing is left to read or to wake for.
    pub fn prune(&mut self, session: &str, now: i64) {
        if self.0.get(session).and_then(|s| s.back()).is_some_and(|(at, _)| now - at > WINDOW_MS) {
            self.0.remove(session);
        }
    }

    /// Forgets `session`'s samples: its run ended.
    pub fn clear(&mut self, session: &str) {
        self.0.remove(session);
    }

    /// Whether `session` has samples to age out, so a poll is worth waking for.
    pub fn live(&self, session: &str) -> bool {
        self.0.contains_key(session)
    }

    /// The tokens per second `session` streams at `now`, rounded; none when nothing arrived for a
    /// moment or too little has to say.
    pub fn rate(&self, session: &str, now: i64) -> Option<u32> {
        let samples = self.0.get(session)?;
        let (last, _) = *samples.back()?;
        if now - last > QUIET_MS {
            return None;
        }
        let kept: Vec<_> = samples.iter().filter(|(at, _)| now - at <= WINDOW_MS).collect();
        let (first, _) = **kept.first()?;
        let span = last - first;
        if span < MIN_SPAN_MS {
            return None;
        }
        // The first sample only marks where the span starts.
        let tokens: f32 = kept.iter().skip(1).map(|(_, t)| t).sum();
        Some((tokens * 1000.0 / span as f32).round() as u32)
    }
}
