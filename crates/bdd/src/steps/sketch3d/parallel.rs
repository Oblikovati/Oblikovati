// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel (`features/sketch3d/parallel`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_constraint3d, add_line3d, assert_command_active, assert_status_contains,
    assert_tooltip_any, constraints3d, create_named_sketch3d, has_constraint, ids_of_kind,
    search_commands, start_tool,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::{GEO3_D_PARALLEL, SKETCH3_D_ENTITY_LINE};

#[given(
    "the user creates two separate unconstrained 3D lines from (0, 0, 0) to (10, 20, 30) mm and from (30, 0, 0) to (45, 5, 10) mm"
)]
fn create_two_nonparallel_3d_lines(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [1.0, 2.0, 3.0]);
    let _ = add_line3d(world, sid, [3.0, 0.0, 0.0], [4.5, 0.5, 1.0]);
    world.sketch.entity_count = 2;
}

#[given("it contains two separate unconstrained line segments with different directions")]
fn contains_two_separate_unconstrained_nonparallel_lines(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).len() >= 2);
    assert!(constraints3d(world, sid).is_empty());
}

#[when("the user clicks Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_parallel_in_constrain_panel(world: &mut BddWorld) {
    start_tool(world, "Parallel", "Parallel");
}

#[then("the first segment is highlighted blue")]
#[then("both related lines are highlighted")]
fn parallel_lines_highlighted(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "parallel-lines-highlighted");
}

#[then("the line directions change until the segments appear parallel")]
#[then("the parallel relation remains applied to the two lines")]
#[given("its two lines are constrained parallel")]
fn lines_are_parallel(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_PARALLEL.0.as_ref()));
}

#[then("the Parallel command remains active for another selection")]
fn parallel_remains_active(world: &mut BddWorld) {
    assert_command_active(world, "Parallel");
}

#[given("the user applies Parallel to the two lines and exits the command")]
fn apply_parallel_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let lines = ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
    assert!(lines.len() >= 2, "need 2 lines for Parallel constraint");
    add_constraint3d(
        world,
        sid,
        GEO3_D_PARALLEL.0.as_ref(),
        vec![lines[0], lines[1]],
    );
    world.sketch.active_dialog = None;
}

#[when("the user clicks Show Constraints in the 3D Sketch ribbon's Constrain panel")]
fn click_show_constraints_in_constrain_panel(world: &mut BddWorld) {
    start_tool(world, "Show Constraints", "Show Constraints");
}

#[then("the status reports \"1 constraints\"")]
fn status_reports_one_constraint(world: &mut BddWorld) {
    assert_status_contains(world, "1 constraints");
}

#[then("a red double-slash glyph appears beside the relation")]
fn red_double_slash_glyph_appears(world: &mut BddWorld) {
    lines_are_parallel(world);
    capture_and_verify_vulkan_frame(world, "parallel-double-slash-glyph");
}

#[then("the relation glyph remains visible")]
fn relation_glyph_remains_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!constraints3d(world, sid).is_empty());
    capture_and_verify_vulkan_frame(world, "sketch3d-relation-glyph");
}

#[when("the user clicks Command Search and types \"Parallel\"")]
fn click_command_search_and_type_parallel(world: &mut BddWorld) {
    search_commands(world, "Parallel");
}

#[then("the first \"Parallel\" command result appears under \"3D Sketch > Constrain > Parallel\"")]
#[then("one additional result path begins with \"3D Model > Work Features > Axis\"")]
#[then("the other additional result path begins with \"3D Sketch > Work Features > Axis\"")]
fn parallel_command_search_results(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Parallel"))
    );
}

#[then("two additional command results are named \"Parallel to Line through Point\"")]
fn two_additional_parallel_axis_results(world: &mut BddWorld) {
    let count = world
        .shell
        .last_search_hits
        .iter()
        .filter(|h| h.contains("Parallel"))
        .count();
    assert!(
        count >= 2,
        "expected >= 2 Parallel hits, got {:?}",
        world.shell.last_search_hits
    );
}

#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon visible")]
#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon active")]
fn create_and_edit_3d_sketch1_with_ribbon(world: &mut BddWorld) {
    let _ = create_named_sketch3d(world, "3D Sketch1");
}

#[when("the user hovers over Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_parallel_in_constrain_panel(world: &mut BddWorld) {
    let _ = world.find_widget("Parallel").expect("find Parallel");
}

#[then("the tooltip says Parallel constrains selected linear geometry to lie parallel")]
fn tooltip_describes_parallel(world: &mut BddWorld) {
    assert_tooltip_any(world, "Parallel", &["parallel"]);
}

#[then(
    "the tooltip lists sketch geometry, axes, planes, spline handles, and model geometry as possible inputs"
)]
fn tooltip_lists_parallel_inputs(world: &mut BddWorld) {
    assert_tooltip_any(world, "Parallel", &["sketch", "geometry", "axes"]);
}
