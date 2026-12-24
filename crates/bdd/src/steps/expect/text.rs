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
    // The application shows "8.000 mm" for the "8 mm" of a step.
    contains_words(&text, &wanted) || contains_words(&without_end_zeros(&text), &wanted)
}

fn contains_words(text: &str, wanted: &str) -> bool {
    !wanted.is_empty()
        && text.match_indices(wanted).any(|(start, found)| {
            let before = text[..start].chars().next_back();
            let mut after = text[start + found.len()..].chars();
            let [next, second] = [after.next(), after.next()];
            starts_a_word(before, wanted) && ends_a_word(next, second)
        })
}

/// Each number without the zeros at the end of its decimals: "8.000 mm" becomes "8 mm".
fn without_end_zeros(text: &str) -> String {
    let number_part = |c: char| c.is_ascii_digit() || c == '.';
    let mut shorter = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(number_part) {
        let (before, from) = rest.split_at(start);
        let end = from.find(|c| !number_part(c)).unwrap_or(from.len());
        let (number, after) = from.split_at(end);
        let is_decimal = number.matches('.').count() == 1 && !number.ends_with('.');
        let number = if is_decimal {
            number.trim_end_matches('0').trim_end_matches('.')
        } else {
            number
        };
        shorter.push_str(before);
        shorter.push_str(number);
        rest = after;
    }
    shorter + rest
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

/// The caption and the value of a widget, as the user reads them: "Radius 5.000 mm".
pub(super) fn shown_text(node: &A11yNode) -> String {
    format!("{} {}", node.name, node.value)
}

/// The entries of `wanted` that no visible node has.
///
/// # Example
/// `missing(&nodes, &["OK", "Cancel"]).is_empty()`
pub(super) fn missing<'a>(nodes: &[A11yNode], wanted: &[&'a str]) -> Vec<&'a str> {
    let absent = |name: &&&str| !on_screen(nodes).any(|node| has_words(&shown_text(node), name));
    wanted.iter().filter(absent).copied().collect()
}

/// The visible node whose full name is `label`; a mnemonic ellipsis at the end has no effect.
///
/// # Example
/// `named(&nodes, "Options").is_some()`
pub(super) fn named<'a>(nodes: &'a [A11yNode], label: &str) -> Option<&'a A11yNode> {
    all_named(nodes, label).next()
}

/// The visible control whose full name is `label`. A dialog can also show the name as a caption,
/// which has no value, and the ribbon has the menu "File" beside a field "File".
///
/// # Example
/// `named_control(&nodes, "File name").is_some()`
pub(super) fn named_control<'a>(nodes: &'a [A11yNode], label: &str) -> Option<&'a A11yNode> {
    let without =
        |roles: &[&str]| all_named(nodes, label).find(|node| !roles.contains(&node.role.as_str()));
    let text = all_named(nodes, label).find(|node| node.role == "text");
    let field = text.or_else(|| without(&["label"]));
    field.or_else(|| named(nodes, label))
}

fn all_named<'a>(nodes: &'a [A11yNode], label: &str) -> impl Iterator<Item = &'a A11yNode> {
    let plain = |text: &str| {
        let text = normalized(text);
        text.trim_end_matches(['.', '…']).to_owned()
    };
    let wanted = plain(label);
    on_screen(nodes).filter(move |node| plain(&node.name) == wanted)
}
