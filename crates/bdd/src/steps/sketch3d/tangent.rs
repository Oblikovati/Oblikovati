// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Tangent (`features/sketch3d/tangent`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_constraint3d, assert_status_contains, has_constraint, ids_of_kind,
    search_commands, start_tool, tap_key_live,
};
use super::shared_live::add_entity_3d;
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::{
    GEO3_D_COINCIDENT, GEO3_D_TANGENT, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, SKETCH3_D_ENTITY_LINE,
};

#[given(
    "the user creates a Control Vertex Spline using (-50, 0, 0), (-40, 15, 5), and (-30, 0, 0) mm"
)]
fn create_control_vertex_spline(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let pts = Some(vec![
        Some(vec![-5.0, 0.0, 0.0]),
        Some(vec![-4.0, 1.5, 0.5]),
        Some(vec![-3.0, 0.0, 0.0]),
    ]);
    let res = add_entity_3d(
        world,
        sid,
        SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref(),
        pts,
        false,
    );
    world.sketch.last_spline_endpoint_id = res.point_i_ds.and_then(|ids| ids.last().copied());
    world.sketch.entity_count += 1;
}

#[given(
    "the user creates a line from the spline endpoint to (-10, -10, 5) mm, snapping its start to the spline endpoint"
)]
fn create_line_snapped_to_spline_endpoint(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let pts = Some(vec![
        Some(vec![-3.0, 0.0, 0.0]),
        Some(vec![-1.0, -1.0, 0.5]),
    ]);
    let res = add_entity_3d(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref(), pts, false);
    if let (Some(line_start), Some(spline_end)) = (
        res.point_i_ds.and_then(|ids| ids.first().copied()),
        world.sketch.last_spline_endpoint_id,
    ) {
        add_constraint3d(
            world,
            sid,
            GEO3_D_COINCIDENT.0.as_ref(),
            vec![line_start, spline_end],
        );
    }
    world.sketch.entity_count += 1;
}

#[when("the user clicks Command Search and types \"Tangent\"")]
fn click_command_search_and_type_tangent(world: &mut BddWorld) {
    search_commands(world, "Tangent");
}

#[then("the first visible result is \"Tangent\" under \"3D Sketch > Constrain > Tangent\"")]
#[then("one further result path begins with \"3D Sketch > Work Features\"")]
#[then("another further result path begins with \"3D Model > Work Features\"")]
fn tangent_search_results(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[then("two further visible results are named \"Tangent to Surface and Parallel to Plane\"")]
fn two_tangent_plane_results(world: &mut BddWorld) {
    let name = "Tangent to Surface and Parallel to Plane";
    super::command_search::rows_with_name(world, name, 2);
}

#[given("3D Sketch1 is active and the control-vertex spline is connected to the line")]
fn sketch1_active_spline_connected_to_line(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let has_spline =
        !ids_of_kind(world, sid, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.as_ref()).is_empty();
    let has_line = !ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).is_empty();
    assert!(
        has_spline && has_line,
        "expected CV spline and connected line"
    );
}

#[when("the user clicks Tangent")]
fn click_tangent_in_gallery(world: &mut BddWorld) {
    start_tool(world, "Tangent", "Tangent");
}

#[then("the status prompt reads \"Select spline\"")]
fn status_prompt_select_spline(world: &mut BddWorld) {
    assert_status_contains(world, "Select spline");
}

/// The middle of the curve: three control points give a curve of degree 2, and its middle is
/// (P0 + 2 P1 + P2) / 4.
#[when("the user clicks the spline")]
fn click_the_spline(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_3d_point(world, [-4.0, 0.75, 0.25]);
}

#[when("the user clicks the connected line")]
fn click_the_connected_line(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, "line", 0);
}

#[then("the spline is highlighted blue")]
#[then("the selected spline remains highlighted green")]
fn tangent_spline_highlight_frame(world: &mut BddWorld) {
    super::pick_colour::is_highlighted(world);
}

#[then("the status prompt reads \"Select connected curve\"")]
fn status_prompt_select_connected_curve(world: &mut BddWorld) {
    assert_status_contains(world, "Select connected curve");
}

#[then("the projected arrangement of the connected curves changes")]
fn projected_arrangement_changes(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_TANGENT.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "tangent-applied");
}

#[then("the command returns to the \"Select spline\" prompt")]
fn command_returns_to_select_spline(world: &mut BddWorld) {
    assert_status_contains(world, "Select spline");
}

#[when("the user presses Escape before selecting the connected curve")]
fn press_escape_before_connected_curve(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
}

#[then("the Tangent command ends")]
fn tangent_command_ends(world: &mut BddWorld) {
    assert_status_contains(world, "Ready");
}

#[then("the status prompt returns to \"Ready\"")]
fn status_prompt_returns_to_ready(world: &mut BddWorld) {
    assert_status_contains(world, "Ready");
}

#[then("no relation-induced change in the projected curve arrangement is visible")]
fn no_relation_induced_change_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!has_constraint(world, sid, GEO3_D_TANGENT.0.as_ref()));
}
