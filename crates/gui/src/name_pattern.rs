// SPDX-License-Identifier: GPL-2.0-only
//! Names with wildcards, for each search and filter of the application (#4405).

/// The characters that make a text a pattern.
const WILDCARDS: [char; 2] = ['*', '?'];

/// True when `text` has a wildcard.
///
/// # Example
/// `assert!(has_wildcard("hood_*"));`
pub fn has_wildcard(text: &str) -> bool {
    text.contains(WILDCARDS)
}

/// `name` has the form of `pattern`: `*` is any text, and `?` is one character. Upper and lower
/// case are the same.
///
/// # Example
/// `assert!(matches_name("hood_*", "Hood_L"));`
pub fn matches_name(pattern: &str, name: &str) -> bool {
    let letters = |text: &str| text.to_lowercase().chars().collect::<Vec<char>>();
    let [pattern, name] = [pattern, name].map(letters);
    let mut open = vec![false; pattern.len() + 1];
    open[0] = true;
    skip_stars(&pattern, &mut open);
    for letter in name {
        open = after_letter(&pattern, &open, letter);
    }
    open.last() == Some(&true)
}

/// The places in the pattern that the text until now can have. A star can also be no text.
fn skip_stars(pattern: &[char], open: &mut [bool]) {
    for (at, wanted) in pattern.iter().enumerate() {
        open[at + 1] |= open[at] && *wanted == '*';
    }
}

fn after_letter(pattern: &[char], open: &[bool], letter: char) -> Vec<bool> {
    let mut next = vec![false; open.len()];
    for (at, wanted) in pattern.iter().enumerate().filter(|(at, _)| open[*at]) {
        next[at] |= *wanted == '*';
        next[at + 1] |= *wanted == '?' || *wanted == letter;
    }
    skip_stars(pattern, &mut next);
    next
}

#[cfg(test)]
#[path = "name_pattern_tests.rs"]
mod tests;
