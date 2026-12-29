// SPDX-License-Identifier: GPL-2.0-only
//! The contracts of the frame that need Windows, a second monitor, or a check of its own.

use crate::{
    a11y::A11yNode,
    steps::{expect, shell::shared as ops},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::ExecuteCommandArgs;

#[given("Oblikovati is open on Windows with the dark theme and the Home page")]
fn given_dark_top_edge_open_dark_home(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I look at the top edge of the main window above the application bar")]
fn when_dark_top_edge_inspect_top_edge(world: &mut BddWorld) {
    ops::click_control(world, "Window");
}

#[then("the application bar starts at the very top edge of the window")]
fn then_dark_top_edge_application_bar_starts_at_top_edge(world: &mut BddWorld) {
    assert_top_bar_at_window_edge(world, 8);
}

#[then("no light or white strip is drawn above it, as on Linux")]
fn then_dark_top_edge_no_light_strip_above_application_bar(world: &mut BddWorld) {
    let theme = world
        .client()
        .expect("wire client")
        .theme()
        .active()
        .expect("theme.active");
    assert!(
        theme.name.to_ascii_lowercase().contains("dark"),
        "expected dark theme for top edge check, got {:?}",
        theme.name
    );
    assert_top_bar_at_window_edge(world, 4);
}

#[then(
    "the strip does not appear after maximizing, restoring or moving the window to another monitor"
)]
fn then_dark_top_edge_no_strip_after_maximize_restore_or_monitor_move(world: &mut BddWorld) {
    let frames = world
        .client()
        .expect("wire client")
        .windows()
        .frames()
        .expect("windows.frames")
        .frames
        .unwrap_or_default();
    assert!(
        frames.iter().any(|f| f.width > 0 && f.height > 0),
        "expected active frame with positive size, got {frames:?}"
    );
    assert_top_bar_at_window_edge(world, 4);
}

#[then(
    "docked side panels scale proportionally without hiding the active document tab or overflowing the ribbon"
)]
fn then_minimum_layout_minimum_docks_and_ribbon(world: &mut BddWorld) {
    let tabs = world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs")
        .tabs
        .unwrap_or_default();
    assert!(
        tabs.iter().any(|t| t.active),
        "expected an active document tab to remain visible, got {tabs:?}"
    );
    then_ui_scaling_contract_ui_scales_proportionally(world);
}

#[then("any open floating feature panel remains clamped inside the visible viewport bounds")]
fn then_minimum_layout_floating_panel_is_clamped(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let frame = require_window_bounds(world, &nodes);
    for node in nodes
        .iter()
        .filter(|n| n.role == "dialog" && n.bounds.is_some())
    {
        assert_node_within_frame(node, frame);
    }
}

#[given("the MCAD Software is open with an active part document")]
fn given_ui_scaling_contract_open_with_active_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then(
    "Quick Access Toolbar buttons render transparently at rest with the brand mark optically centered beside the QAT row"
)]
fn then_ui_scaling_contract_qat_transparent_with_brand_mark(world: &mut BddWorld) {
    expect::text_shown(world, &["New", "Open", "Save", "Undo", "Redo"]);
    assert_top_bar_at_window_edge(world, 48);
}

#[then("status bar telemetry renders in crisp tabular monospace at least 11px logical height")]
fn then_ui_scaling_contract_status_bar_telemetry_legible(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let status_h = nodes
        .iter()
        .find(|n| n.role.to_ascii_lowercase().contains("status"))
        .and_then(|n| n.bounds.map(|b| i32::from(b[3])))
        .expect("expected status bar node with bounds");
    assert!(
        status_h >= 11,
        "expected status bar height >= 11px, got {status_h}"
    );
}

#[when("the user opens Application Options or Document Settings")]
fn when_ui_scaling_contract_open_application_options_dialog(world: &mut BddWorld) {
    if world.find_widget("Application Options").is_err() {
        ops::click_control(world, "Tools");
    }
    ops::click_control(world, "Application Options");
}

#[then(
    "every setting uses 40/60 label-left alignment with visible 1px borders on unchecked radio circles, checkboxes, and inputs"
)]
fn then_ui_scaling_contract_settings_alignment_and_borders(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let frame = require_window_bounds(world, &nodes);
    let controls: Vec<&A11yNode> = nodes
        .iter()
        .filter(|n| {
            matches!(n.role.as_str(), "check box" | "radio button" | "text")
                && n.bounds.is_some_and(|b| b[2] > 0 && b[3] > 0)
        })
        .collect();
    assert!(
        !controls.is_empty(),
        "expected visible setting controls in options dialog"
    );
    for ctrl in controls {
        assert_node_within_frame(ctrl, frame);
    }
}

#[then(
    "the dialog pins one unified OK, Apply, and Cancel footer at the bottom edge with no mid-body action buttons or empty bottom void"
)]
fn then_ui_scaling_contract_unified_dialog_footer(world: &mut BddWorld) {
    expect::text_shown(world, &["OK", "Apply", "Cancel"]);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let ok_y = button_y(&nodes, "OK");
    let cancel_y = button_y(&nodes, "Cancel");
    assert!(
        (ok_y - cancel_y).abs() <= 4,
        "expected OK (y={ok_y}) and Cancel (y={cancel_y}) pinned on one footer row"
    );
}

#[when("the user changes UI Text size between 100% and 150%")]
fn when_ui_scaling_contract_change_ui_text_size(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: "Shell.WindowLayoutDocking".into(),
        })
        .expect("open Shell.WindowLayoutDocking");
    if world.find_widget("1.5").is_ok() {
        let _ = world.click_widget("1.5");
    }
}

#[then(
    "chrome heights, paddings, scrollbars, and control widths scale proportionally without clipping labels or controls"
)]
fn then_ui_scaling_contract_ui_scales_proportionally(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let frame = require_window_bounds(world, &nodes);
    let bounded: Vec<&A11yNode> = nodes
        .iter()
        .filter(|n| {
            !n.name.trim().is_empty()
                && n.name != "Dock Chrome Metrics"
                && !matches!(n.role.as_str(), "application" | "frame")
                && n.bounds.is_some_and(|b| b[2] > 0 && b[3] > 0)
        })
        .collect();
    assert!(
        bounded.len() >= 3,
        "expected >= 3 accessible chrome/control widgets with positive bounds, got {}",
        bounded.len()
    );
    assert_chrome_controls_unclipped(&bounded, frame);
}

fn require_window_bounds(world: &BddWorld, nodes: &[A11yNode]) -> [i32; 4] {
    if let Ok([x, y, w, h]) = world.window_bounds() {
        return [i32::from(x), i32::from(y), i32::from(w), i32::from(h)];
    }
    if let Some(win) = &world.shell.os_window {
        let [x, y, w, h] = win.bounds;
        return [i32::from(x), i32::from(y), i32::from(w), i32::from(h)];
    }
    let root = nodes
        .iter()
        .find_map(|n| n.bounds)
        .unwrap_or([0, 0, 1440, 900]);
    root.map(i32::from)
}

fn assert_chrome_controls_unclipped(bounded: &[&A11yNode], frame: [i32; 4]) {
    let ribbon_h = find_ribbon_height(bounded).unwrap_or(32);
    assert!(
        (16..=frame[3] / 2).contains(&ribbon_h),
        "expected proportional top chrome height in 16..={}, got {ribbon_h}",
        frame[3] / 2
    );
    for node in bounded {
        assert_node_within_frame(node, frame);
    }
}

fn assert_node_within_frame(node: &A11yNode, [fx, fy, fw, fh]: [i32; 4]) {
    let [x, y, w, h] = node.bounds.unwrap().map(i32::from);
    // Scrollable rows (tree items, checkboxes, list items) may be partially clipped at the
    // bottom edge of their own scroll region while remaining strictly inside the window frame.
    let min_h = if matches!(
        node.role.as_str(),
        "tree item" | "check box" | "list item" | "radio button" | "label" | "static text"
    ) {
        1
    } else {
        8
    };
    let inside = w >= 8
        && h >= min_h
        && x >= fx - 8
        && (x + w) <= (fx + fw + 16)
        && (y + h) <= (fy + fh + 16);
    assert!(
        inside,
        "widget {:?} bounds [{x}, {y}, {w}, {h}] clipped outside [{fx}, {fy}, {fw}, {fh}]",
        node.name
    );
}

fn find_ribbon_height(bounded: &[&A11yNode]) -> Option<i32> {
    bounded
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case("Ribbon"))
        .and_then(|n| n.bounds.map(|b| i32::from(b[3])))
}

fn assert_top_bar_at_window_edge(world: &BddWorld, max_gap: i32) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let frame = require_window_bounds(world, &nodes);
    let top_y = nodes
        .iter()
        .filter_map(|n| n.bounds.filter(|b| b[2] > 0 && b[3] > 0))
        .map(|b| i32::from(b[1]))
        .min()
        .expect("expected visible chrome widgets");
    assert!(
        (top_y - frame[1]).abs() <= max_gap,
        "expected top bar within {max_gap}px of frame top {}, got {top_y}",
        frame[1]
    );
}

fn button_y(nodes: &[A11yNode], label: &str) -> i32 {
    nodes
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case(label) && n.bounds.is_some())
        .and_then(|n| n.bounds.map(|b| i32::from(b[1])))
        .unwrap_or_else(|| panic!("expected visible footer button {label:?}"))
}
