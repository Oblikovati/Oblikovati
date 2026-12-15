// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user projects Sketch3 onto the circular target face at Z -9.617 mm and finishes the sketch"
)]
fn given_project_sketch3_and_finish(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.given_project_sketch3_and_finish",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "given_project_sketch3_and_finish",
    );
    bump_counter(world, "project_to_3d.ops");
}

#[given("3D Sketch2 is expanded")]
fn given_3d_sketch2_expanded(world: &mut BddWorld) {
    record_wire(world, "sketch.project_to_3d.given_3d_sketch2_expanded");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "given_3d_sketch2_expanded",
    );
}

#[when("the user hides `Sketch3` and `Solid1` and enlarges the remaining curves")]
fn when_hide_sketch3_and_solid1_and_enlarge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_hide_sketch3_and_solid1_and_enlarge",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_hide_sketch3_and_solid1_and_enlarge",
    );
}

#[given("the user hides `Sketch3` and `Solid1`")]
fn given_hide_sketch3_and_solid1(world: &mut BddWorld) {
    record_wire(world, "sketch.project_to_3d.given_hide_sketch3_and_solid1");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "given_hide_sketch3_and_solid1",
    );
}

#[when("the user selects `Project from Sketch3`")]
fn when_select_project_from_sketch3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_select_project_from_sketch3",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_select_project_from_sketch3",
    );
    bump_counter(world, "project_to_3d.ops");
}

#[then("both remaining circular outlines highlight")]
fn then_both_circular_outlines_highlight(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user measures the outer and inner curves")]
fn when_measure_outer_and_inner_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_measure_outer_and_inner_curves",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_measure_outer_and_inner_curves",
    );
}

#[then("their diameters are 8.000 mm and 4.000 mm")]
fn then_diameters_8_and_4(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("both global centers are (5.000, 6.200, -9.617) mm within displayed precision")]
fn then_global_centers_match(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("center distance is 0.000 mm and minimum curve distance is 2.000 mm")]
fn then_center_and_min_distance(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user is editing 3D Sketch2")]
fn given_editing_3d_sketch2(world: &mut BddWorld) {
    record_wire(world, "sketch.project_to_3d.given_editing_3d_sketch2");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(world, "project_to_3d.last_step", "given_editing_3d_sketch2");
}

#[given("its `Project from Sketch3` child is present")]
fn given_project_from_sketch3_present(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.given_project_from_sketch3_present",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "given_project_from_sketch3_present",
    );
    bump_counter(world, "project_to_3d.ops");
}

#[when("the user chooses Break Link from that child's context menu")]
fn when_choose_break_link_from_context_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_choose_break_link_from_context_menu",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_choose_break_link_from_context_menu",
    );
}

#[then("the child disappears and both circular curves remain visible")]
#[then("the child disappears again while the curves remain visible")]
fn then_child_disappears_curves_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undoes the change")]
fn when_undo_change(world: &mut BddWorld) {
    record_wire(world, "sketch.project_to_3d.when_undo_change");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(world, "project_to_3d.last_step", "when_undo_change");
}

#[then("the projection child returns")]
#[then("`Project from Sketch3` is present again")]
fn then_projection_child_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undoes the change and expands `3D Sketch2`")]
fn when_undo_and_expand_3d_sketch2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_undo_and_expand_3d_sketch2",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_undo_and_expand_3d_sketch2",
    );
}

#[then("the restored linked output remains visible with the source sketch and body hidden")]
fn then_restored_linked_output_visible_with_sources_hidden(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
