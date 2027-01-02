// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with Z Axis (`features/sketch3d/parallel-z`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_constraint3d, assert_command_active, assert_status_contains,
    assert_ui_contains, command_tooltip, constraints3d, create_sketch_with_entity,
    first_entity_of_kind, first_line_endpoints, has_constraint, set_camera_view, start_tool,
    tap_key_live,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{
        GEO3_D_PARALLEL_TO_Z_AXIS, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE,
        SKETCH3_D_ENTITY_SPLINE,
    },
    wire::SetSplineHandleArgs,
};

#[then("the first command result appears under \"3D Sketch > Constrain > Z Parallel\"")]
fn first_result_z_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[then("the next command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn second_result_xz_parallel(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[when("the user hovers over Z Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_z_parallel_in_ribbon(world: &mut BddWorld) {
    let _ = world.hover_widget("Z Parallel").expect("find Z Parallel");
}

#[then("the tooltip says selected linear geometry is constrained parallel to the Z axis")]
fn tooltip_describes_z_parallel(world: &mut BddWorld) {
    let tip = command_tooltip(world, "Z Parallel");
    assert!(
        tip.contains("parallel") && tip.contains("z axis"),
        "got {tip:?}"
    );
}

#[given("its free 3D line is unconstrained and not parallel to the Z reference")]
fn verify_free_3d_line_not_parallel_to_z(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let (a, b) = first_line_endpoints(world, sid);
    assert!((b[0] - a[0]).abs() > 1e-6 || (b[1] - a[1]).abs() > 1e-6);
    assert!(!has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref()
    ));
}

#[when("the user clicks Z Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_z_parallel_in_ribbon(world: &mut BddWorld) {
    start_tool(world, "Z Parallel", "Z Parallel");
}

#[then("a small red Z-axis relation glyph appears at the pointer")]
#[then("the Z-axis relation glyph remains visible")]
fn z_glyph_is_visible(world: &mut BddWorld) {
    super::marks::is_shown(world, "Parallel to Z Axis", true);
}

#[then("the line is no longer visible in its previous projected span")]
#[then("the spline changes shape and the handle changes direction")]
#[then("a Z-axis constraint glyph is visible beside the spline handle")]
fn z_parallel_visual_applied(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-z-applied");
}

#[then("the Parallel with Z Axis command remains active for another selection")]
fn parallel_z_remains_active(world: &mut BddWorld) {
    assert_command_active(world, "Z Parallel");
}

#[then("the Z-axis relation remains applied to the line")]
fn z_axis_relation_remains_applied(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref()
    ));
}

#[given("the user applies Z Parallel to the line and exits the command")]
fn apply_z_parallel_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let line = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).id;
    add_constraint3d(world, sid, GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref(), vec![line]);
}

#[given("the viewport is in the Front view")]
fn viewport_in_front_view(world: &mut BddWorld) {
    set_camera_view(
        world,
        [0.0, 0.0, 20.0],
        [0.0, 0.0, 0.0],
        "parallel-z-front-view",
    );
}

#[when("the user clicks the isolated point-like projection of the constrained line")]
fn click_parallel_z_line_projection(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 0);
}

#[when("the user clicks the body of the arc")]
fn click_parallel_z_arc_body(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_ARC.0.as_ref(), 0);
}

#[then("a \"1. Constraint\" cue remains beside the point-like projection")]
fn one_constraint_cue_remains(world: &mut BddWorld) {
    assert_ui_contains(world, &["1. Constraint"]);
}

#[given("the user creates and edits a 3D sketch containing a separately visible arc")]
fn create_3d_sketch_with_arc(world: &mut BddWorld) {
    let pts = vec![
        vec![0.0, 0.0, 0.0],
        vec![1.0, 0.0, 0.0],
        vec![0.0, 1.0, 0.0],
    ];
    create_sketch_with_entity(world, SKETCH3_D_ENTITY_ARC.0.as_ref(), pts);
}

#[given("the user starts Z Parallel and the prompt reads \"Select line\"")]
fn start_z_parallel_prompt_select_line(world: &mut BddWorld) {
    click_z_parallel_in_ribbon(world);
    assert_status_contains(world, "Select line");
}

#[then("the arc remains visibly unchanged")]
fn arc_remains_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_Z_AXIS.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-z-arc-unchanged");
}

#[then("the prompt still reads \"Select line\"")]
#[then("the prompt still reads \"Select line\" for another operand")]
fn prompt_still_reads_select_line(world: &mut BddWorld) {
    assert_status_contains(world, "Select line");
}

#[then("no new constraint glyph appears on the arc")]
fn no_new_constraint_glyph_on_arc(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(constraints3d(world, sid).is_empty());
}

#[when("the user presses Escape and clicks the same arc body")]
fn escape_and_click_arc_body(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
    super::shared_live::click_viewport_offset(world, 0, 0);
}

#[then("the arc can be selected in the ready state")]
fn arc_selected_in_ready_state(world: &mut BddWorld) {
    super::shared_live::assert_command_idle(world);
    crate::steps::expect::selected(world, 1);
}

#[given("the user creates and edits a 3D sketch containing a three-point interpolation spline")]
fn create_3d_sketch_with_three_point_spline(world: &mut BddWorld) {
    let pts = vec![
        vec![0.0, 0.0, 0.0],
        vec![1.0, 1.0, 0.5],
        vec![2.0, 0.0, 1.0],
    ];
    create_sketch_with_entity(world, SKETCH3_D_ENTITY_SPLINE.0.as_ref(), pts);
}

#[given("the user right-clicks an endpoint and chooses Activate Handle")]
fn right_click_endpoint_activate_handle(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let spline = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_SPLINE.0.as_ref()).id;
    let args = SetSplineHandleArgs {
        sketch_index: sid,
        spline,
        fit_point_index: 0,
        active: true,
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let _ = c
        .sketch3_d()
        .set_spline_handle(&args)
        .expect("setSplineHandle");
}

#[given("the endpoint handle is visible and separately pickable")]
fn endpoint_handle_visible_and_pickable(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "parallel-z-spline-handle-visible");
}

#[when("the user starts Z Parallel and clicks the endpoint handle")]
fn start_z_parallel_and_click_handle(world: &mut BddWorld) {
    click_z_parallel_in_ribbon(world);
    super::shared_live::click_viewport_offset(world, 0, 0);
}

#[when("the user presses Escape and shows all constraints")]
fn escape_and_show_all_constraints(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
    tap_key_live(world, "F8");
}
