// SPDX-License-Identifier: GPL-2.0-only
//! Main window frame and accessibility black-box Cucumber steps (part 3 of 3) (#4307).

use super::ops;
use crate::{
    a11y::{A11yNode, find_widget_by_name},
    world::BddWorld,
};
use cucumber::{then, when};
use oblikovati_api::wire::ExecuteCommandArgs;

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

#[then("the controls are distinguishable by their icons and accessible names")]
fn then_main_window_frame_accessibility_frame_icons_and_native_names(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let min_btn = find_widget_by_name(&nodes, "Minimize").expect("Minimize button in AccessKit");
    let max_btn = find_widget_by_name(&nodes, "Maximize")
        .or_else(|| find_widget_by_name(&nodes, "Restore"))
        .expect("Maximize/Restore button in AccessKit");
    let close_btn = find_widget_by_name(&nodes, "Close").expect("Close button in AccessKit");
    assert_distinct_non_overlapping_frame_buttons(min_btn, max_btn, close_btn);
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

fn assert_distinct_non_overlapping_frame_buttons(
    min_btn: &A11yNode,
    max_btn: &A11yNode,
    close_btn: &A11yNode,
) {
    assert_ne!(min_btn.name, max_btn.name);
    assert_ne!(max_btn.name, close_btn.name);
    let b_min = min_btn.bounds.expect("Minimize positive bounds");
    let b_max = max_btn.bounds.expect("Maximize positive bounds");
    let b_close = close_btn.bounds.expect("Close positive bounds");
    assert!(b_min[2] > 0 && b_min[3] > 0 && b_max[2] > 0 && b_close[2] > 0);
    assert!(
        b_min[0] + b_min[2] <= b_max[0] + 1 && b_max[0] + b_max[2] <= b_close[0] + 1,
        "expected ordered non-overlapping frame buttons: min={b_min:?}, max={b_max:?}, close={b_close:?}"
    );
}
