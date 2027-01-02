// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> On Face (`features/sketch3d/on-face`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_line3d, aim_and_click_3d_point, aim_and_click_nth_entity,
    assert_has_constraint, assert_status_contains, assert_ui_contains, bodies_list,
    click_panel_button, create_named_sketch3d, has_constraint, ids_of_kind, search_commands,
    tap_key_live,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::{GEO3_D_ON_FACE, SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT};

#[when("the user clicks Command Search and types \"On Face\"")]
fn click_command_search_and_type_on_face(world: &mut BddWorld) {
    search_commands(world, "On Face");
}

#[then("a command result appears under \"3D Sketch > Constrain > On Face\"")]
#[then(
    "a further visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
fn command_result_on_face(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[given(
    "the user creates and edits 3D Sketch1 and creates a line from (-20, -12.5, 30) mm to (-10, -12.5, 30) mm"
)]
fn create_3d_sketch1_and_line_above_solid(world: &mut BddWorld) {
    let sid = create_named_sketch3d(world, "3D Sketch1");
    let _ = add_line3d(world, sid, [-2.0, -1.25, 3.0], [-1.0, -1.25, 3.0]);
    world.sketch.entity_count = 1;
}

#[given("its free line endpoint is above the visible top face of Solid1")]
fn free_endpoint_above_top_face(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!bodies_list(world).is_empty(), "expected visible Solid1");
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).is_empty());
}

#[when("the user clicks On Face in the 3D Sketch ribbon's Constrain panel")]
fn click_on_face_in_constrain_panel(world: &mut BddWorld) {
    click_panel_button(world, "Constrain", "On Face");
}

#[then("the status prompt reads \"Select point, line, arc or spline\"")]
fn status_prompt_select_source(world: &mut BddWorld) {
    assert_status_contains(world, "Select point, line, arc or spline");
}

#[when("the user clicks the line endpoint")]
fn click_on_face_line_endpoint(world: &mut BddWorld) {
    aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_POINT.0.as_ref(), 0);
}

#[when("the user clicks the solid face")]
fn click_on_face_solid_face(world: &mut BddWorld) {
    if super::shared_tool_lifecycle::click_front_of_box(world) {
        return;
    }
    aim_and_click_3d_point(world, [-2.5, -1.25, 0.0]);
}

#[then("the status prompt reads \"Select plane or select face for points\"")]
fn status_prompt_select_target(world: &mut BddWorld) {
    assert_status_contains(world, "Select plane or select face for points");
}

#[then("the line endpoint moves onto the face in the viewport")]
fn line_endpoint_moves_onto_face(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert_has_constraint(world, sid, GEO3_D_ON_FACE.0.as_ref());
    capture_and_verify_vulkan_frame(world, "on-face-endpoint-moved");
}

#[then("the displayed line projection changes")]
fn displayed_line_projection_changes(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_ON_FACE.0.as_ref()));
    super::assertions::assert_sketch3d_kind(world, "line", 1);
}

#[then("the On Face command remains active for another geometry selection")]
fn on_face_remains_active(world: &mut BddWorld) {
    assert!(
        !crate::steps::sketch3d::shared_live::status_text(world).eq_ignore_ascii_case("Ready"),
        "expected {} active",
        "On Face"
    );
    assert_status_contains(world, "Select point, line, arc or spline");
}

#[then("the endpoint remains on the face")]
fn endpoint_remains_on_face(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
    assert!(has_constraint(world, sid, GEO3_D_ON_FACE.0.as_ref()));
}

#[when("the user presses Escape before selecting a target")]
fn press_escape_before_target(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
}

#[then("the point pick cue remains visible")]
fn point_pick_cue_remains_visible(world: &mut BddWorld) {
    assert_ui_contains(world, &["Point"]);
}

#[then("no target face or plane is selected")]
fn no_target_face_or_plane_selected(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
    assert!(!has_constraint(world, sid, GEO3_D_ON_FACE.0.as_ref()));
}
