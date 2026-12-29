// SPDX-License-Identifier: GPL-2.0-only
//! Live wire and UI action helpers for saved-document audit `When` steps (#4405).

use super::super::shared::{add_named_feature, exec_cmd, list_model_features};
use crate::world::BddWorld;
use oblikovati_api::wire::FeatureRefArgs;
use serde_json::json;

/// Open the properties panel for the audit feature referenced in `step`.
pub(super) fn open_audit_properties_panel(world: &mut BddWorld, step: &str) {
    let low = step.to_ascii_lowercase();
    let cmd = if low.contains("offset") || low.contains("tubular") {
        "Surface.Offset"
    } else if low.contains("rail") || low.contains("profile sweep") {
        "Surface.Rail"
    } else if low.contains("skin") || low.contains("blend") {
        "Surface.Skin"
    } else if low.contains("square") {
        "Surface.Square"
    } else if low.contains("revolve") {
        "Surface.Revolve"
    } else if low.contains("align") {
        "Surface.Align"
    } else {
        "Surface.Fillet"
    };
    exec_cmd(world, cmd);
}

/// Edit `AlignP2ToP1` in the live `Align Surface` Properties panel and switch Continuity to `G0`.
pub(super) fn edit_align_p2_to_g0(world: &mut BddWorld) {
    world
        .right_click_widget("AlignP2ToP1")
        .expect("right-click AlignP2ToP1 in Model Browser");
    world
        .click_widget("Edit Feature")
        .expect("click Edit Feature on AlignP2ToP1");
    world
        .click_widget("Continuity")
        .expect("open Continuity dropdown in Align Surface panel");
    world
        .click_widget("G0")
        .expect("select G0 continuity in Align Surface panel");
    world
        .click_widget("OK")
        .expect("accept Align Surface edit with OK");
}

/// Snap a free CV curve's end onto `FreeCrvRef` at `G0` continuity without creating any surface.
pub(super) fn snap_free_curve_to_ref_g0(world: &mut BddWorld) {
    let ref_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "FreeCrvRef")
        .expect("expected FreeCrvRef in model.tree")
        .id;
    add_named_feature(
        world,
        "cvCurve",
        json!({
            "points": [[0.0, 0.0, 0.0], [3.0, 1.0, 0.0], [6.0, 1.0, 0.0], [9.5, 0.2, 0.0]],
            "degree": 3,
            "endSnap": {
                "target": { "featureId": ref_id },
                "at": "start",
                "continuity": "g0"
            }
        }),
        "FreeCrvAligned",
    );
}

/// Add an untrimmed `editCurve` fillet between `LineA` and `LineB`.
pub(super) fn add_untrimmed_curve_fillet(world: &mut BddWorld) {
    let features = list_model_features(world);
    let id_a = features
        .iter()
        .find(|f| f.name == "LineA")
        .unwrap_or_else(|| panic!("expected LineA in model.tree before curve fillet"))
        .id;
    let id_b = features
        .iter()
        .find(|f| f.name == "LineB")
        .unwrap_or_else(|| panic!("expected LineB in model.tree before curve fillet"))
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id_a },
            "second": { "featureId": id_b },
            "operation": "fillet",
            "radius": "5 mm"
        }),
        "CurveFilletUntrimmed",
    );
}

/// Delete the latest `RoundFilletAuto` / `surfaceFillet` feature from `model.tree`.
pub(super) fn delete_round_feature(world: &mut BddWorld) {
    let features = list_model_features(world);
    let round = features
        .iter()
        .rev()
        .find(|f| f.name == "RoundFilletAuto" || f.kind.eq_ignore_ascii_case("surfaceFillet"))
        .unwrap_or_else(|| panic!("expected a round/fillet feature in model.tree to delete"));
    world
        .client()
        .expect("wire client")
        .features()
        .delete(&FeatureRefArgs { id: round.id })
        .expect("features.delete(round)");
}

fn add_patch_span(world: &mut BddWorld, name: &str, x0: f64, x1: f64) {
    let xm = (x0 + x1) * 0.5;
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[x0, 0.0, 0.0], [xm, 0.0, 0.0], [x1, 0.0, 0.0]],
                [[x0, 5.0, 0.0], [xm, 5.0, 0.0], [x1, 5.0, 0.0]],
                [[x0, 10.0, 0.0], [xm, 10.0, 0.0], [x1, 10.0, 0.0]]
            ]
        }),
        name,
    );
}

/// Create a 1-span degree-5 CV curve lying on the `z = 0` surface interior (`blend-curve-21`).
pub(super) fn create_surface_blend_curve_deg5(world: &mut BddWorld) {
    add_named_feature(
        world,
        "cvCurve",
        json!({
            "points": [
                [2.0, 2.0, 0.0], [3.2, 3.0, 0.0], [4.4, 4.0, 0.0],
                [5.6, 5.0, 0.0], [6.8, 6.0, 0.0], [8.0, 7.0, 0.0]
            ],
            "degree": 5
        }),
        "SurfBlendCurve5",
    );
}

/// Create a degree-7 uniform curve snapped at G2 to `BlendRefCurve22` (`blend-curve-22`).
pub(super) fn create_blend_deg7_uniform_snapped(world: &mut BddWorld) {
    add_named_feature(
        world,
        "cvCurve",
        json!({
            "points": [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [4.0, 0.0, 0.0], [6.0, 0.0, 0.0]],
            "degree": 3
        }),
        "BlendRefCurve22",
    );
    let ref_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "BlendRefCurve22")
        .expect("BlendRefCurve22 in model.tree")
        .id;
    add_named_feature(
        world,
        "cvCurve",
        json!({
            "points": [
                [6.0, 0.0, 0.0], [7.0, 0.5, 0.0], [8.0, 1.5, 0.0], [9.0, 2.5, 0.0],
                [10.0, 3.0, 0.0], [11.0, 3.2, 0.0], [12.0, 3.0, 0.0], [13.0, 2.5, 0.0]
            ],
            "degree": 7,
            "parametrization": "uniform",
            "startSnap": { "target": { "featureId": ref_id }, "at": "end", "continuity": "g2" }
        }),
        "BlendDeg7Uniform22",
    );
}

/// Create a degree-7 CV curve for `.opd` round-trip persistence (`blend-curve-degree-22`).
pub(super) fn create_blend_deg7_saved(world: &mut BddWorld) {
    add_named_feature(
        world,
        "cvCurve",
        json!({
            "points": [
                [0.0, 0.0, 0.0], [2.0, 1.0, 0.0], [4.0, 2.0, 0.0], [6.0, 2.5, 0.0],
                [8.0, 2.0, 0.0], [10.0, 1.0, 0.0], [12.0, 0.5, 0.0], [14.0, 0.0, 0.0]
            ],
            "degree": 7
        }),
        "BlendDeg7Saved",
    );
}

/// Create a degree-5 curve for `blend-curve-degree-21`.
pub(super) fn create_blend_deg5_four_points(world: &mut BddWorld) {
    add_named_feature(
        world,
        "cvCurve",
        json!({
            "points": [
                [0.0, 0.0, 0.0], [2.0, 1.0, 0.0], [4.0, 2.0, 0.0],
                [6.0, 2.0, 0.0], [8.0, 1.0, 0.0], [10.0, 0.0, 0.0]
            ],
            "degree": 5
        }),
        "BlendDeg5Curve",
    );
}

/// Rebuild `BlendDeg5Curve` to degree 7 with 3 spans (`blend-curve-degree-21`).
pub(super) fn rebuild_blend_deg5_to_deg7_3spans(world: &mut BddWorld) {
    let id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "BlendDeg5Curve")
        .expect("BlendDeg5Curve in model.tree")
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "rebuild",
            "degree": 7,
            "spans": 3
        }),
        "BlendDeg7Spans3",
    );
}

/// Create Chord and Uniform curves for `.opd` round-trip (`blend-curve-knot-spacing-22`).
pub(super) fn create_chord_and_uniform_curves(world: &mut BddWorld) {
    let pts = [
        [0.0, 0.0, 0.0],
        [1.0, 2.0, 0.0],
        [5.0, 3.0, 0.0],
        [10.0, 0.0, 0.0],
    ];
    add_named_feature(
        world,
        "cvCurve",
        json!({ "points": pts, "degree": 3, "parametrization": "chord" }),
        "BlendChord22",
    );
    add_named_feature(
        world,
        "cvCurve",
        json!({ "points": pts, "degree": 3, "parametrization": "uniform" }),
        "BlendUniform22",
    );
}

/// Create two adjacent untrimmed patches sharing `x = 10` (`shell-stitch-21`).
pub(super) fn create_adjacent_stitch_patches(world: &mut BddWorld) {
    add_patch_span(world, "StitchPatchA", 0.0, 10.0);
    add_patch_span(world, "StitchPatchB", 10.0, 20.0);
}

/// Create independent source and copy patches (`menu-edit-duplicate-object-23`).
pub(super) fn create_dup_source_and_copy(world: &mut BddWorld) {
    add_patch_span(world, "DupSourcePatch", 0.0, 10.0);
    add_patch_span(world, "DupCopyPatch", 20.0, 30.0);
}

/// Move CV `(1, 1)` of `DupSourcePatch` (or both `InstSourcePatch` and `InstMirrorPatch`) by `+5 cm` in Z.
pub(super) fn sculpt_dup_source_cv(world: &mut BddWorld) {
    let feats = list_model_features(world);
    let sculpt = |world: &mut BddWorld, target_id: u64, name: &str| {
        add_named_feature(
            world,
            "cvSculpt",
            json!({
                "targetFeatureId": target_id,
                "frame": "uvn",
                "deltas": [{ "u": 1, "v": 1, "delta": [0.0, 0.0, 5.0] }]
            }),
            name,
        );
    };
    if let Some(src) = feats.iter().rev().find(|f| f.name == "InstSourcePatch") {
        let src_id = src.id;
        let mirror_id = feats
            .iter()
            .rev()
            .find(|f| f.name == "InstMirrorPatch")
            .map(|f| f.id);
        sculpt(world, src_id, "InstSourceCvMove");
        if let Some(mid) = mirror_id {
            sculpt(world, mid, "InstMirrorCvMove");
        }
        return;
    }
    let Some(src) = feats.iter().rev().find(|f| f.name == "DupSourcePatch") else {
        return;
    };
    sculpt(world, src.id, "SourceCvMove");
}
