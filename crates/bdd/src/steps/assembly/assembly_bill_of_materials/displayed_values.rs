// SPDX-License-Identifier: GPL-2.0-only
//! AccessKit checks for the value a closed Bill of Materials combo or labelled input shows.
//!
//! A closed ImGui combo publishes its current label as a list item on the combo's own
//! rectangle, then the combo caption on the same rectangle (assembly_bom_dialog/
//! export_modals.rs). Equal bounds therefore prove which value the combo displays; a bare
//! name search would also match a tab or list entry elsewhere in the window.

use crate::{a11y::A11yNode, world::BddWorld};
use std::time::{Duration, Instant};

const DISPLAYED_VALUE_TIMEOUT: Duration = Duration::from_secs(3);

/// Whether the node named `caption` and a node named exactly `value` share bounds.
fn combo_shows_value(nodes: &[A11yNode], caption: &str, value: &str) -> bool {
    named_with_bounds(nodes, caption)
        .any(|c| named_with_bounds(nodes, value).any(|v| v.bounds == c.bounds))
}

fn named_with_bounds<'a>(
    nodes: &'a [A11yNode],
    name: &'a str,
) -> impl Iterator<Item = &'a A11yNode> + 'a {
    nodes
        .iter()
        .filter(move |n| n.name.trim().eq_ignore_ascii_case(name) && n.bounds.is_some())
}

/// Whether a node is named exactly `name` (no substring fallback).
fn has_exact_widget(nodes: &[A11yNode], name: &str) -> bool {
    nodes
        .iter()
        .any(|n| n.name.trim().eq_ignore_ascii_case(name.trim()))
}

fn wait_until(world: &BddWorld, what: &str, test: impl Fn(&[A11yNode]) -> bool) {
    let deadline = Instant::now() + DISPLAYED_VALUE_TIMEOUT;
    loop {
        let nodes = world
            .query_widgets()
            .unwrap_or_else(|e| panic!("query accessible widgets while expecting {what}: {e}"));
        if test(&nodes) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "expected {what} within {DISPLAYED_VALUE_TIMEOUT:?}, got nodes: {:?}",
            nodes
                .iter()
                .map(|n| (&n.name, n.bounds))
                .collect::<Vec<_>>()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Asserts that the closed combo captioned `caption` displays `value`.
pub(super) fn assert_combo_displays(world: &BddWorld, caption: &str, value: &str) {
    let what = format!("combo {caption:?} to display {value:?}");
    wait_until(world, &what, |nodes| {
        combo_shows_value(nodes, caption, value)
    });
}

/// Asserts that a widget named exactly `name` (for example `"Starting cell: A1"`) exists.
pub(super) fn assert_exact_widget(world: &BddWorld, name: &str) {
    let what = format!("a widget named exactly {name:?}");
    wait_until(world, &what, |nodes| has_exact_widget(nodes, name));
}

#[cfg(test)]
mod tests {
    use super::{combo_shows_value, has_exact_widget};
    use crate::a11y::A11yNode;

    fn node(name: &str, bounds: [i16; 4]) -> A11yNode {
        A11yNode {
            name: name.into(),
            role: "list item".into(),
            bounds: Some(bounds),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        }
    }

    #[test]
    fn combo_value_must_share_the_caption_bounds() {
        let combo = [10, 40, 150, 20];
        let nodes = [
            node("Parts Only", [300, 5, 80, 20]),
            node("Structured", combo),
            node("View to Export", combo),
        ];
        assert!(combo_shows_value(&nodes, "View to Export", "Structured"));
        assert!(!combo_shows_value(&nodes, "View to Export", "Parts Only"));
        assert!(!combo_shows_value(&nodes, "Save as type", "Structured"));
    }

    #[test]
    fn exact_widget_names_reject_substrings() {
        let nodes = [node("Starting cell: A10", [0, 0, 1, 1])];
        assert!(!has_exact_widget(&nodes, "Starting cell: A1"));
        assert!(has_exact_widget(&nodes, " starting cell: a10 "));
    }
}
