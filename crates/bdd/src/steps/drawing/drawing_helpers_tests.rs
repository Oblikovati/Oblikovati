// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for pure drawing BDD widget-summary and Escape-target helpers (#4301).

use super::{
    canvas_coords::{EscapeDismissTarget, format_widget_summary, has_node_with_role_and_name},
    shared_ui::{active_status_prompt_from_nodes, escape_dismiss_target_from_nodes},
};
use crate::a11y::A11yNode;

fn node(role: &str, name: &str) -> A11yNode {
    A11yNode {
        name: name.into(),
        role: role.into(),
        bounds: None,
        enabled: true,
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

#[test]
fn active_status_prompt_ignores_ready_empty_and_non_status_nodes() {
    let ready_only = [node("status bar", "Ready"), node("button", "Select view")];
    assert_eq!(active_status_prompt_from_nodes(&ready_only), None);
    let empty_status = [node("status bar", ""), node("label", "Select origin point")];
    assert_eq!(active_status_prompt_from_nodes(&empty_status), None);
}

#[test]
fn active_status_prompt_returns_active_prompt_text() {
    let nodes = [
        node("frame", "Oblikovati"),
        node("status bar", "Select additional model or sketch geometry"),
    ];
    assert_eq!(
        active_status_prompt_from_nodes(&nodes),
        Some("Select additional model or sketch geometry".to_owned())
    );
}

#[test]
fn escape_dismiss_target_prefers_topmost_modal_dialog_over_status_prompt() {
    let nodes = [
        node("frame", "Oblikovati"),
        node("button", "Open"),
        node("status bar", "Select a view"),
        node("dialog", "Overlay View"),
        node("window", "Open"),
    ];
    assert_eq!(
        escape_dismiss_target_from_nodes(&nodes),
        Some(EscapeDismissTarget {
            role: "window".to_owned(),
            name: "Open".to_owned(),
        })
    );
}

#[test]
fn escape_dismiss_target_falls_back_to_status_prompt_and_ignores_main_frame() {
    let prompt_only = [
        node("frame", "Oblikovati"),
        node("status bar", "Select origin point"),
    ];
    assert_eq!(
        escape_dismiss_target_from_nodes(&prompt_only),
        Some(EscapeDismissTarget {
            role: "status bar".to_owned(),
            name: "Select origin point".to_owned(),
        })
    );
    let idle = [node("frame", "Oblikovati"), node("status bar", "Ready")];
    assert_eq!(escape_dismiss_target_from_nodes(&idle), None);
}

#[test]
fn escape_dismiss_target_returns_none_while_popup_menu_is_open() {
    let nodes = [
        node("frame", "Oblikovati"),
        node("dialog", "Overlay View"),
        node("status bar", "Select a view"),
        node("list item", "Reverse Direction"),
    ];
    assert_eq!(escape_dismiss_target_from_nodes(&nodes), None);
}

#[test]
fn role_and_name_match_distinguishes_dialog_from_ribbon_button_and_substrings() {
    let after_close = [
        node("button", "Open"),
        node("button", "Break Out"),
        node("dialog", "Break Out"),
    ];
    assert!(!has_node_with_role_and_name(&after_close, "window", "Open"));
    assert!(has_node_with_role_and_name(&after_close, "button", "Open"));
    assert!(!has_node_with_role_and_name(
        &after_close,
        "dialog",
        "Break"
    ));
    assert!(has_node_with_role_and_name(
        &after_close,
        "dialog",
        "Break Out"
    ));
    assert!(!has_node_with_role_and_name(&after_close, "", "Open"));
}
