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
        node("button", "OK"),
        node("frame", "Open"),
    ];
    assert_eq!(
        escape_dismiss_target_from_nodes(&nodes),
        Some(EscapeDismissTarget {
            role: "frame".to_owned(),
            name: "Open".to_owned(),
        })
    );
}

#[test]
fn escape_dismiss_target_falls_back_to_status_prompt_and_ignores_main_frame() {
    let prompt_only = [
        node("frame", "Drawing1 - Oblikovati"),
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
fn escape_dismiss_target_keeps_auxiliary_view_with_closed_combo_list_item() {
    let nodes = [
        node("frame", "Oblikovati"),
        node("status bar", "Select an edge"),
        node("dialog", "Auxiliary View"),
        node("list item", "Scale"),
        node("button", "OK"),
        node("button", "Cancel"),
    ];
    assert_eq!(
        escape_dismiss_target_from_nodes(&nodes),
        Some(EscapeDismissTarget {
            role: "dialog".to_owned(),
            name: "Auxiliary View".to_owned(),
        })
    );
}

#[test]
fn escape_dismiss_target_keeps_format_text_over_overlay_view_with_combos() {
    let nodes = [
        node("frame", "Oblikovati"),
        node("dialog", "Overlay View"),
        node("list item", "Model State"),
        node("list item", "Layer"),
        node("button", "OK"),
        node("button", "Cancel"),
        node("dialog", "Format Text"),
        node("list item", "Font"),
        node("list item", "Precision"),
        node("button", "OK"),
        node("button", "Cancel"),
    ];
    assert_eq!(
        escape_dismiss_target_from_nodes(&nodes),
        Some(EscapeDismissTarget {
            role: "dialog".to_owned(),
            name: "Format Text".to_owned(),
        })
    );
}

#[test]
fn escape_dismiss_target_skips_dockable_property_panel() {
    let panel_only = [
        node("frame", "Oblikovati"),
        node("status bar", "Ready"),
        node("dialog", "Extrude"),
        node("text", "Distance"),
        node("button", "OK"),
        node("button", "Apply"),
        node("button", "Cancel"),
    ];
    assert_eq!(escape_dismiss_target_from_nodes(&panel_only), None);
}

#[test]
fn escape_dismiss_target_prefers_modal_above_dockable_property_panel() {
    let with_modal = [
        node("frame", "Oblikovati"),
        node("dialog", "Extrude"),
        node("button", "OK"),
        node("button", "Apply"),
        node("button", "Cancel"),
        node("dialog", "Format Text"),
        node("button", "OK"),
    ];
    assert_eq!(
        escape_dismiss_target_from_nodes(&with_modal),
        Some(EscapeDismissTarget {
            role: "dialog".to_owned(),
            name: "Format Text".to_owned(),
        })
    );
}

#[test]
fn escape_dismiss_target_returns_none_while_popup_menu_is_open() {
    let over_dialog = [
        node("frame", "Oblikovati"),
        node("dialog", "Overlay View"),
        node("list item", "Model State"),
        node("button", "OK"),
        node("button", "Cancel"),
        node("list item", "Reverse Direction"),
    ];
    assert_eq!(escape_dismiss_target_from_nodes(&over_dialog), None);
    let over_prompt = [
        node("frame", "Oblikovati"),
        node("status bar", "Select a view"),
        node("list item", "Reverse Direction"),
    ];
    assert_eq!(escape_dismiss_target_from_nodes(&over_prompt), None);
}

#[test]
fn role_and_name_match_distinguishes_dialog_from_ribbon_button_and_substrings() {
    let after_close = [
        node("button", "Open"),
        node("button", "Break Out"),
        node("dialog", "Break Out"),
    ];
    assert!(!has_node_with_role_and_name(&after_close, "frame", "Open"));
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

#[test]
fn a_filled_view_differs_from_a_view_with_only_lines() {
    use crate::steps::drawing::frame_probe::{RgbaImage, filled_part};
    let paint = |is_ink: fn(u32, u32) -> bool| {
        let colour = |i: u32| [if is_ink(i % 100, i / 100) { 120 } else { 255 }; 4];
        RgbaImage {
            width: 100,
            height: 100,
            pixels: (0..10_000).flat_map(colour).collect(),
        }
    };
    let surface = paint(|x, y| (20..80).contains(&x) && (20..80).contains(&y));
    let outline = paint(|x, y| {
        let edge = |v: u32| v == 20 || v == 79;
        (edge(x) && (20..80).contains(&y)) || (edge(y) && (20..80).contains(&x))
    });
    assert!(filled_part(&surface, [20, 20, 60, 60]) > 0.9);
    assert!(filled_part(&outline, [20, 20, 60, 60]) < 0.1);
}
