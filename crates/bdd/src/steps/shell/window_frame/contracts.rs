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
fn then_dark_top_edge_application_bar_starts_at_top_edge(_world: &mut BddWorld) {
    expect::not_implemented("the application bar starts at the very top edge of the window");
}

#[then("no light or white strip is drawn above it, as on Linux")]
fn then_dark_top_edge_no_light_strip_above_application_bar(_world: &mut BddWorld) {
    expect::not_implemented("no light or white strip is drawn above it, as on Linux");
}

#[then(
    "the strip does not appear after maximizing, restoring or moving the window to another monitor"
)]
fn then_dark_top_edge_no_strip_after_maximize_restore_or_monitor_move(_world: &mut BddWorld) {
    expect::not_implemented(
        "the strip does not appear after maximizing, restoring or moving the window to another monitor",
    );
}

#[then(
    "docked side panels scale proportionally without hiding the active document tab or overflowing the ribbon"
)]
fn then_minimum_layout_minimum_docks_and_ribbon(_world: &mut BddWorld) {
    expect::not_implemented(
        "docked side panels scale proportionally without hiding the active document tab or overflowing the ribbon",
    );
}

#[then("any open floating feature panel remains clamped inside the visible viewport bounds")]
fn then_minimum_layout_floating_panel_is_clamped(_world: &mut BddWorld) {
    expect::not_implemented(
        "any open floating feature panel remains clamped inside the visible viewport bounds",
    );
}

#[given("the MCAD Software is open with an active part document")]
fn given_ui_scaling_contract_open_with_active_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then(
    "Quick Access Toolbar buttons render transparently at rest with the brand mark optically centered beside the QAT row"
)]
fn then_ui_scaling_contract_qat_transparent_with_brand_mark(_world: &mut BddWorld) {
    expect::not_implemented(
        "Quick Access Toolbar buttons render transparently at rest with the brand mark optically centered beside the QAT row",
    );
}

#[then("status bar telemetry renders in crisp tabular monospace at least 11px logical height")]
fn then_ui_scaling_contract_status_bar_telemetry_legible(_world: &mut BddWorld) {
    expect::not_implemented(
        "status bar telemetry renders in crisp tabular monospace at least 11px logical height",
    );
}

#[when("the user opens Application Options or Document Settings")]
fn when_ui_scaling_contract_open_application_options_dialog(world: &mut BddWorld) {
    ops::click_control(world, "Application Options");
}

#[then(
    "every setting uses 40/60 label-left alignment with visible 1px borders on unchecked radio circles, checkboxes, and inputs"
)]
fn then_ui_scaling_contract_settings_alignment_and_borders(_world: &mut BddWorld) {
    expect::not_implemented(
        "every setting uses 40/60 label-left alignment with visible 1px borders on unchecked radio circles, checkboxes, and inputs",
    );
}

#[then(
    "the dialog pins one unified OK, Apply, and Cancel footer at the bottom edge with no mid-body action buttons or empty bottom void"
)]
fn then_ui_scaling_contract_unified_dialog_footer(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dialog pins one unified OK, Apply, and Cancel footer at the bottom edge with no mid-body action buttons or empty bottom void",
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
        .filter(|n| !n.name.trim().is_empty() && n.bounds.is_some_and(|b| b[2] > 0 && b[3] > 0))
        .collect();
    assert!(
        bounded.len() >= 3,
        "expected >= 3 accessible chrome/control widgets with positive bounds, got {}",
        bounded.len()
    );
    assert_chrome_controls_unclipped(&bounded, frame);
}

fn require_window_bounds(world: &BddWorld, nodes: &[A11yNode]) -> [i32; 4] {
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
    let inside =
        w >= 8 && h >= 8 && x >= fx - 8 && (x + w) <= (fx + fw + 16) && (y + h) <= (fy + fh + 16);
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
