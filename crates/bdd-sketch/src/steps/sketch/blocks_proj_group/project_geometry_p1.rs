// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::{ops, projection_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// What the step saw after the first Undo.
const FIRST_UNDO: &str = "projection_first_undo";

#[given("a writable copy of `fixtures/cad/project-geometry/source-circle.opd` is open")]
fn open_source_circle(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/project-geometry/source-circle.opd");
}

#[given("source Sketch1 is visible and contains the circle")]
fn source_sketch1_visible_circle(world: &mut BddWorld) {
    model_checks::sketch_is_shown(world, "Sketch1", true);
    let rows = assertions::sketch_entities(world, ops::sketch_index_named(world, "Sketch1"));
    assert!(
        rows.iter().any(|row| row.kind == "circle"),
        "Sketch1: {rows:?}"
    );
}

#[given("destination Sketch2 is being edited")]
fn destination_sketch2_edited(world: &mut BddWorld) {
    let index = ops::sketch_index_named(world, "Sketch2");
    ops::edit_and_sync(world, index);
}

#[given("source Sketch1 is visible and destination Sketch2 is being edited")]
fn source_sketch1_visible_dest_sketch2_edited(world: &mut BddWorld) {
    source_sketch1_visible_circle(world);
    destination_sketch2_edited(world);
}

#[when("the user invoke Project Geometry and select the outer source circle")]
fn invoke_project_select_source_circle(world: &mut BddWorld) {
    projection_tool::start(world);
    projection_tool::project_curve(world, "Sketch1", "circle");
}

#[when("the user press Escape and hide Sketch1")]
fn escape_and_hide_sketch1(world: &mut BddWorld) {
    projection_tool::leave(world);
    projection_tool::hide(world, "Sketch1");
}

#[then("a yellow projected circle remains in Sketch2")]
fn yellow_projected_circle_remains_sketch2(world: &mut BddWorld) {
    projection_tool::has_links(world, "circle", 1);
    projection_tool::is_yellow(world);
}

#[given(
    "a writable copy of `fixtures/cad/project-geometry/active-circle.opd` is open with Sketch3 being edited"
)]
fn open_active_circle_sketch3(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/project-geometry/active-circle.opd",
        "Sketch3",
    );
}

#[given("its circle belongs to active Sketch3")]
fn circle_belongs_to_active_sketch3(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch3");
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user invoke Project Geometry and select that circle")]
fn invoke_project_select_active_circle(world: &mut BddWorld) {
    projection_tool::start(world);
    projection_tool::click_curve(world, "Sketch3", "circle");
}

#[then("no new projected result is visibly isolated in this trial")]
fn no_new_projected_result(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when("the user invoke Project Geometry without selecting a reference")]
fn invoke_project_without_selecting(world: &mut BddWorld) {
    projection_tool::start(world);
}

#[then("the sketch returns to its prior geometry without an added visible projection")]
fn sketch_returns_prior_without_projection(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[given(
    "the user edits Sketch2, projects the visible Sketch1 circle, exits Project Geometry and hides Sketch1 in this session"
)]
fn setup_projected_circle_and_hide(world: &mut BddWorld) {
    destination_sketch2_edited(world);
    invoke_project_select_source_circle(world);
    escape_and_hide_sketch1(world);
}

#[given("the projected circle and hidden source are present")]
fn projected_circle_and_hidden_source_present(world: &mut BddWorld) {
    model_checks::sketch_is_shown(world, "Sketch1", false);
    yellow_projected_circle_remains_sketch2(world);
}

#[when("the user use the captured two Undo and two Redo actions")]
fn two_undo_two_redo(world: &mut BddWorld) {
    ops::undo(world);
    model_checks::sketch_is_shown(world, "Sketch1", true);
    projection_tool::has_links(world, "circle", 1);
    world
        .sketch
        .kv
        .insert(FIRST_UNDO.into(), "source shown".into());
    ops::undo(world);
    projection_tool::has_links(world, "circle", 0);
    ops::redo(world);
    projection_tool::has_links(world, "circle", 1);
    ops::redo(world);
}

#[then("the first Undo restores source visibility")]
fn first_undo_restored_visibility(world: &mut BddWorld) {
    let seen = world.sketch.kv.get(FIRST_UNDO).map(String::as_str);
    assert_eq!(seen, Some("source shown"), "the first Undo");
}

#[then("the final Redo restores the isolated yellow projected circle")]
fn final_redo_restores_yellow_circle(world: &mut BddWorld) {
    projected_circle_and_hidden_source_present(world);
}
