// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use super::{new_sketch_tool, ops};
use crate::steps::{
    expect,
    shell::browser_tree::tree,
    sketch::{model_checks, panel_checks},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/new-sketch/solid-offset-two-sketches.opd` is open with Sketch1 and Sketch2")]
fn open_solid_offset_two_sketches(world: &mut BddWorld) {
    new_sketch_tool::open_part(
        world,
        "fixtures/cad/new-sketch/solid-offset-two-sketches.opd",
    );
    new_sketch_tool::has_only(world, &["Sketch1", "Sketch2"]);
}

#[given("Work Plane1 is 5 mm offset from the top planar face")]
fn verify_work_plane1(world: &mut BddWorld) {
    let face = new_sketch_tool::front_of_body(world);
    let plane = new_sketch_tool::work_plane_height(world, "Work Plane1");
    let gap = plane - face[2];
    assert!(
        (gap - 0.5).abs() < 1.0e-6,
        "Work Plane1: expected 0.5 cm, got {gap}"
    );
}

#[given("the user starts an isolated session with No new sketch as the starting preference")]
fn isolated_no_new_sketch(world: &mut BddWorld) {
    world.launch_app(&[]).expect("launch the application");
    new_sketch_tool::startup_is(world, "No new sketch");
}

#[given("three earlier part documents have been created and closed in this session")]
fn three_earlier_parts(world: &mut BddWorld) {
    for number in 1..=3 {
        new_sketch_tool::create_metric_part(world);
        new_sketch_tool::close_tab(world, &format!("Part{number}"));
    }
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open in an oblique Home View")]
fn open_solid_10_oblique(world: &mut BddWorld) {
    new_sketch_tool::open_part(world, "fixtures/cad/new-sketch/solid-10.opd");
    model_checks::view_is_oblique(world);
}

#[given(
    "a writable copy of `fixtures/cad/new-sketch/pattern-candidate.opd` is open with Sketch3 in edit mode"
)]
fn open_pattern_candidate_sketch3(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/new-sketch/pattern-candidate.opd",
        "Sketch3",
    );
}

#[given(
    "the user creates a circular sketch pattern with three instances spanning 120 degrees around the origin from the independent oblique line in Sketch3"
)]
fn create_circular_pattern_in_sketch3(world: &mut BddWorld) {
    new_sketch_tool::create_circular_pattern(world);
}

#[given("Sketch3 contains both rectangular and circular sketch patterns")]
fn sketch3_has_both_patterns(world: &mut BddWorld) {
    both_pattern_entries_remain(world);
}

#[when("the user finish Sketch3 and save the document")]
fn finish_sketch3_and_save(world: &mut BddWorld) {
    ops::finish_and_save(world);
}

#[when("the user close the document using its document Close button")]
fn close_document_via_close_button(world: &mut BddWorld) {
    let name = new_sketch_tool::active_name(world).expect("an active document");
    new_sketch_tool::close_tab(world, &name);
}

#[then("the MCAD Software Home is shown without a save prompt")]
fn home_shown_without_save_prompt(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::text_shown(world, &["Home", "Recent"]);
}

#[when("the user open the saved native working copy from its folder using the file picker")]
fn reopen_saved_working_copy(world: &mut BddWorld) {
    new_sketch_tool::open_saved_copy(world);
}

#[then("the saved model browser and geometry load")]
fn saved_browser_and_geometry_load(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1", "Sketch3"], true);
}

#[when("the user choose Edit Sketch on Sketch3")]
fn choose_edit_sketch3(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Sketch3", "Edit Sketch");
}

#[then("the Sketch ribbon and editable geometry are available")]
fn sketch_ribbon_and_geometry_available(world: &mut BddWorld) {
    new_sketch_tool::is_in_edit(world, true);
    model_checks::edited_sketch_is(world, "Sketch3");
    world.sketch.active_sketch_index = Some(ops::sketch_index_named(world, "Sketch3"));
    expect::sketch_has(world, "line", 1);
}

#[then("the rectangular and circular sketch pattern entries remain in Sketch3")]
fn both_pattern_entries_remain(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Rectangular Pattern", true);
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[when("the user accept each automatic startup plane in turn")]
fn accept_startup_planes(world: &mut BddWorld) {
    for plane in ["x-y", "y-z", "x-z"] {
        new_sketch_tool::set_startup(world, plane);
        new_sketch_tool::startup_is(world, plane);
    }
}
