//! Achievements (Cengokill's fork, no counterpart in the official app): what can be earned, what
//! was counted so far, and which achievements the tree shows.
//!
//! The host reports what happens as [`Signal`]s; [`Record::step`] counts them and returns the
//! achievements they earn. Nothing here reads a server or a file: the host loads and saves the
//! [`Record`], which never leaves this computer.

#![forbid(unsafe_code)]

mod attached;
mod catalog;
pub mod icons;
mod meter;
mod record;
mod search;
mod signal;
mod table;
mod talk;
mod track;
mod tree;
mod words;

pub use attached::{Attached, attached};
pub use catalog::{Achievement, Branch, Goal, Grade, RANKS, Rank, Rule, all, find, parent, rank, total_points};
pub use meter::Meter;
pub use record::Record;
pub use search::{Search, SearchEffect, SearchEvent, search};
pub use signal::{Edit, End, Now, Plan, Sent, Signal};
pub use track::Live;
pub use tree::{Layout, Node, Seen, hidden, layout, seen, tally};
pub use words::{is_test_command, mentions_not_found, tests_passed, thanks};
