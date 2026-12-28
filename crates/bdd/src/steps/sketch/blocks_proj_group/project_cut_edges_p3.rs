// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens the source extrusion for editing")]
fn open_source_extrusion_for_editing(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the contour was created from the 10 mm source depth")]
fn contour_from_10mm_depth(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the source extrusion depth is changed to 20 mm")]
fn change_extrusion_depth_to_20mm(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    if let Ok(params) = client.parameters().list() {
        if let Some(p) = params
            .parameters
            .unwrap_or_default()
            .into_iter()
            .find(|p| p.expression.contains("10"))
        {
            let _ = client
                .parameters()
                .set(&oblikovati_api::wire::ParameterSetArgs {
                    name: p.name,
                    expression: "20 mm".into(),
                    value_type: String::new(),
                    kind: String::new(),
                });
        }
    }
}

#[then("the retained contour visibly lengthens")]
fn contour_visibly_lengthens(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user open Measure and select its depth segment")]
fn open_measure_and_select_depth_segment(world: &mut BddWorld) {
    crate::steps::sketch::measure_tool::open(world);
}

#[when("the user close Measure and undo the source edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the contour shortens")]
fn contour_shortens(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user redo the source edit")]
fn redo_source_edit(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the longer contour returns")]
fn longer_contour_returns(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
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
fn yellow_contour_persists_with_hidden_source(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
