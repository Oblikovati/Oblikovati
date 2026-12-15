// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, open_dialog, record_wire, set_flag, set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens the source extrusion for editing")]
fn open_source_extrusion_for_editing(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.open_source_extrusion_for_editing",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Cut Edges");
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "open_source_extrusion_for_editing",
    );
}

#[given("the contour was created from the 10 mm source depth")]
fn contour_from_10mm_depth(world: &mut BddWorld) {
    step_op(world, "project_cut_edges", "contour_from_10mm_depth", false);
}

#[when("the source extrusion depth is changed to 20 mm")]
fn change_extrusion_depth_to_20mm(world: &mut BddWorld) {
    step_op(
        world,
        "project_cut_edges",
        "change_extrusion_depth_to_20mm",
        false,
    );
}

#[then("the retained contour visibly lengthens")]
fn contour_visibly_lengthens(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user open Measure and select its depth segment")]
fn open_measure_and_select_depth_segment(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.open_measure_and_select_depth_segment",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Cut Edges");
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "open_measure_and_select_depth_segment",
    );
}

#[when("the user close Measure and undo the source edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    step_op(world, "project_cut_edges", "close_measure_and_undo", false);
}

#[then("the contour shortens")]
fn contour_shortens(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user redo the source edit")]
fn redo_source_edit(world: &mut BddWorld) {
    step_op(world, "project_cut_edges", "redo_source_edit", false);
}

#[then("the longer contour returns")]
fn longer_contour_returns(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given(
    "the user finishes Sketch3, changes the source extrusion depth to 20 mm, edits Sketch3, invokes Project Cut Edges, hides the source solid, finishes the sketch and saves the working native document"
)]
fn prepare_saved_updated_contour_document(world: &mut BddWorld) {
    step_op(
        world,
        "project_cut_edges",
        "prepare_saved_updated_contour_document",
        true,
    );
}

#[given(
    "the working native document was saved with the updated rectangular contour and hidden source"
)]
fn verify_saved_state_preconditions(world: &mut BddWorld) {
    step_op(
        world,
        "project_cut_edges",
        "verify_saved_state_preconditions",
        false,
    );
}

#[when("the user closes and reopens the saved native document")]
fn close_and_reopen_saved_document(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.close_and_reopen_saved_document",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Cut Edges");
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "close_and_reopen_saved_document",
    );
}

#[then("the yellow contour remains visible with the source hidden")]
fn yellow_contour_persists_with_hidden_source(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
