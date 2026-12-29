// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests verifying non-destructive `METHOD_FEATURES_EDIT` preservation (B3),
//! empty-edit rejection, and live `FeatureInfo.health` propagation (B2).

use super::PartFeatureSlice;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        circular_pattern::{
            CircularPatternDefinition, CircularPatternRecipe, CircularPatternSpacing,
        },
        mirror::{MirrorDefinition, MirrorMode, MirrorRecipe},
        move_body::{MoveBodyDefinition, MoveBodyOperation},
        part::PartFeatureDefinition,
        rectangular_pattern::{
            PatternTargetMode, RectangularPatternDefinition, RectangularPatternOptions,
            RectangularPatternRecipe,
        },
        shell::{ShellDefinition, ShellDirection, ShellFaceThickness},
        sketch_loft::{
            SketchLoftDefinition, SketchLoftOutput, SketchLoftRecipe, SketchLoftSection,
        },
        sketch_prism::SketchPrismDefinition,
        work_geometry::{DatumAngle, DatumLength},
    },
    kernel::{PrismResolution, PrismResolutionPolicy},
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions},
};
use oblikovati_api::{
    json::JsonValue,
    wire::{
        EditFeatureArgs, FeatureDetailResult, FeatureRefArgs, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET, ScalarEdit,
    },
};
use oblikovati_foundation::DocumentId;
use serde_json::json;
use std::collections::BTreeSet;

pub(super) fn doc_with_box() -> (
    PartDocument,
    PartEvaluationService,
    crate::feature::FeatureId,
    Vec<u8>,
    Vec<u8>,
) {
    let mut doc = PartDocument::new(DocumentId::new(950).unwrap(), "NonDestructive");
    let mut eval = PartEvaluationService::new();
    let sk = doc
        .add_sketch("S1", xy(0.0), rect(10, 0.0, 0.0, 4.0, 4.0))
        .unwrap();
    let sel = doc.discover_sketch_profiles(sk, policy()).unwrap()[0].selection();
    let def = PartFeatureDefinition::extrude_new_body(sk, sel, 4.0, 0.0).unwrap();
    let fid = doc.append_feature("Base", def).unwrap();
    let ev = eval.evaluate(&mut doc).unwrap();
    let body = ev.body_reference_key(fid).unwrap();
    let hit = ev
        .pick_face([2.0, 2.0, 10.0], [0.0, 0.0, -1.0])
        .unwrap()
        .unwrap();
    (doc, eval, fid, body, hit.face_key)
}

#[test]
fn empty_edit_args_are_rejected_and_extrude_edit_preserves_cut_and_taper() {
    let (mut doc, mut eval, base_id, body, _) = doc_with_box();
    let empty_req = serde_json::to_string(&EditFeatureArgs {
        id: base_id.0,
        ..EditFeatureArgs::default()
    })
    .unwrap();
    assert!(
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &empty_req)
            .is_err(),
        "empty no-op EditFeatureArgs must be rejected"
    );

    let sk_cut = doc
        .add_sketch("CutSk", xy(0.0), rect(40, 1.0, 1.0, 1.0, 1.0))
        .unwrap();
    let sel_cut = doc.discover_sketch_profiles(sk_cut, policy()).unwrap()[0].selection();
    let mut cut_def = SketchPrismDefinition::new(
        sk_cut,
        sel_cut,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap()
    .with_cut_target(body)
    .unwrap()
    .with_taper(Some(DatumAngle::constant(0.05).unwrap()))
    .unwrap();
    cut_def = cut_def
        .with_taper(Some(DatumAngle::constant(0.05).unwrap()))
        .unwrap();
    let cut_id = doc
        .append_feature(
            "Cut1",
            PartFeatureDefinition::SketchPrism(Box::new(cut_def)),
        )
        .unwrap();

    let edit_req = serde_json::to_string(&EditFeatureArgs {
        id: cut_id.0,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "3.0".into(),
        }]),
        ..EditFeatureArgs::default()
    })
    .unwrap();
    let _ = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &edit_req)
        .unwrap();
    let PartFeatureDefinition::SketchPrism(after) =
        doc.features().get(cut_id).unwrap().definition()
    else {
        panic!("expected SketchPrism");
    };
    assert!(
        after.boolean_target().is_some(),
        "Cut target must be preserved"
    );
    assert!(after.taper().is_some(), "Taper must be preserved");
    assert!((after.displacement()[2].resolve(doc.parameters()).unwrap() - 3.0).abs() < 1.0e-6);
}

#[test]
fn loft_shell_move_body_patterns_and_mirror_edits_are_non_destructive() {
    let (mut doc, mut eval, base_id, body, face) = doc_with_box();

    // 1. Solid Loft: scalar-only edit fails instead of silently switching to Surface; swapSections preserves Solid.
    let sk1 = doc.add_sketch("L1", xy(0.0), circle(70, 1.2)).unwrap();
    let sk2 = doc.add_sketch("L2", xy(3.0), circle(80, 0.8)).unwrap();
    let loft = SketchLoftDefinition::from_recipe(SketchLoftRecipe {
        sections: [
            SketchLoftSection {
                sketch: sk1,
                circle: SketchEntityId(72),
            },
            SketchLoftSection {
                sketch: sk2,
                circle: SketchEntityId(82),
            },
        ]
        .into(),
        output: SketchLoftOutput::Solid,
        center_line: None,
        placed: None,
        takeoff: None,
        rails: Vec::new(),
        closed: false,
    })
    .unwrap();
    let loft_id = doc
        .append_feature("Loft1", PartFeatureDefinition::SketchLoft(Box::new(loft)))
        .unwrap();
    let bad_loft = serde_json::to_string(&EditFeatureArgs {
        id: loft_id.0,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "1.5".into(),
        }]),
        ..EditFeatureArgs::default()
    })
    .unwrap();
    assert!(
        PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &bad_loft)
            .is_err()
    );

    let swap_loft = serde_json::to_string(&EditFeatureArgs {
        id: loft_id.0,
        args: JsonValue(Some(json!({ "swapSections": true }))),
        ..EditFeatureArgs::default()
    })
    .unwrap();
    let _ = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &swap_loft)
        .unwrap();
    let PartFeatureDefinition::SketchLoft(after_loft) =
        doc.features().get(loft_id).unwrap().definition()
    else {
        panic!("expected loft");
    };
    assert_eq!(after_loft.recipe().output, SketchLoftOutput::Solid);
    assert_eq!(after_loft.recipe().sections.sketches()[0], sk2);

    // 2. Shell: preserves Outside direction and per-face thickness override.
    let side_face = eval
        .evaluate(&mut doc)
        .unwrap()
        .pick_face([10.0, 2.0, 2.0], [-1.0, 0.0, 0.0])
        .unwrap()
        .unwrap()
        .face_key;
    let shell_def = ShellDefinition::new(
        body.clone(),
        vec![face],
        DatumLength::Constant(0.2),
        ShellDirection::Outside,
        vec![ShellFaceThickness {
            face: side_face,
            thickness: DatumLength::Constant(0.4),
        }],
    )
    .unwrap();
    let shell_id = doc
        .append_feature("Shell1", PartFeatureDefinition::Shell(Box::new(shell_def)))
        .unwrap();
    let edit_shell = serde_json::to_string(&EditFeatureArgs {
        id: shell_id.0,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "0.3".into(),
        }]),
        ..EditFeatureArgs::default()
    })
    .unwrap();
    let _ = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &edit_shell)
        .unwrap();
    let PartFeatureDefinition::Shell(after_shell) =
        doc.features().get(shell_id).unwrap().definition()
    else {
        panic!("expected shell");
    };
    assert_eq!(after_shell.recipe().direction, ShellDirection::Outside);
    assert_eq!(after_shell.recipe().face_thicknesses.len(), 1);

    // 3. MoveBody: editing scalar 0 preserves dy, dz, and subsequent operations.
    let mb = MoveBodyDefinition::new(
        body.clone(),
        vec![
            MoveBodyOperation::Translation([
                DatumLength::Constant(1.0),
                DatumLength::Constant(2.0),
                DatumLength::Constant(3.0),
            ]),
            MoveBodyOperation::Translation([
                DatumLength::Constant(0.5),
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
            ]),
        ],
    )
    .unwrap();
    let mb_id = doc
        .append_feature("Move1", PartFeatureDefinition::MoveBody(Box::new(mb)))
        .unwrap();
    let edit_mb = serde_json::to_string(&EditFeatureArgs {
        id: mb_id.0,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "5.0".into(),
        }]),
        ..EditFeatureArgs::default()
    })
    .unwrap();
    let _ = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &edit_mb)
        .unwrap();
    let PartFeatureDefinition::MoveBody(after_mb) = doc.features().get(mb_id).unwrap().definition()
    else {
        panic!("expected move body");
    };
    assert_eq!(after_mb.operations().len(), 2);
    let MoveBodyOperation::Translation(v) = after_mb.operations()[0] else {
        panic!("expected trans");
    };
    assert!((v[0].resolve(doc.parameters()).unwrap() - 5.0).abs() < 1.0e-6);
    assert!((v[1].resolve(doc.parameters()).unwrap() - 2.0).abs() < 1.0e-6);
    assert!((v[2].resolve(doc.parameters()).unwrap() - 3.0).abs() < 1.0e-6);

    // 4. RectangularPattern preserves non-X direction + Feature mode; CircularPattern edits scalar 1 (Count);
    //    Mirror preserves Features mode + exposes Plane Offset scalar.
    let rp = RectangularPatternDefinition::from_parts(RectangularPatternRecipe {
        version: 2,
        sources: vec![base_id],
        counts: [2, 1],
        steps: [[0.0, 2.0, 0.0], [1.0, 0.0, 0.0]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options: RectangularPatternOptions {
            pattern_mode: PatternTargetMode::Features,
            ..Default::default()
        },
    })
    .unwrap();
    let rp_id = doc
        .append_feature(
            "RP1",
            PartFeatureDefinition::RectangularPattern(Box::new(rp)),
        )
        .unwrap();
    let edit_rp = serde_json::to_string(&EditFeatureArgs {
        id: rp_id.0,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "4.0".into(),
        }]),
        ..EditFeatureArgs::default()
    })
    .unwrap();
    let _ = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &edit_rp)
        .unwrap();
    let PartFeatureDefinition::RectangularPattern(after_rp) =
        doc.features().get(rp_id).unwrap().definition()
    else {
        panic!("expected rect pattern");
    };
    assert!((after_rp.recipe().steps[0][1] - 4.0).abs() < 1.0e-6);
    assert_eq!(
        after_rp.recipe().options.pattern_mode,
        PatternTargetMode::Features
    );

    let cp = CircularPatternDefinition::new(CircularPatternRecipe::v1(
        vec![base_id],
        3,
        DatumAngle::constant(std::f64::consts::TAU).unwrap(),
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        false,
        CircularPatternSpacing::Sweep,
        BTreeSet::new(),
    ))
    .unwrap();
    let cp_id = doc
        .append_feature("CP1", PartFeatureDefinition::CircularPattern(Box::new(cp)))
        .unwrap();
    let edit_cp = serde_json::to_string(&EditFeatureArgs {
        id: cp_id.0,
        scalars: Some(vec![ScalarEdit {
            index: 1,
            value: "5".into(),
        }]),
        ..EditFeatureArgs::default()
    })
    .unwrap();
    let _ = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &edit_cp)
        .unwrap();
    let PartFeatureDefinition::CircularPattern(after_cp) =
        doc.features().get(cp_id).unwrap().definition()
    else {
        panic!("expected circ pattern");
    };
    assert_eq!(after_cp.recipe().count, 5);

    let mir = MirrorDefinition::new(MirrorRecipe::v1_features(
        vec![base_id],
        [3.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    ))
    .unwrap();
    let mir_id = doc
        .append_feature("Mir1", PartFeatureDefinition::Mirror(Box::new(mir)))
        .unwrap();
    let got_mir: FeatureDetailResult = serde_json::from_str(
        &PartFeatureSlice::dispatch_wire(
            &mut doc,
            &mut eval,
            METHOD_FEATURES_GET,
            &serde_json::to_string(&FeatureRefArgs { id: mir_id.0 }).unwrap(),
        )
        .unwrap(),
    )
    .unwrap();
    assert!((got_mir.feature.scalars.unwrap()[0].value - 3.0).abs() < 1.0e-6);
    let edit_mir = serde_json::to_string(&EditFeatureArgs {
        id: mir_id.0,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: "7.0".into(),
        }]),
        ..EditFeatureArgs::default()
    })
    .unwrap();
    let _ = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_EDIT, &edit_mir)
        .unwrap();
    let PartFeatureDefinition::Mirror(after_mir) = doc.features().get(mir_id).unwrap().definition()
    else {
        panic!("expected mirror");
    };
    assert_eq!(after_mir.recipe().mode, MirrorMode::Features);
    assert!((after_mir.recipe().origin[0] - 7.0).abs() < 1.0e-6);
}

#[test]
fn feature_get_reports_non_empty_health_error_when_feature_fails_evaluation() {
    let mut doc = PartDocument::new(DocumentId::new(951).unwrap(), "BrokenHealth");
    let mut eval = PartEvaluationService::new();
    let bad = doc
        .append_feature(
            "BrokenAxis",
            PartFeatureDefinition::AxisThroughPoints(
                crate::feature::work_geometry::WorkAxisPoints {
                    first: crate::feature::work_geometry::WorkPointReference::Origin,
                    second: crate::feature::work_geometry::WorkPointReference::Origin,
                },
            ),
        )
        .unwrap();
    let req = serde_json::to_string(&FeatureRefArgs { id: bad.0 }).unwrap();
    let detail: FeatureDetailResult = serde_json::from_str(
        &PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_GET, &req).unwrap(),
    )
    .unwrap();
    assert!(
        !detail.feature.feature_info.health.is_empty(),
        "coincident-point axis must surface a real health error via features.get"
    );
}

#[path = "edit_scalar_units_tests.rs"]
mod scalar_units_tests;

pub(super) fn xy(z: f64) -> SketchPlane {
    SketchPlane::new(
        [0.0, 0.0, z],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap()
}

fn rect(base: u64, x0: f64, y0: f64, w: f64, h: f64) -> Sketch2D {
    let raw = json!({
        "version": 5,
        "points": [
            {"id": base + 1, "position": [x0, y0]}, {"id": base + 2, "position": [x0 + w, y0]},
            {"id": base + 3, "position": [x0 + w, y0 + h]}, {"id": base + 4, "position": [x0, y0 + h]}
        ],
        "lines": [
            {"id": base + 5, "endpoints": [base + 1, base + 2]},
            {"id": base + 6, "endpoints": [base + 2, base + 3]},
            {"id": base + 7, "endpoints": [base + 3, base + 4]},
            {"id": base + 8, "endpoints": [base + 4, base + 1]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [base + 1, base + 2, base + 3, base + 4, base + 5, base + 6, base + 7, base + 8],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap()
}

pub(super) fn circle(base: u64, radius: f64) -> Sketch2D {
    let raw = json!({
        "version": 5,
        "points": [{"id": base + 1, "position": [0.0, 0.0]}],
        "lines": [],
        "circles": [{"id": base + 2, "center": base + 1, "radius": radius}],
        "arcs": [], "constraints": [],
        "entity_order": [base + 1, base + 2],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap()
}

fn policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1.0e-4,
            sew: 1.0e-4,
            angular: 1.0e-4,
            display_chordal: 1.0e-2,
            display_angular: 0.25,
            maximum_tolerance: 1.0e-2,
        },
        reference_size: 10.0,
        minimum_size: 1.0e-2,
    }
}
