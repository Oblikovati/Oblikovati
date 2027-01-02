// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Extend (`features/sketch3d/extend`) (#4303).

use super::equation_curve::body::line_is_green;
use crate::steps::camera_view::Space;
use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_accessible_contains, click_viewport_offset,
        ensure_active_sketch3d, sketch3d_entities, status_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The line without a boundary, and the boundary of the other scenarios, in centimeters.
const LONE_LINE: [Space; 2] = [[-5.0, 0.0, 6.0], [0.0, 0.0, 6.0]];
const BOUNDARY: [Space; 2] = [[2.0, -5.0, 5.0], [2.0, -1.0, 5.0]];

#[given("the user creates one line from (-50, 0, 60) to (0, 0, 60) mm without boundary geometry")]
fn create_no_boundary_line(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    let [start, end] = LONE_LINE;
    add_line_3d(world, sid, start, end, false);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

#[given(
    "the user creates a line from (-50, -30, 50) to (0, -30, 50) mm and a separate boundary from (20, -50, 50) to (20, -10, 50) mm"
)]
fn create_extend_to_boundary_lines(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_line_3d(world, sid, [-5.0, -3.0, 5.0], [0.0, -3.0, 5.0], false);
    let [low, high] = BOUNDARY;
    add_line_3d(world, sid, low, high, false);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

#[given("the vertical segment crosses the horizontal segment's projected extension")]
fn vertical_crosses_projected_extension(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = sketch3d_entities(world, sid);
    assert!(
        entities.len() >= 2,
        "expected horizontal and vertical boundary segments, got {}",
        entities.len()
    );
}

#[when("the user clicks Extend in the 3D Sketch ribbon's Modify panel")]
fn click_extend_in_modify_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    super::constraint_ops::click_panel_button(world, "Modify", "Extend");
}

#[when("the user hovers over Extend in the 3D Sketch ribbon's Modify panel")]
fn hover_extend_in_modify_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    super::constraint_ops::hover_panel_button(world, "Modify", "Extend");
}

#[then("the status prompt reads \"Select curve to extend\"")]
#[then("the status prompt still reads \"Select curve to extend\"")]
#[then("Extend remains active for another selection")]
fn status_prompt_extend(world: &mut BddWorld) {
    super::constraint_ops::assert_status_contains(world, "Select curve to extend");
}

#[when("the user clicks a displayed straight curve")]
fn click_displayed_straight_curve(world: &mut BddWorld) {
    let [x, y, z] = [-2.5, 0.0, 6.0];
    super::constraint_ops::set_camera_view(world, [x, y, z + 12.0], [x, y, z], "extend-aim-line");
    click_viewport_offset(world, 0, 0);
}

#[then("the curve is highlighted green beneath the pointer")]
fn curve_highlighted_green(world: &mut BddWorld) {
    super::assertions::assert_sketch3d_tool_active(world);
    line_is_green(world, LONE_LINE);
}

#[then("no extension is visibly confirmed")]
#[then("the straight curve remains unchanged")]
fn straight_curve_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let lines: Vec<_> = sketch3d_entities(world, sid)
        .into_iter()
        .filter(|e| e.kind == "line")
        .collect();
    assert_eq!(lines.len(), 1, "expected single unchanged line");
    let pts = lines[0].points.as_deref().unwrap_or(&[]);
    let end_x = pts
        .get(1)
        .and_then(|p| p.as_ref())
        .and_then(|v| v.first())
        .copied()
        .unwrap_or(f64::NAN);
    assert!(
        end_x.abs() < 1e-3,
        "expected line end X unchanged at 0 cm, got {end_x}"
    );
}

#[then("the curve pick cue clears")]
fn curve_pick_cue_clears(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("accessible widgets");
    let cue = nodes.iter().find(|node| node.name.starts_with("1. "));
    assert!(cue.is_none(), "pick cue: expected none, got {cue:?}");
}

#[then(
    "the tooltip says a curve extends to the nearest intersecting curve or selected boundary geometry"
)]
fn tooltip_says_nearest_boundary(world: &mut BddWorld) {
    assert_accessible_contains(world, "nearest");
}

#[then("the tooltip says pausing over a curve previews the extension and clicking applies it")]
fn tooltip_says_preview_and_apply(world: &mut BddWorld) {
    assert_accessible_contains(world, "preview");
}

#[then(
    "the tooltip says the operation creates a coincident constraint between the extended endpoint and boundary curve"
)]
fn tooltip_says_coincident_constraint(world: &mut BddWorld) {
    assert_accessible_contains(world, "coincident");
}

#[when("the user clicks the horizontal segment near its right endpoint")]
#[when("the user clicks the same curve pick location again")]
fn click_horizontal_near_right_end(world: &mut BddWorld) {
    super::constraint_ops::set_camera_view(
        world,
        [-0.5, -3.0, 15.0],
        [-0.5, -3.0, 5.0],
        "extend-aim-right",
    );
    click_viewport_offset(world, 0, 0);
}

#[when("the user clicks the horizontal segment near its right endpoint twice")]
fn click_horizontal_near_right_end_twice(world: &mut BddWorld) {
    click_horizontal_near_right_end(world);
    click_horizontal_near_right_end(world);
}

#[then("the horizontal segment extends to meet the vertical boundary")]
#[then("the extended horizontal segment remains joined to the vertical boundary")]
#[then("the accepted extension remains unchanged")]
fn horizontal_extended_to_boundary(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let horiz = sketch3d_entities(world, sid)
        .into_iter()
        .find(|e| e.kind == "line")
        .expect("expected horizontal line entity");
    let max_x = horiz
        .points
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter_map(|p| p.as_ref()?.first().copied())
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (max_x - 2.0).abs() < 1e-2,
        "expected horizontal segment extended to X = 2.0 cm (20 mm), got {max_x}"
    );
}

#[then("Extend ends and the status returns to Ready")]
fn extend_ends_status_ready(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Ready"),
        "expected Ready status after ending Extend, got {text:?}"
    );
}

#[then("the extension is undone")]
#[then("the horizontal segment returns to its original endpoint")]
fn extension_undone_original_endpoint(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let horiz = sketch3d_entities(world, sid)
        .into_iter()
        .find(|e| e.kind == "line")
        .expect("expected horizontal line entity after undo");
    let max_x = horiz
        .points
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter_map(|p| p.as_ref()?.first().copied())
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        max_x.abs() < 1e-2,
        "expected horizontal segment restored to X = 0.0 cm, got {max_x}"
    );
}

#[then("the vertical boundary remains visible")]
fn vertical_boundary_remains_visible(world: &mut BddWorld) {
    let rows = sketch3d_entities(world, active_sketch3d_index(world));
    let lines: Vec<_> = rows.into_iter().filter(|row| row.kind == "line").collect();
    assert_eq!(
        lines.len(),
        2,
        "expected the horizontal line and the boundary in {lines:?}"
    );
    let wanted = BOUNDARY.map(|end| Some(end.to_vec())).to_vec();
    assert_eq!(
        lines[1].points.as_ref(),
        Some(&wanted),
        "ends of the boundary"
    );
    let [low, high] = BOUNDARY;
    let middle = [0, 1, 2].map(|axis| (low[axis] + high[axis]) / 2.0 + [0.0, 1.0, 0.0][axis]);
    super::curve_look::at_place(
        world,
        middle,
        super::curve_look::PURPLE,
        super::curve_look::Stroke::Solid,
    );
}
