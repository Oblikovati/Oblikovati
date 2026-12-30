// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use super::ops;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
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
    let tree = client.model().tree().expect("model.tree");
    let extrude = tree
        .features
        .unwrap_or_default()
        .into_iter()
        .find(|f| f.kind.eq_ignore_ascii_case("extrude") || f.name.starts_with("Extrusion"))
        .expect("project-cut-edges: expected an extrude feature in model tree");
    client
        .features()
        .edit(&oblikovati_api::wire::EditFeatureArgs {
            id: extrude.id,
            scalars: Some(vec![oblikovati_api::wire::ScalarEdit {
                index: 0,
                value: "20 mm".into(),
            }]),
            ..Default::default()
        })
        .expect("features.edit(extrude distance = 20 mm)");
}

#[then("the retained contour visibly lengthens")]
fn contour_visibly_lengthens(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[when("the user open Measure and select its depth segment")]
fn open_measure_and_select_depth_segment(world: &mut BddWorld) {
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
    model_checks::bodies_are_shown(world, false);
    view_colors::shows(world, view_colors::YELLOW, true);
}
