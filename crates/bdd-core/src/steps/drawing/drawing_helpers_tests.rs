// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the shared drawing helpers: the summary of the widgets (#4301).

use super::canvas_coords::format_widget_summary;
use crate::a11y::A11yNode;

fn node(role: &str, name: &str) -> A11yNode {
    A11yNode {
        name: name.into(),
        role: role.into(),
        bounds: None,
        enabled: true,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    }
}

#[test]
fn format_widget_summary_handles_empty_and_formats_role_name() {
    assert_eq!(format_widget_summary(&[]), "");
    let nodes = [
        node("button", "OK"),
        node("dialog", "Overlay View"),
        node("status bar", "Ready"),
    ];
    assert_eq!(
        format_widget_summary(&nodes),
        "button:OK, dialog:Overlay View, status bar:Ready"
    );
}

#[test]
fn format_widget_summary_truncates_at_25_nodes() {
    let nodes: Vec<A11yNode> = (0..30)
        .map(|i| node("button", &format!("Item {i}")))
        .collect();
    let summary = format_widget_summary(&nodes);
    let entries: Vec<&str> = summary.split(", ").collect();
    assert_eq!(entries.len(), 25);
    assert_eq!(entries[0], "button:Item 0");
    assert_eq!(entries[24], "button:Item 24");
    assert!(!summary.contains("Item 25"));
}
