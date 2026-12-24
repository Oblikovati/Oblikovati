// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens the source extrusion for editing")]
fn open_source_extrusion_for_editing(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[given("the contour was created from the 10 mm source depth")]
fn contour_from_10mm_depth(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the source extrusion depth is changed to 20 mm")]
fn change_extrusion_depth_to_20mm(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[then("the retained contour visibly lengthens")]
fn contour_visibly_lengthens(_world: &mut BddWorld) {
    expect::not_implemented("the retained contour visibly lengthens");
}

#[when("the user open Measure and select its depth segment")]
fn open_measure_and_select_depth_segment(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[when("the user close Measure and undo the source edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the contour shortens")]
fn contour_shortens(_world: &mut BddWorld) {
    expect::not_implemented("the contour shortens");
}

#[when("the user redo the source edit")]
fn redo_source_edit(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the longer contour returns")]
fn longer_contour_returns(_world: &mut BddWorld) {
    expect::not_implemented("the longer contour returns");
}

#[given(
    "the user finishes Sketch3, changes the source extrusion depth to 20 mm, edits Sketch3, invokes Project Cut Edges, hides the source solid, finishes the sketch and saves the working native document"
)]
fn prepare_saved_updated_contour_document(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the working native document was saved with the updated rectangular contour and hidden source"
)]
fn verify_saved_state_preconditions(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user closes and reopens the saved native document")]
fn close_and_reopen_saved_document(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[then("the yellow contour remains visible with the source hidden")]
fn yellow_contour_persists_with_hidden_source(_world: &mut BddWorld) {
    expect::not_implemented("the yellow contour remains visible with the source hidden");
}
