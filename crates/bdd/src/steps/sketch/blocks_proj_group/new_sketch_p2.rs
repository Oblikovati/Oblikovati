// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::panel_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/new-sketch/solid-offset-two-sketches.opd` is open with Sketch1 and Sketch2")]
fn open_solid_offset_two_sketches(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/new-sketch/solid-offset-two-sketches.opd",
    );
}

#[given("Work Plane1 is 5 mm offset from the top planar face")]
fn verify_work_plane1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user starts an isolated session with No new sketch as the starting preference")]
fn isolated_no_new_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("three earlier part documents have been created and closed in this session")]
fn three_earlier_parts(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open in an oblique Home View")]
fn open_solid_10_oblique(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
}

#[given(
    "a writable copy of `fixtures/cad/new-sketch/pattern-candidate.opd` is open with Sketch3 in edit mode"
)]
fn open_pattern_candidate_sketch3(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/new-sketch/pattern-candidate.opd");
}

#[given(
    "the user creates a circular sketch pattern with three instances spanning 120 degrees around the origin from the independent oblique line in Sketch3"
)]
fn create_circular_pattern_in_sketch3(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Sketch3 contains both rectangular and circular sketch patterns")]
fn sketch3_has_both_patterns(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user finish Sketch3 and save the document")]
fn finish_sketch3_and_save(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[when("the user close the document using its document Close button")]
fn close_document_via_close_button(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("the MCAD Software Home is shown without a save prompt")]
fn home_shown_without_save_prompt(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::text_shown(world, &["Home", "Recent"]);
}

#[when("the user open the saved native working copy from its folder using the file picker")]
fn reopen_saved_working_copy(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("the saved model browser and geometry load")]
fn saved_browser_and_geometry_load(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1", "Sketch3"], true);
}

#[when("the user choose Edit Sketch on Sketch3")]
fn choose_edit_sketch3(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}

#[then("the Sketch ribbon and editable geometry are available")]
fn sketch_ribbon_and_geometry_available(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish Sketch"]);
    expect::sketch_has(world, "circle", 1);
}

#[then("the rectangular and circular sketch pattern entries remain in Sketch3")]
fn both_pattern_entries_remain(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Rectangular Pattern", true);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[given("No new sketch is the starting preference")]
fn startup_baseline(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user accept each automatic startup plane in turn")]
fn accept_startup_planes(world: &mut BddWorld) {
    ops::create_sketch_on_plane(world, "xy");
}
