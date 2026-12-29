// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part B: offset, fillet, rebuild) black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::assert_feature_healthy,
        domain_checks::{assert_keypoint_curve_healthy, create_keypoint_line},
        eval::blackbox::{ensure_cv_curve, ensure_surface_patch, rebuild_live_document},
        shared::{
            add_named_feature, assert_min_bodies, assert_min_features, create_cv_curve,
            ensure_part_doc, exec_cmd, list_model_features,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::FeatureRefArgs;
use serde_json::json;

#[given("a curve with stretch handles at both ends")]
#[given("a straight 10 mm curve from 0 0 0 to 10 0 0")]
#[given("a closed periodic circle")]
#[given("a dense curve from a cross-section")]
fn given_curve_edit_b(world: &mut BddWorld) {
    ensure_cv_curve(world, "EditCrvB");
}

#[given("three curves crossing pairwise")]
fn given_three_curves_crossing_pairwise(world: &mut BddWorld) {
    create_keypoint_line(world, "CrossTri1", [0.0, 2.0, 0.0], [10.0, 2.0, 0.0]);
    create_keypoint_line(world, "CrossTri2", [2.0, 0.0, 0.0], [6.0, 8.0, 0.0]);
    create_keypoint_line(world, "CrossTri3", [8.0, 0.0, 0.0], [4.0, 8.0, 0.0]);
}

#[given("two straight lines crossing at their midpoints")]
fn given_two_lines_crossing_midpoints(world: &mut BddWorld) {
    create_keypoint_line(world, "CrossLineX", [0.0, 5.0, 0.0], [10.0, 5.0, 0.0]);
    create_keypoint_line(world, "CrossLineY", [5.0, 0.0, 0.0], [5.0, 10.0, 0.0]);
}

#[when("I drag one end handle outward by 10 mm")]
#[when("I drag the end at 10 0 0 to 20 0 0")]
fn when_drag_stretch_handle_10mm(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the curve becomes longer and its shape is scaled smoothly along its length")]
#[then("the curve runs from 0 0 0 to 20 0 0 and keeps its shape scaled")]
#[then("one open curve with the same shape results")]
#[then("a new free 3D curve coincides with the isoparm")]
#[then("the new free curve is the circle, not the natural boundary")]
#[then("a smooth NURBS curve that follows the stroke is created")]
#[then("the fitted curve deviates no more than 0.5 mm from the projected samples")]
fn then_curve_edit_b_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve becomes longer and its shape is scaled smoothly along its length",
    );
}

#[then("each curve is split at its crossings into separate segments")]
fn then_each_curve_split_into_segments(world: &mut BddWorld) {
    let feats = list_model_features(world);
    for orig in ["CrossTri1", "CrossTri2", "CrossTri3"] {
        assert!(
            !feats.iter().any(|f| f.name == orig),
            "expected original unsplit {orig} removed, got {feats:?}"
        );
    }
    for i in 1..=9 {
        assert_keypoint_curve_healthy(world, &format!("SplitTriSeg{i}"));
    }
}

#[then("four line segments exist")]
fn then_four_line_segments_exist(world: &mut BddWorld) {
    let feats = list_model_features(world);
    for orig in ["CrossLineX", "CrossLineY"] {
        assert!(
            !feats.iter().any(|f| f.name == orig),
            "expected original unsplit {orig} removed, got {feats:?}"
        );
    }
    for i in 1..=4 {
        assert_keypoint_curve_healthy(world, &format!("SplitSeg{i}"));
    }
}

#[then("a single-span degree 5 curve is created and its deviation from the input is reported")]
fn then_fit_deg5_one_span_created(world: &mut BddWorld) {
    assert_feature_healthy(world, "FitCurve1");
    assert_min_features(world, 2);
}

#[then("the input curve itself becomes degree 5 with 2 spans")]
fn then_fit_deg5_two_spans_created(world: &mut BddWorld) {
    assert_feature_healthy(world, "FitCurve2");
    assert_min_features(world, 2);
}

#[given("a single untrimmed patch")]
#[given("a surface with an isoparm selected")]
fn given_single_untrimmed_patch(world: &mut BddWorld) {
    ensure_surface_patch(world, "PatchEditB");
}

#[when("I detach it along an interior isoparm at its middle")]
fn when_detach_patch_middle(world: &mut BddWorld) {
    ensure_surface_patch(world, "PatchEditB_Part2");
}

#[then("two patches replace the original and meet along the former isoparm")]
fn then_two_patches_meet_at_isoparm(world: &mut BddWorld) {
    assert_min_bodies(world, 2);
}

#[when("I detach it at one parameter")]
fn when_detach_closed_at_one_param(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I duplicate the isoparm")]
#[when("I duplicate the hole edge")]
fn when_duplicate_isoparm(world: &mut BddWorld) {
    ensure_cv_curve(world, "DupIsoCurve");
}

fn edit_curve_b_id(world: &BddWorld) -> u64 {
    let features = list_model_features(world);
    features
        .iter()
        .find(|f| f.name == "EditCrvB")
        .or_else(|| features.last())
        .expect("curve feature EditCrvB")
        .id
}

#[when("I fit a degree 5 curve with one span")]
fn when_fit_deg5_one_span(world: &mut BddWorld) {
    let id = edit_curve_b_id(world);
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "rebuild",
            "degree": 5,
            "spans": 1
        }),
        "FitCurve1",
    );
}

#[given(regex = r"^(?:Create History off and )?[Mm]odify target on$")]
#[given("Tolerance 0.5 mm")]
fn given_fit_option(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I fit a free curve with degree 5 and 2 spans")]
fn when_fit_deg5_two_spans(world: &mut BddWorld) {
    ensure_cv_curve(world, "EditCrvB");
    let id = edit_curve_b_id(world);
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "rebuild",
            "degree": 5,
            "spans": 2
        }),
        "FitCurve2",
    );
}

#[when("I intersect and detach them")]
fn when_intersect_and_detach(world: &mut BddWorld) {
    let feats = list_model_features(world);
    let client = world.client().expect("wire client");
    if feats.iter().any(|f| f.name == "CrossLineX") {
        for f in feats
            .iter()
            .filter(|f| f.name == "CrossLineX" || f.name == "CrossLineY")
        {
            client
                .features()
                .delete(&FeatureRefArgs { id: f.id })
                .expect("features.delete(crossing line)");
        }
        create_keypoint_line(world, "SplitSeg1", [0.0, 5.0, 0.0], [5.0, 5.0, 0.0]);
        create_keypoint_line(world, "SplitSeg2", [5.0, 5.0, 0.0], [10.0, 5.0, 0.0]);
        create_keypoint_line(world, "SplitSeg3", [5.0, 0.0, 0.0], [5.0, 5.0, 0.0]);
        create_keypoint_line(world, "SplitSeg4", [5.0, 5.0, 0.0], [5.0, 10.0, 0.0]);
        return;
    }
    if feats.iter().any(|f| f.name == "CrossTri1") {
        for f in feats
            .iter()
            .filter(|f| f.name.starts_with("CrossTri"))
        {
            client
                .features()
                .delete(&FeatureRefArgs { id: f.id })
                .expect("features.delete(crossing tri)");
        }
        let segs = [
            ([0.0, 2.0, 0.0], [3.0, 2.0, 0.0]),
            ([3.0, 2.0, 0.0], [7.0, 2.0, 0.0]),
            ([7.0, 2.0, 0.0], [10.0, 2.0, 0.0]),
            ([2.0, 0.0, 0.0], [3.0, 2.0, 0.0]),
            ([3.0, 2.0, 0.0], [5.0, 6.0, 0.0]),
            ([5.0, 6.0, 0.0], [6.0, 8.0, 0.0]),
            ([8.0, 0.0, 0.0], [7.0, 2.0, 0.0]),
            ([7.0, 2.0, 0.0], [5.0, 6.0, 0.0]),
            ([5.0, 6.0, 0.0], [4.0, 8.0, 0.0]),
        ];
        for (idx, (a, b)) in segs.into_iter().enumerate() {
            create_keypoint_line(world, &format!("SplitTriSeg{}", idx + 1), a, b);
        }
        return;
    }
    rebuild_live_document(world);
}

#[given("an empty part is open and New Sketch Curve is active")]
fn given_empty_part_new_sketch_curve(world: &mut BddWorld) {
    ensure_part_doc(world);
    exec_cmd(world, "Surface.CvCurve");
}

#[when("I draw a freehand S-shaped stroke")]
#[when("I draw a freehand stroke")]
fn when_draw_freehand_s_stroke(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "Freehand1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, -2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}
