// SPDX-License-Identifier: GPL-2.0-only
//! Search of names and values in the accessible text of the application.

use crate::a11y::A11yNode;

/// Lower case, one space between words, and a point as the decimal separator.
///
/// # Example
/// `normalized("Radius  5,000 mm") == "radius 5.000 mm"`
pub(super) fn normalized(text: &str) -> String {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let joined: Vec<char> = words.join(" ").chars().collect();
    let digit = |at: Option<usize>| {
        at.and_then(|i| joined.get(i))
            .is_some_and(char::is_ascii_digit)
    };
    let decimal = |i: usize| digit(i.checked_sub(1)) && digit(Some(i + 1));
    let point = |(i, c): (usize, &char)| if *c == ',' && decimal(i) { '.' } else { *c };
    joined.iter().enumerate().map(point).collect()
}

/// `text` has `wanted` as full words: "5 mm" is not in "15 mm", and "Fillet" is not in "Fillet1".
///
/// # Example
/// `has_words("Radius 5,000 mm", "5.000 mm")`
pub(super) fn has_words(text: &str, wanted: &str) -> bool {
    let (text, wanted) = (normalized(text), normalized(wanted));
    !wanted.is_empty()
        && text.match_indices(&wanted).any(|(start, found)| {
            let before = text[..start].chars().next_back();
            let mut after = text[start + found.len()..].chars();
            let [next, second] = [after.next(), after.next()];
            starts_a_word(before, &wanted) && ends_a_word(next, second)
        })
}

/// A digit after a point, or after a minus sign, is not the start of a value.
fn starts_a_word(before: Option<char>, wanted: &str) -> bool {
    let is_value = wanted.starts_with(|c: char| c.is_ascii_digit());
    !before.is_some_and(|c| c.is_alphanumeric() || (is_value && matches!(c, '.' | '-')))
}

/// A point that has a digit after it continues the value.
fn ends_a_word(next: Option<char>, second: Option<char>) -> bool {
    match next {
        Some('.') => !second.is_some_and(|c| c.is_ascii_digit()),
        Some(c) => !c.is_alphanumeric(),
        None => true,
    }
}

/// The nodes that the user can see: a node with no area is not on the screen.
pub(super) fn on_screen(nodes: &[A11yNode]) -> impl Iterator<Item = &A11yNode> {
    nodes.iter().filter(|node| node.center().is_some())
}

/// The entries of `wanted` that no visible node has.
///
/// # Example
/// `missing(&nodes, &["OK", "Cancel"]).is_empty()`
pub(super) fn missing<'a>(nodes: &[A11yNode], wanted: &[&'a str]) -> Vec<&'a str> {
    let absent = |name: &&&str| !on_screen(nodes).any(|node| has_words(&node.name, name));
    wanted.iter().filter(absent).copied().collect()
}

/// The visible node whose full name is `label`; a mnemonic ellipsis at the end has no effect.
///
/// # Example
/// `named(&nodes, "Options").is_some()`
pub(super) fn named<'a>(nodes: &'a [A11yNode], label: &str) -> Option<&'a A11yNode> {
    let plain = |text: &str| {
        let text = normalized(text);
        text.trim_end_matches(['.', '…']).to_owned()
    };
    let wanted = plain(label);
    on_screen(nodes).find(|node| plain(&node.name) == wanted)
}
