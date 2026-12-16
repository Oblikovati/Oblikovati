// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel with XZ Plane (`features/sketch3d/parallel-xz-plane`) (#4303).

use super::constraint_ops::{
    add_constraint3d, assert_command_active, assert_search_hit, assert_status_contains,
    assert_ui_contains, current_sketch3d, first_entity_of_kind, has_constraint, start_tool,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::{GEO3_D_PARALLEL_TO_XZ_PLANE, SKETCH3_D_ENTITY_LINE};

#[when("the user clicks \"XZ Parallel\" in the gallery")]
fn click_xz_parallel_in_gallery(world: &mut BddWorld) {
    start_tool(world, "XZ Parallel", "XZ Parallel");
}

#[then("a translucent green plane highlight appears")]
fn translucent_green_plane_highlight_appears(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-xz-plane-highlight");
}

#[then("the command asks to select a line, arc, or spline again")]
fn command_asks_select_line_arc_or_spline_again(world: &mut BddWorld) {
    assert_status_contains(world, "Select line, arc or spline");
}

#[then("XZ Parallel remains active for another selection")]
fn xz_parallel_remains_active(world: &mut BddWorld) {
    assert_command_active(world, "XZ Parallel");
}

#[then("the line's visible projection remains unchanged")]
fn line_visible_projection_remains_unchanged(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-xz-unchanged");
}

#[then("one command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
fn one_result_xz_parallel(world: &mut BddWorld) {
    assert_search_hit(world, "XZ Parallel");
}

#[given("the user applies XZ Parallel to the line and exits the command")]
fn apply_xz_parallel_and_exit(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    let line = first_entity_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).id;
    add_constraint3d(
        world,
        sid,
        GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref(),
        vec![line],
    );
    world.sketch.active_dialog = None;
}

#[given("the line is constrained parallel with the XZ plane")]
fn line_is_constrained_parallel_xz(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref()
    ));
}

#[when("the user clicks the constrained line")]
fn click_constrained_line(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref()
    ));
    world
        .click_widget("Viewport")
        .expect("click constrained line");
}

#[then("a constraint glyph appears beside the line")]
fn constraint_glyph_appears_beside_line(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(has_constraint(
        world,
        sid,
        GEO3_D_PARALLEL_TO_XZ_PLANE.0.as_ref()
    ));
    capture_and_verify_vulkan_frame(world, "parallel-xz-glyph");
}

#[then("a \"1. Constraint\" cue remains beside the line")]
fn one_constraint_cue_remains_beside_line(world: &mut BddWorld) {
    assert_ui_contains(world, &["1. Constraint"]);
}
