//! What the page shows of a branch: which achievements are in sight, and where each one sits.

use crate::catalog::{Branch, all, parent};
use crate::record::Record;

/// How much of an achievement the page gives away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seen {
    Earned,
    /// The next ones to earn: named, with their condition.
    Open,
    /// One step further: a shape with no name.
    Glimpse,
    /// Not drawn, only counted.
    Fog,
    /// A secret not earned: not drawn, counted apart.
    Secret,
}

impl Seen {
    /// Whether the page gives its name and condition.
    pub fn named(self) -> bool {
        matches!(self, Self::Earned | Self::Open)
    }
}

pub fn seen(record: &Record, at: usize) -> Seen {
    if record.earned(at).is_some() {
        return Seen::Earned;
    }
    if all()[at].secret {
        return Seen::Secret;
    }
    let Some(up) = parent(at) else { return Seen::Open };
    if record.earned(up).is_some() {
        return Seen::Open;
    }
    match parent(up) {
        // A secret parent is not named, so neither is what follows it.
        _ if all()[up].secret => Seen::Fog,
        Some(grand) if record.earned(grand).is_none() => Seen::Fog,
        _ => Seen::Glimpse,
    }
}

/// Earned and countable achievements of `branch`: a secret or an extra counts once earned.
pub fn tally(record: &Record, branch: Branch) -> (usize, usize) {
    of(branch).fold((0, 0), |(have, want), at| match seen(record, at) {
        Seen::Earned => (have + 1, want + 1),
        Seen::Secret => (have, want),
        _ if all()[at].extra => (have, want),
        Seen::Open | Seen::Glimpse | Seen::Fog => (have, want + 1),
    })
}

/// How many achievements of `branch` the page does not draw: to come, and secret.
pub fn hidden(record: &Record, branch: Branch) -> (usize, usize) {
    of(branch).fold((0, 0), |(fog, secret), at| match seen(record, at) {
        Seen::Fog => (fog + 1, secret),
        Seen::Secret => (fog, secret + 1),
        Seen::Earned | Seen::Open | Seen::Glimpse => (fog, secret),
    })
}

fn of(branch: Branch) -> impl Iterator<Item = usize> {
    all().iter().enumerate().filter(move |(_, a)| a.branch == branch).map(|(at, _)| at)
}

/// An achievement drawn, at its column and row (rows can be halves).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub at: usize,
    pub seen: Seen,
    pub column: f32,
    pub row: f32,
    /// Where its parent is in [`Layout::nodes`].
    pub up: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    /// A parent comes before its children.
    pub nodes: Vec<Node>,
    pub columns: f32,
    pub rows: f32,
}

/// The tree of `branch` as far as it is in sight, growing to the right: the leaves one per row,
/// a parent halfway between its first and last child.
pub fn layout(record: &Record, branch: Branch) -> Layout {
    let mut out = Layout::default();
    for root in of(branch).filter(|&at| parent(at).is_none()) {
        place(record, root, None, 0.0, &mut out);
    }
    out.columns = out.nodes.iter().map(|n| n.column + 1.0).fold(0.0, f32::max);
    out
}

/// Places `at` and what follows it; its row, or `None` when it is out of sight.
fn place(record: &Record, at: usize, up: Option<usize>, column: f32, out: &mut Layout) -> Option<f32> {
    let seen = seen(record, at);
    if matches!(seen, Seen::Fog | Seen::Secret) {
        return None;
    }
    let here = out.nodes.len();
    out.nodes.push(Node { at, seen, column, row: 0.0, up });
    let mut span: Option<(f32, f32)> = None;
    for child in of(all()[at].branch).filter(|&c| parent(c) == Some(at)) {
        if let Some(row) = place(record, child, Some(here), column + 1.0, out) {
            span = Some((span.map_or(row, |(first, _)| first), row));
        }
    }
    let row = match span {
        Some((first, last)) => (first + last) / 2.0,
        None => {
            out.rows += 1.0;
            out.rows - 1.0
        }
    };
    out.nodes[here].row = row;
    Some(row)
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
