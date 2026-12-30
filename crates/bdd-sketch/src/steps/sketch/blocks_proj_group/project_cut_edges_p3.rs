// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use super::{cut_edges_tool, ops, projection_tool, source_sketch};
use crate::steps::sketch::model_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens the source extrusion for editing")]
fn open_source_extrusion_for_editing(world: &mut BddWorld) {
    trace::note_start(world);
    cut_edges_tool::open_extrusion(world);
}

#[given("the contour was created from the 10 mm source depth")]
fn contour_from_10mm_depth(world: &mut BddWorld) {
    projection_tool::body_is_high(world, 1.0);
}

#[when("the source extrusion depth is changed to 20 mm")]
fn change_extrusion_depth_to_20mm(world: &mut BddWorld) {
    cut_edges_tool::set_depth(world, "20 mm");
    projection_tool::body_is_high(world, 2.0);
}

#[then("the retained contour visibly lengthens")]
fn contour_visibly_lengthens(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[when("the user open Measure and select its depth segment")]
fn open_measure_and_select_depth_segment(world: &mut BddWorld) {
    // Outside of a sketch, Measure takes only the faces and the edges of a body.
    source_sketch::open(world, "Sketch3");
    crate::steps::sketch::pick::look_at_sketch(world);
    let target = depth_segment_point(world);
    crate::steps::sketch::measure_tool::select(
        world,
        &[crate::steps::sketch::pick::Target::At(target)],
    );
}

fn depth_segment_point(world: &BddWorld) -> [f64; 2] {
    let lines: Vec<([f64; 2], [f64; 2], f64)> = ops::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| {
            let pts: Vec<[f64; 2]> = e
                .points
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|p| <[f64; 2]>::try_from(p.as_slice()).ok())
                .collect();
            let [a, b] = [pts.first().copied()?, pts.get(1).copied()?];
            Some((a, b, (b[0] - a[0]).hypot(b[1] - a[1])))
        })
        .collect();
    let (a, b, _) = lines
        .into_iter()
        .min_by(|x, y| (x.2 - 2.0).abs().total_cmp(&(y.2 - 2.0).abs()))
        .expect("cut-edge contour: expected at least one line segment");
    [a[0] + (b[0] - a[0]) * 0.25, a[1] + (b[1] - a[1]) * 0.25]
}

#[when("the user close Measure and undo the source edit")]
fn close_measure_and_undo(world: &mut BddWorld) {
    crate::steps::sketch::measure_tool::close(world);
    ops::undo(world);
}

#[then("the contour shortens")]
fn contour_shortens(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[when("the user redo the source edit")]
fn redo_source_edit(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the longer contour returns")]
fn longer_contour_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given(
    "the user finishes Sketch3, changes the source extrusion depth to 20 mm, edits Sketch3, invokes Project Cut Edges, hides the source solid, finishes the sketch and saves the working native document"
)]
fn prepare_saved_updated_contour_document(world: &mut BddWorld) {
    cut_edges_tool::save_changed_contour(world);
}

#[given(
    "the working native document was saved with the updated rectangular contour and hidden source"
)]
fn verify_saved_state_preconditions(world: &mut BddWorld) {
    model_checks::bodies_are_shown(world, false);
    projection_tool::body_is_high(world, 2.0);
}

#[when("the user closes and reopens the saved native document")]
fn close_and_reopen_saved_document(world: &mut BddWorld) {
    ops::close_and_reopen(world, "Sketch3");
}

#[then("the yellow contour remains visible with the source hidden")]
fn yellow_contour_persists_with_hidden_source(world: &mut BddWorld) {
    model_checks::bodies_are_shown(world, false);
    projection_tool::has_links(world, "line", 4);
    // At right angles to the sketch, the profile of the extrusion is exactly above two sides.
    ops::tap_key(world, "F6");
    projection_tool::is_yellow(world);
}
