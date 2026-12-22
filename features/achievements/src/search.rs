//! Finding an achievement by what it is called or asks for, across every branch.

use opencode_search::SearchFold;

use crate::catalog::{Achievement, all};
use crate::record::Record;
use crate::tree::{Seen, seen};

/// The achievements whose name or condition holds `query`, case and accents aside: those named so
/// first, else in the page's order. Only what the tree draws is found: a secret once earned, and
/// nothing further than the next step but one.
pub fn search(record: &Record, query: &str, words: impl Fn(&Achievement) -> (&'static str, &'static str)) -> Vec<usize> {
    let fold = SearchFold::default();
    let query = fold.fold(query.trim());
    if query.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(bool, usize)> = all()
        .iter()
        .enumerate()
        .filter(|&(at, _)| !matches!(seen(record, at), Seen::Fog | Seen::Secret))
        .filter_map(|(at, a)| {
            let (name, how) = words(a);
            let named = fold.fold(name).contains(&query);
            (named || fold.fold(how).contains(&query)).then_some((!named, at))
        })
        .collect();
    found.sort_unstable();
    found.into_iter().map(|(_, at)| at).collect()
}

/// The page's search field: empty, or holding a query with one result lit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Search {
    #[default]
    Idle,
    Active {
        query: String,
        highlighted: usize,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum SearchEvent<'a> {
    /// The field now reads this.
    Typed(&'a str),
    /// Up (`-1`) or down (`1`) among the results.
    Move { by: i64, results: &'a [usize] },
    /// Enter opens the lit result.
    Submit { results: &'a [usize] },
    /// A result was pressed.
    Pick(usize),
    /// Escape, the clear button or another branch's tab.
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchEffect {
    None,
    /// Keep the lit result in sight.
    Show(usize),
    /// Empty the field and go to this achievement.
    Open(usize),
    /// Empty the field.
    Empty,
}

impl Search {
    pub fn step(&mut self, event: SearchEvent<'_>) -> SearchEffect {
        match event {
            SearchEvent::Typed(text) => {
                *self = if text.trim().is_empty() {
                    Self::Idle
                } else {
                    Self::Active { query: text.to_owned(), highlighted: 0 }
                };
                SearchEffect::None
            }
            SearchEvent::Move { by, results } => match self {
                Self::Active { highlighted, .. } if !results.is_empty() => {
                    *highlighted = (*highlighted as i64 + by).rem_euclid(results.len() as i64) as usize;
                    SearchEffect::Show(results[*highlighted])
                }
                _ => SearchEffect::None,
            },
            SearchEvent::Submit { results } => match self {
                Self::Active { highlighted, .. } => match results.get(*highlighted) {
                    Some(&at) => {
                        *self = Self::Idle;
                        SearchEffect::Open(at)
                    }
                    None => SearchEffect::None,
                },
                Self::Idle => SearchEffect::None,
            },
            SearchEvent::Pick(at) => {
                *self = Self::Idle;
                SearchEffect::Open(at)
            }
            SearchEvent::Clear => match std::mem::take(self) {
                Self::Idle => SearchEffect::None,
                Self::Active { .. } => SearchEffect::Empty,
            },
        }
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
