//! What the page shows of a branch as achievements are earned.

#![allow(clippy::unwrap_used)]

use super::*;
use crate::catalog::find;

const NOW: i64 = 1_800_000_000_000;

fn at(id: &str) -> usize {
    find(id).unwrap()
}

#[test]
fn with_nothing_earned_roots_are_open_and_the_rest_is_fogged() {
    let record = Record::default();
    assert_eq!(seen(&record, at("hello")), Seen::Open);
    assert_eq!(seen(&record, at("projet")), Seen::Glimpse);
    assert_eq!(seen(&record, at("projets5")), Seen::Fog);
    assert_eq!(seen(&record, at("hibou")), Seen::Secret);
}

#[test]
fn earning_a_parent_opens_its_children() {
    let record = Record::sample(&["hello"], &[], NOW);
    assert_eq!(seen(&record, at("hello")), Seen::Earned);
    assert_eq!(seen(&record, at("projet")), Seen::Open);
    assert_eq!(seen(&record, at("projets5")), Seen::Glimpse);
}

#[test]
fn the_tally_counts_secrets_and_extras_only_once_earned() {
    let empty = Record::default();
    let (have, want) = tally(&empty, Branch::Agents);
    assert_eq!(have, 0);
    let extras = crate::catalog::all().iter().filter(|a| a.branch == Branch::Agents && a.extra).count();
    let all_agents = crate::catalog::all().iter().filter(|a| a.branch == Branch::Agents).count();
    assert_eq!(want, all_agents - extras);

    let secrets = tally(&empty, Branch::Secrets);
    let visible = crate::catalog::all().iter().filter(|a| a.branch == Branch::Secrets && !a.secret).count();
    assert_eq!(secrets, (0, visible));
    assert_eq!(tally(&Record::sample(&["curieux", "hibou"], &[], NOW), Branch::Secrets), (2, visible + 1));
}

#[test]
fn the_layout_puts_a_parent_before_its_children_one_column_left() {
    let layout = layout(&Record::sample(&["hello", "projet"], &[], NOW), Branch::Start);
    assert!(!layout.nodes.is_empty());
    assert_eq!(layout.nodes[0].at, at("hello"));
    for node in &layout.nodes {
        if let Some(up) = node.up {
            assert!(up < layout.nodes.len());
            assert_eq!(layout.nodes[up].column + 1.0, node.column);
        }
        assert!(node.row >= 0.0 && node.row < layout.rows);
    }
    assert!(layout.nodes.iter().all(|n| !matches!(n.seen, Seen::Fog | Seen::Secret)));
}
