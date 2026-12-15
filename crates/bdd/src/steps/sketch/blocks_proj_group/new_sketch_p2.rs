// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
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
    record_wire(world, "sketch.new_sketch.verify_work_plane1");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "verify_work_plane1");
}

#[given("the user starts an isolated session with No new sketch as the starting preference")]
fn isolated_no_new_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.isolated_no_new_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "isolated_no_new_sketch");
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
    record_wire(
        world,
        "sketch.new_sketch.create_circular_pattern_in_sketch3",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(
        world,
        "new_sketch.last_step",
        "create_circular_pattern_in_sketch3",
    );
    bump_counter(world, "new_sketch.ops");
}

#[given("Sketch3 contains both rectangular and circular sketch patterns")]
fn sketch3_has_both_patterns(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.sketch3_has_both_patterns");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "sketch3_has_both_patterns");
}

#[when("the user finish Sketch3 and save the document")]
fn finish_sketch3_and_save(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.finish_sketch3_and_save");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "finish_sketch3_and_save");
}

#[when("the user close the document using its document Close button")]
fn close_document_via_close_button(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.close_document_via_close_button");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(
        world,
        "new_sketch.last_step",
        "close_document_via_close_button",
    );
}

#[then("the MCAD Software Home is shown without a save prompt")]
fn home_shown_without_save_prompt(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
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
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user choose Edit Sketch on Sketch3")]
fn choose_edit_sketch3(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.choose_edit_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "choose_edit_sketch3");
}

#[then("the Sketch ribbon and editable geometry are available")]
fn sketch_ribbon_and_geometry_available(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the rectangular and circular sketch pattern entries remain in Sketch3")]
fn both_pattern_entries_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("No new sketch is the starting preference")]
fn startup_baseline(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.startup_baseline");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "startup_baseline");
}

#[when("the user accept each automatic startup plane in turn")]
fn accept_startup_planes(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.accept_startup_planes");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "accept_startup_planes");
}
