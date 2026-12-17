//! The record every window of the app shares: loaded once, saved as it changes, with the
//! achievements earned that no window has announced yet.

use std::cell::{Cell, RefCell};

use opencode_feature_achievements::{Live, Now, Record, Signal};

const GLOBAL: &str = "opencode.global.dat";
const KEY: &str = "achievements";
/// A record changed by counting alone is saved this often; an achievement saves it at once.
const SAVE_MS: i64 = 10_000;

/// Whether the record holds what the file does not.
#[derive(Clone, Copy, Debug, Default)]
enum Saved {
    #[default]
    Yes,
    /// Not since this moment.
    No { since: i64 },
}

#[derive(Default)]
struct Store {
    record: Record,
    live: Live,
    saved: Saved,
    unsaid: Vec<usize>,
}

thread_local! {
    static STORE: RefCell<Option<Store>> = const { RefCell::new(None) };
    static VERSION: Cell<u64> = const { Cell::new(0) };
}

/// Moves with the record, for the views that draw it.
pub fn version() -> u64 {
    VERSION.get()
}

fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    STORE.with_borrow_mut(|store| {
        f(store.get_or_insert_with(|| {
            // A record this version cannot read starts over rather than failing the page.
            let record = crate::storage::json(GLOBAL, KEY).and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
            Store { record, ..Store::default() }
        }))
    })
}

pub fn read<R>(f: impl FnOnce(&Record) -> R) -> R {
    with(|store| f(&store.record))
}

/// Whether a run of `session` is counted as at work.
pub fn runs(session: &str) -> bool {
    with(|store| store.live.runs(session))
}

/// Counts `signal` and keeps what it earned for [`take_unsaid`].
pub fn step(signal: Signal<'_>, now: Now) {
    with(|store| {
        let earned = store.record.step(&mut store.live, signal, now);
        if let Saved::Yes = store.saved {
            store.saved = Saved::No { since: now.ms };
        }
        if !earned.is_empty() {
            store.unsaid.extend(earned);
            save(store);
        }
    });
    VERSION.set(VERSION.get().wrapping_add(1));
}

/// Saves a record that has waited long enough; the seconds left to wait otherwise.
pub fn save_due(now_ms: i64) -> Option<f64> {
    with(|store| {
        let Saved::No { since } = store.saved else { return None };
        let left = SAVE_MS - (now_ms - since);
        if left > 0 {
            return Some(left as f64 / 1_000.0);
        }
        save(store);
        None
    })
}

fn save(store: &mut Store) {
    if let Ok(json) = serde_json::to_string(&store.record) {
        crate::storage::set(GLOBAL, KEY, json);
        store.saved = Saved::Yes;
    }
}

/// The achievements earned since the last call, for one window to announce.
pub fn take_unsaid() -> Vec<usize> {
    with(|store| std::mem::take(&mut store.unsaid))
}

pub fn has_unsaid() -> bool {
    with(|store| !store.unsaid.is_empty())
}
