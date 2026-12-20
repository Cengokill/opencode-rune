//! The catalogue's own rules: what `AGENTS.md` asks of every achievement, checked on the table.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashSet;

use crate::catalog::{Branch, Goal, Grade, RANKS, all, find, parent};

fn locale(json: &str) -> serde_json::Value {
    serde_json::from_str(json).expect("the locale is valid JSON")
}

#[test]
fn ids_are_unique() {
    let mut seen = HashSet::new();
    for a in all() {
        assert!(seen.insert(a.id), "achievement {} is listed twice", a.id);
    }
}

#[test]
fn a_parent_comes_first_and_shares_its_branch() {
    for (at, a) in all().iter().enumerate() {
        if a.parent.is_empty() {
            assert_eq!(parent(at), None, "{} is a root", a.id);
            continue;
        }
        let up = find(a.parent).unwrap_or_else(|| panic!("{} names an unknown parent {}", a.id, a.parent));
        assert!(up < at, "{} comes before its parent {}", a.id, a.parent);
        assert_eq!(all()[up].branch, a.branch, "{} and its parent {} are in different branches", a.id, a.parent);
        assert_eq!(parent(at), Some(up));
    }
}

#[test]
fn every_branch_has_one_root() {
    for branch in Branch::ALL {
        let roots = all().iter().filter(|a| a.branch == branch && a.parent.is_empty()).count();
        assert_eq!(roots, 1, "{branch:?} has {roots} roots");
    }
}

/// `AGENTS.md`: the last rank is reached with every achievement, `extra` ones aside.
#[test]
fn the_last_rank_takes_every_achievement_but_the_extra_ones() {
    let needed: u32 = all().iter().filter(|a| !a.extra).map(|a| a.grade.points()).sum();
    assert_eq!(RANKS.last().unwrap().from, needed);
}

#[test]
fn ranks_climb() {
    assert_eq!(RANKS[0].from, 0);
    for pair in RANKS.windows(2) {
        assert!(pair[0].from < pair[1].from, "ranks out of order at {}", pair[1].from);
    }
}

#[test]
fn a_feat_is_worth_nothing_and_never_secret() {
    for a in all().iter().filter(|a| a.grade == Grade::Feat) {
        assert_eq!(a.grade.points(), 0);
        assert!(!a.secret, "{} is a dated feat, not a secret", a.id);
    }
}

#[test]
fn a_goal_to_reach_asks_for_something() {
    for a in all() {
        if let Goal::Reach(_, target) = a.goal {
            assert!(target > 0, "{} asks to reach 0", a.id);
        }
    }
}

/// `AGENTS.md`: every achievement has its name and condition in English and French.
#[test]
fn every_name_and_condition_is_translated() {
    let en = locale(include_str!("../../../crates/opencode-i18n/locales/rune/en.json"));
    let fr = locale(include_str!("../../../crates/opencode-i18n/locales/rune/fr.json"));
    for a in all() {
        for key in [opencode_i18n::KEYS[a.name.index()], opencode_i18n::KEYS[a.how.index()]] {
            for (lang, table) in [("en", &en), ("fr", &fr)] {
                let text = table.get(key).and_then(|v| v.as_str()).unwrap_or_default();
                assert!(!text.trim().is_empty(), "{key} is missing in {lang}.json");
            }
        }
    }
}
