// SPDX-License-Identifier: GPL-2.0-only
//! Gizmo, Locate, Orient, inline inputs, and context-menu steps for 3D Sketch -> 3D Transform (#4303).

use super::triad;
use crate::{
    steps::{
        expect,
        sketch3d::{
            constraint_ops::aim_and_click_3d_point,
            shared_live::{active_sketch3d_index, assert_accessible_contains, sketch3d_entities},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const ARM_BEFORE: &str = "3D Transform: arm of the X axis before Orient";

#[given("a three-axis transform gizmo is visible")]
#[then("a three-axis transform gizmo appears around the selected geometry")]
fn gizmo_visible(world: &mut BddWorld) {
    triad::aim_oblique(world);
    triad::assert_at_target(world);
    for axis in ["Move X", "Move Y", "Move Z"] {
        triad::shown(world, axis);
    }
}

/// The earlier step aimed the camera at the endpoint.
#[then("the transform gizmo is displayed at the picked endpoint")]
fn gizmo_at_endpoint(world: &mut BddWorld) {
    triad::assert_at_target(world);
}

/// In the front view, X pointed to the right before, and Y Axis points up.
#[then("the transform triad changes orientation")]
fn triad_changes_orientation(world: &mut BddWorld) {
    let before = world.sketch.kv.get(ARM_BEFORE).cloned();
    let arm = triad::arm(world, "Move X");
    assert_ne!(before, Some(format!("{arm:?}")), "arm of the X axis");
    let [x, y] = arm;
    assert!(y < -20 && x.abs() <= 3, "X axis: expected up, got {arm:?}");
}

#[given("Locate is enabled")]
fn given_locate_enabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "Locate");
}

#[given("Orient is enabled")]
fn given_orient_enabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "Orient");
}

#[given("a second straight segment has a visible endpoint")]
fn second_segment_has_visible_endpoint(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        sketch3d_entities(world, sid).len() >= 2,
        "expected at least 2 segments in active 3D sketch"
    );
}

#[when("the user drags the rotation handle")]
fn drag_rotation_handle(world: &mut BddWorld) {
    triad::aim_oblique(world);
    // From the middle of the arc between Z and X to the direction between Z and minus X.
    let ([x, z], [turn, center]) = (
        ["Move X", "Move Z"].map(|axis| triad::arm(world, axis)),
        ["Rotate Y", triad::TRIAD].map(|name| triad::place(world, name)),
    );
    let way = [0, 1].map(|axis| center[axis] + (z[axis] - x[axis]) / 2 - turn[axis]);
    triad::drag_handle(world, "Rotate Y", &["Y Angle"], way);
}

#[when("the user drags a square handle on the gizmo")]
fn drag_square_handle(world: &mut BddWorld) {
    triad::aim_front(world);
    triad::drag_handle(world, "Move XY", &["X", "Y"], [60, -40]);
}

#[when("the user right-clicks the segment")]
fn right_click_segment(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_nth_entity(world, "line", 0);
}

#[when("the user clicks Locate")]
fn click_locate(world: &mut BddWorld) {
    world.click_widget("Locate").expect("click Locate");
}

#[when("the user clicks Orient")]
fn click_orient(world: &mut BddWorld) {
    world.click_widget("Orient").expect("click Orient");
}

#[when("the user clicks the endpoint of the second segment")]
fn click_second_segment_endpoint(world: &mut BddWorld) {
    aim_and_click_3d_point(world, [0.0, 2.0, 1.0]);
}

#[when("the user clicks \"Y Axis\" in the model browser")]
fn click_y_axis_in_browser(world: &mut BddWorld) {
    let arm = triad::arm(world, "Move X");
    let arm = format!("{arm:?}");
    world.sketch.kv.insert(ARM_BEFORE.into(), arm);
    world
        .click_widget("Y Axis")
        .expect("click Y Axis in model browser");
}

#[then("the status prompt reads \"Select point, line, arc, vertex, edge or face\"")]
fn status_prompt_locate(world: &mut BddWorld) {
    expect::status(world, &["Select point, line, arc, vertex, edge or face"]);
}

#[then(
    "the status prompt reads \"Orient triad axis direction to vertex, point, edge, line, axis, or plane normal\""
)]
fn status_prompt_orient(world: &mut BddWorld) {
    let prompt = "Orient triad axis direction to vertex, point, edge, line, axis, or plane normal";
    expect::status(world, &[prompt]);
}

#[then("the drag tooltip says \"Drag to rotate\"")]
fn drag_tooltip_says_rotate(world: &mut BddWorld) {
    world.hover_widget("Rotate Y").expect("hover the handle");
    assert_accessible_contains(world, "Drag to rotate");
}

#[then("an inline angle input appears for the Y axis")]
fn inline_angle_input_y(world: &mut BddWorld) {
    assert_eq!(triad::shown(world, "Y Angle").role, "text");
}

#[then("the input initially displays \"0.0\"")]
fn input_starts_at_zero(world: &mut BddWorld) {
    triad::assert_first_values(world, "0.0");
}

#[then("both inputs initially display \"0.0\"")]
fn both_inputs_start_at_zero(world: &mut BddWorld) {
    triad::assert_first_values(world, "0.0 0.0");
}

#[then("an inline X coordinate field displays \"0.0\"")]
#[then("the inline X coordinate field displays \"0.0\"")]
fn inline_input_displays_zero(world: &mut BddWorld) {
    assert_eq!(triad::shown(world, "X").value, "0.0", "field X");
}

#[then("the selected segment remains visibly selected")]
#[then("the source segment remains visibly selected")]
fn sketch_entities_remain_present(world: &mut BddWorld) {
    triad::assert_segment_highlighted(world);
}

#[then("the segment returns to its purple unselected appearance")]
fn segment_returns_unselected_purple(world: &mut BddWorld) {
    triad::assert_segment_plain(world);
    super::super::assertions::assert_unselected_entities(world, 1);
}

#[then("the sketch geometry remains unchanged")]
#[then("both segments remain unchanged")]
fn sketch_geometry_is_the_same(world: &mut BddWorld) {
    triad::assert_same_geometry(world);
}

#[then("inline coordinate inputs appear for the X and Y axes")]
fn inline_coord_inputs_xy(world: &mut BddWorld) {
    for axis in ["X", "Y"] {
        assert_eq!(triad::shown(world, axis).role, "text", "{axis}");
    }
}

#[then("the adjacent context menu includes \"Repeat 3D Transform\"")]
fn context_menu_includes_repeat_transform(world: &mut BddWorld) {
    assert_accessible_contains(world, "Repeat 3D Transform");
}
