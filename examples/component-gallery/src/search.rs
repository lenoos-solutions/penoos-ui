//! Filtering and sorting of the catalog. Pure code, so it is tested on the host.

use crate::catalog::{ENTRIES, Entry};

/// The category value that matches every category.
pub const ALL_CATEGORIES: &str = "all";

/// The categories in the catalog, sorted, without duplicates.
pub fn categories() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = ENTRIES.iter().map(|e| e.category).collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// True when `entry` matches the search text and the category.
///
/// The text is split on spaces. Every word must appear, ignoring case, in the title, the id,
/// the category, the summary, or the source file. An empty text matches everything.
pub fn matches(entry: &Entry, query: &str, category: &str) -> bool {
    if category != ALL_CATEGORIES && entry.category != category {
        return false;
    }
    let haystack = format!(
        "{} {} {} {} {}",
        entry.title, entry.id, entry.category, entry.summary, entry.source
    )
    .to_lowercase();
    query
        .split_whitespace()
        .all(|word| haystack.contains(&word.to_lowercase()))
}

/// The entries that match, sorted by title, ignoring case.
pub fn select(query: &str, category: &str) -> Vec<&'static Entry> {
    let mut found: Vec<&'static Entry> = ENTRIES
        .iter()
        .filter(|entry| matches(entry, query, category))
        .collect();
    found.sort_by_key(|entry| entry.title.to_lowercase());
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_search_lists_every_component_sorted_by_title() {
        let all = select("", ALL_CATEGORIES);
        assert_eq!(all.len(), ENTRIES.len());
        let titles: Vec<String> = all.iter().map(|e| e.title.to_lowercase()).collect();
        let mut sorted = titles.clone();
        sorted.sort();
        assert_eq!(titles, sorted);
    }

    #[test]
    fn every_word_must_match_and_case_is_ignored() {
        let hits = select("DATE picker", ALL_CATEGORIES);
        assert_eq!(
            hits.iter().map(|e| e.id).collect::<Vec<_>>(),
            ["date-picker"]
        );
        assert!(select("date nonexistent-word", ALL_CATEGORIES).is_empty());
    }

    #[test]
    fn a_search_matches_the_summary_and_the_source_file() {
        assert!(
            select("scrolls long content", ALL_CATEGORIES)
                .iter()
                .any(|e| e.id == "scroll-area")
        );
        assert!(
            select("toggle.rs", ALL_CATEGORIES)
                .iter()
                .any(|e| e.id == "switch")
        );
    }

    #[test]
    fn the_category_filter_narrows_the_list() {
        let loading = select("", "Loading");
        assert!(!loading.is_empty());
        assert!(loading.iter().all(|e| e.category == "Loading"));
    }

    #[test]
    fn categories_are_sorted_and_unique() {
        let names = categories();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(names, sorted);
        assert!(names.contains(&"Forms"));
    }
}
