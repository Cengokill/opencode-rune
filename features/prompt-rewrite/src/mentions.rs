//! The draft's mentions (pills) survive a rewrite that kept their text.

use opencode_ui::prompt_history::Entry;

/// `text` as a draft, holding each mention of `original` whose text it still has.
pub fn keep(original: &Entry, text: String) -> Entry {
    let mut pills: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    for (range, id) in &original.pills {
        let Some(mention) = original.text.get(range.clone()).filter(|m| !m.is_empty()) else { continue };
        let free = text.match_indices(mention).map(|(at, _)| at..at + mention.len()).find(|found| {
            ends_there(&text[found.end..]) && pills.iter().all(|(taken, _)| found.end <= taken.start || found.start >= taken.end)
        });
        if let Some(found) = free {
            pills.push((found, id.clone()));
        }
    }
    pills.sort_by_key(|(range, _)| range.start);
    Entry { text, pills }
}

/// Whether a mention followed by `rest` is whole, not the start of a longer name: `@a` is not
/// part of `@a.rs`, while the full stop that ends a sentence is not part of a name.
fn ends_there(rest: &str) -> bool {
    let name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '/' | '\\');
    let mut chars = rest.chars();
    match chars.next() {
        Some('.') => !chars.next().is_some_and(name),
        next => !next.is_some_and(name),
    }
}

#[cfg(test)]
#[path = "mentions_tests.rs"]
mod tests;
