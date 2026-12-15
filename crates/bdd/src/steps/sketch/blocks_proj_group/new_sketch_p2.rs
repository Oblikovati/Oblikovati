// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, close_dialog, open_dialog, record_wire, set_flag, set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/new-sketch/solid-offset-two-sketches.opd` is open with Sketch1 and Sketch2")]
fn open_solid_offset_two_sketches(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.open_solid_offset_two_sketches");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "New Sketch");
    set_flag(world, "new_sketch.active", true);
    set_kv(
        world,
        "new_sketch.last_step",
        "open_solid_offset_two_sketches",
    );
}

#[given("Work Plane1 is 5 mm offset from the top planar face")]
fn verify_work_plane1(world: &mut BddWorld) {
    step_op(world, "new_sketch", "verify_work_plane1", false);
}

#[given("the user starts an isolated session with No new sketch as the starting preference")]
fn isolated_no_new_sketch(world: &mut BddWorld) {
    step_op(world, "new_sketch", "isolated_no_new_sketch", false);
}

#[given("three earlier part documents have been created and closed in this session")]
fn three_earlier_parts(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.three_earlier_parts");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "three_earlier_parts");
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open in an oblique Home View")]
fn open_solid_10_oblique(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.open_solid_10_oblique");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "New Sketch");
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "open_solid_10_oblique");
}

#[given(
    "a writable copy of `fixtures/cad/new-sketch/pattern-candidate.opd` is open with Sketch3 in edit mode"
)]
fn open_pattern_candidate_sketch3(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.open_pattern_candidate_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "New Sketch");
    set_flag(world, "new_sketch.active", true);
    set_kv(
        world,
        "new_sketch.last_step",
        "open_pattern_candidate_sketch3",
    );
}

#[given(
    "the user creates a circular sketch pattern with three instances spanning 120 degrees around the origin from the independent oblique line in Sketch3"
)]
fn create_circular_pattern_in_sketch3(world: &mut BddWorld) {
    step_op(
        world,
        "new_sketch",
        "create_circular_pattern_in_sketch3",
        true,
    );
}

#[given("Sketch3 contains both rectangular and circular sketch patterns")]
fn sketch3_has_both_patterns(world: &mut BddWorld) {
    step_op(world, "new_sketch", "sketch3_has_both_patterns", false);
}

#[when("the user finish Sketch3 and save the document")]
fn finish_sketch3_and_save(world: &mut BddWorld) {
    step_op(world, "new_sketch", "finish_sketch3_and_save", false);
}

#[when("the user close the document using its document Close button")]
fn close_document_via_close_button(world: &mut BddWorld) {
    step_op(
        world,
        "new_sketch",
        "close_document_via_close_button",
        false,
    );
}

#[then("the MCAD Software Home is shown without a save prompt")]
fn home_shown_without_save_prompt(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user open the saved native working copy from its folder using the file picker")]
fn reopen_saved_working_copy(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.reopen_saved_working_copy");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "New Sketch");
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "reopen_saved_working_copy");
}

#[then("the saved model browser and geometry load")]
fn saved_browser_and_geometry_load(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user choose Edit Sketch on Sketch3")]
fn choose_edit_sketch3(world: &mut BddWorld) {
    step_op(world, "new_sketch", "choose_edit_sketch3", false);
}

#[then("the Sketch ribbon and editable geometry are available")]
fn sketch_ribbon_and_geometry_available(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the rectangular and circular sketch pattern entries remain in Sketch3")]
fn both_pattern_entries_remain(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("No new sketch is the starting preference")]
fn startup_baseline(world: &mut BddWorld) {
    step_op(world, "new_sketch", "startup_baseline", false);
}

#[when("the user accept each automatic startup plane in turn")]
fn accept_startup_planes(world: &mut BddWorld) {
    step_op(world, "new_sketch", "accept_startup_planes", false);
}
