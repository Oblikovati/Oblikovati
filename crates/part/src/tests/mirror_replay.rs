// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite Mirror verification: solid mirror (retain/remove/surfaces),
//! feature mirror (Emboss Identical vs Adjust failure, symmetric Chamfer), and v79 persistence.
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureEvaluationStatus, FeatureId,
        chamfer::ChamferDefinition,
        mirror::{
            MirrorComputeMethod, MirrorDefinition, MirrorMode, MirrorOriginPlane, MirrorPlaneRef,
            MirrorRecipe, MirrorSolidOperation,
        },
        sketch_emboss::{EmbossType, SketchEmbossDefinition, SketchEmbossRecipe},
        sketch_prism::{
            SketchDirectedCurve, SketchPrismDefinition, SketchPrismRecipe, SketchPrismSelection,
        },
        thicken_offset::{
            ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean,
            ThickenDirection, ThickenOffsetDefinition, ThickenOffsetRecipe, ThickenOutputMode,
        },
        work_geometry::{DatumAngle, DatumLength},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use crate::tests::harness::oblikovati_persistence::package::DocumentPackage;

const DOC: &str = "11111111-2222-3333-4444-555555555555";

fn resolution() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

fn solve(snapshot: &mut DocumentSnapshot) {
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
}

fn box_part(x0: f64, x1: f64, y0: f64, y1: f64, height: f64) -> DocumentEditHistory {
    let mut snapshot = document_snapshot::empty_snapshot();
    let mut sketch = Sketch2D::default();
    let pts = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    for (i, pos) in pts.iter().enumerate() {
        sketch
            .add_point(SketchEntityId((i + 1) as u64), *pos)
            .unwrap();
    }
    for i in 0..4 {
        let a = SketchEntityId((i + 1) as u64);
        let b = SketchEntityId(((i + 1) % 4 + 1) as u64);
        sketch
            .add_line(SketchEntityId(10 + i as u64), [a, b])
            .unwrap();
    }
    snapshot
        .sketches
        .add(DocumentSketchId(1), "Sketch1", SketchPlane::xy(), sketch)
        .unwrap();
    solve(&mut snapshot);
    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(20), &[1]).unwrap(),
    )
    .unwrap();
    let selection = SketchPrismSelection {
        outer: (10..14)
            .map(|id| SketchDirectedCurve {
                curve: SketchEntityId(id),
                reversed: false,
            })
            .collect(),
        holes: Vec::new(),
    };
    let prism = SketchPrismDefinition::from_recipe(&SketchPrismRecipe {
        end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        version: 1,
        sketch: DocumentSketchId(1),
        selection,
        additional_outputs: Vec::new(),
        displacement: [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(height),
        ],
        taper: None,
        second_taper: None,
        reversed_normal: false,
        centered_normal: false,
        flip_side_to_cut: false,
        surface: false,
        thin_feature: None,
        second_depth: None,
        extent: None,
        cut_target: None,
        join_target: None,
        intersection_target: None,
        additional_target_bodies: Vec::new(),
        auto_boolean_operation: None,
    })
    .unwrap();
    let token = history.begin("Extrude1").unwrap();
    history
        .edit(&token, |snap, ids| {
            snap.create_sketch_prism("Extrude1", prism.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    history
}

fn eval_doc(
    history: &DocumentEditHistory,
    doc: DocumentGuid,
) -> crate::tests::harness::oblikovati_model::feature::part::PartFeatureEvaluation<
    crate::tests::harness::oblikovati_martensite::NamedSolid,
    crate::tests::harness::oblikovati_martensite::EvaluationFailure,
> {
    let mut backend =
        CertifiedNamedSolidEvaluator::with_optional_policy(history, doc, Some(resolution()));
    backend
        .evaluate_private_candidate(history.snapshot())
        .unwrap()
}

#[test]
fn solid_mirror_retains_original_removes_original_and_mirrors_included_surface() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    // Box in positive Y: X in [1, 3], Y in [1, 2], Z in [0, 1] => volume 2.0, centroid Y = 1.5.
    let mut history = box_part(1.0, 3.0, 1.0, 2.0, 1.0);
    let base_eval = eval_doc(&history, doc);
    let solid = base_eval.body(FeatureId(1)).unwrap();
    let body_key = solid.body_reference_key(&history, doc).unwrap().to_vec();
    let top_face = solid
        .face_reference_keys(&history, doc)
        .unwrap()
        .into_iter()
        .max_by(|a, b| {
            let za = solid.face_bounds_center(&history, doc, a).unwrap()[2];
            let zb = solid.face_bounds_center(&history, doc, b).unwrap()[2];
            za.total_cmp(&zb)
        })
        .unwrap();

    // Create OffsetSrf1 (+0.1 cm above top face).
    let offset_def = ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
        version: 1,
        target_body: body_key.clone(),
        faces: vec![top_face],
        output: ThickenOutputMode::Surface,
        distance: 0.1,
        direction: ThickenDirection::Positive,
        boolean: ThickenBoolean::NewSolid,
        automatic_face_chain: false,
        automatic_blending: false,
        allow_approximation: false,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Optimized,
        approximation_percent: None,
    })
    .unwrap();
    let tok = history.begin("OffsetSrf1").unwrap();
    let surf_id = history
        .edit(&tok, |snap, ids| {
            snap.create_thicken_offset("OffsetSrf1", offset_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    // Mirror solid across XZ plane (Y = 0), retaining original AND including OffsetSrf1.
    let mirror_def = MirrorDefinition::new(MirrorRecipe {
        version: 2,
        sources: Vec::new(),
        origin: [0.0; 3],
        normal: [0.0, 1.0, 0.0],
        mode: MirrorMode::Solid,
        target_body: Some(body_key.clone()),
        additional_target_bodies: Vec::new(),
        remove_original: false,
        solid_operation: MirrorSolidOperation::NewSolid,
        compute_method: MirrorComputeMethod::Identical,
        included_surfaces: vec![surf_id],
        plane_ref: Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Xz)),
    })
    .unwrap();
    let tok = history.begin("Mirror1").unwrap();
    let mirror_id = history
        .edit(&tok, |snap, ids| {
            snap.create_mirrored_features("Mirror1", mirror_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let eval = eval_doc(&history, doc);
    assert!(
        eval.health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "health: {:?}",
        eval.health()
    );
    let solids: Vec<_> = eval.ordered_bodies().filter(|b| !b.is_surface()).collect();
    let surfaces: Vec<_> = eval.ordered_bodies().filter(|b| b.is_surface()).collect();
    assert_eq!(solids.len(), 2, "expected original + mirrored solid");
    assert_eq!(surfaces.len(), 2, "expected original + mirrored surface");
    let mirrored_solid = eval.body(mirror_id).unwrap();
    assert!((mirrored_solid.volume(&history, doc).unwrap() - 2.0).abs() < 1e-6);
    let mkey = mirrored_solid.body_reference_key(&history, doc).unwrap();
    let center = mirrored_solid
        .body_bounds_center(&history, doc, mkey)
        .unwrap();
    assert!(
        (center[1] - (-1.5)).abs() < 1e-6,
        "expected reflected centroid Y=-1.5, saw {center:?}"
    );

    // Verify Program v79 / Source v69 package round-trip!
    let recipe = history.snapshot().work_geometry.part_recipe().unwrap();
    assert_eq!(recipe.version, 79);
    let pkg = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\nmodel: {}\n")
        .unwrap()
        .with_work_planes(&history.snapshot().work_geometry, 10)
        .unwrap();
    let decoded = DocumentPackage::decode(&pkg.encode().unwrap())
        .unwrap()
        .restore_work_planes()
        .unwrap();
    assert_eq!(decoded.program.features().len(), 3);

    // Edit Mirror1 to Remove Original (without surfaces) => solid count drops back to 1 at Y=-1.5.
    let replace_def = MirrorDefinition::new(MirrorRecipe {
        version: 2,
        sources: Vec::new(),
        origin: [0.0; 3],
        normal: [0.0, 1.0, 0.0],
        mode: MirrorMode::Solid,
        target_body: Some(body_key),
        additional_target_bodies: Vec::new(),
        remove_original: true,
        solid_operation: MirrorSolidOperation::NewSolid,
        compute_method: MirrorComputeMethod::Identical,
        included_surfaces: Vec::new(),
        plane_ref: Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Xz)),
    })
    .unwrap();
    let tok = history.begin("Edit Mirror1").unwrap();
    history
        .edit(&tok, |snap, _| {
            snap.replace_mirror(mirror_id, replace_def.clone())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    let eval_removed = eval_doc(&history, doc);
    let solids_after: Vec<_> = eval_removed
        .ordered_bodies()
        .filter(|b| !b.is_surface())
        .collect();
    assert_eq!(solids_after.len(), 1, "original solid should be removed");
    let mkey2 = solids_after[0].body_reference_key(&history, doc).unwrap();
    let c2 = solids_after[0]
        .body_bounds_center(&history, doc, mkey2)
        .unwrap();
    assert!((c2[1] - (-1.5)).abs() < 1e-6);
}

#[test]
fn emboss_feature_mirror_succeeds_in_identical_and_fails_in_adjust() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    // Centered block: X in [-2, 2], Y in [-1.5, 1.5], Z in [0, 2] => volume = 24.0.
    let mut history = box_part(-2.0, 2.0, -1.5, 1.5, 2.0);
    let base_eval = eval_doc(&history, doc);
    let body_key = base_eval
        .body(FeatureId(1))
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    // Add circular sketch at Z = 2.0 centered at (-1.0, 0.0), r = 0.5.
    let top_plane = SketchPlane::new(
        [0.0, 0.0, 2.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    let tok = history.begin("Add circle sketch").unwrap();
    let (circle_sketch_id, circle_curve_id) = history
        .edit(&tok, |snap, ids| {
            let sid = ids.allocate_sketch().unwrap();
            let center_id = ids.allocate_sketch_entity().unwrap();
            let circle_id = ids.allocate_sketch_entity().unwrap();
            let mut circle_sketch = Sketch2D::default();
            circle_sketch.add_point(center_id, [-1.0, 0.0]).unwrap();
            circle_sketch.add_circle(circle_id, center_id, 0.5).unwrap();
            snap.sketches
                .add(sid, "Sketch2", top_plane, circle_sketch)
                .unwrap();
            solve(snap);
            Ok::<(DocumentSketchId, SketchEntityId), String>((sid, circle_id))
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    // Create 1 mm (0.1 cm) raised Emboss1.
    let emboss_def = SketchEmbossDefinition::from_recipe(&SketchEmbossRecipe {
        text: None,
        version: 1,
        sketch: circle_sketch_id,
        selection: SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: circle_curve_id,
                reversed: false,
            }],
            holes: Vec::new(),
        },
        depth: DatumLength::Constant(0.1),
        emboss_type: EmbossType::EmbossFromFace,
        direction_reversed: false,
        taper: DatumAngle::constant(0.0).unwrap(),
        wrap_to_face: false,
        wrap_face: None,
        target_body: body_key,
    })
    .unwrap();
    let tok = history.begin("Emboss1").unwrap();
    let emboss_id = history
        .edit(&tok, |snap, ids| {
            snap.create_sketch_emboss("Emboss1", emboss_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let boss_vol = std::f64::consts::PI * 0.5 * 0.5 * 0.1;
    let emboss_eval = eval_doc(&history, doc);
    let v_after_emboss = emboss_eval
        .body(emboss_id)
        .unwrap()
        .volume(&history, doc)
        .unwrap();
    assert!((v_after_emboss - (24.0 + boss_vol)).abs() < 1e-4);

    // Mirror Emboss1 across YZ plane in Identical mode => adds second raised boss at X = +1.0!
    let mirror_identical = MirrorDefinition::new(MirrorRecipe {
        version: 2,
        sources: vec![emboss_id],
        origin: [0.0; 3],
        normal: [1.0, 0.0, 0.0],
        mode: MirrorMode::Features,
        target_body: None,
        additional_target_bodies: Vec::new(),
        remove_original: false,
        solid_operation: MirrorSolidOperation::NewSolid,
        compute_method: MirrorComputeMethod::Identical,
        included_surfaces: Vec::new(),
        plane_ref: Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Yz)),
    })
    .unwrap();
    let tok = history.begin("Mirror1").unwrap();
    let mirror_id = history
        .edit(&tok, |snap, ids| {
            snap.create_mirrored_features("Mirror1", mirror_identical.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let eval_id = eval_doc(&history, doc);
    let mirrored_body = eval_id.body(mirror_id).unwrap_or_else(|| {
        panic!(
            "expected mirrored emboss body, health={:?}",
            eval_id.health()
        )
    });
    let v_after_mirror = mirrored_body.volume(&history, doc).unwrap();
    assert!(
        (v_after_mirror - (24.0 + 2.0 * boss_vol)).abs() < 1e-4,
        "expected volume {} with two bosses, saw {v_after_mirror}",
        24.0 + 2.0 * boss_vol
    );

    // Edit Mirror1 to Adjust => must fail with typed Edit Mirror Pattern Failure!
    let mirror_adjust = MirrorDefinition::new(MirrorRecipe {
        compute_method: MirrorComputeMethod::Adjust,
        ..mirror_identical.recipe().clone()
    })
    .unwrap();
    let tok = history.begin("Edit Mirror1 Adjust").unwrap();
    history
        .edit(&tok, |snap, _| {
            snap.replace_mirror(mirror_id, mirror_adjust.clone())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let eval_adj = eval_doc(&history, doc);
    let rec = eval_adj
        .health()
        .iter()
        .find(|h| h.feature == mirror_id)
        .unwrap();
    assert!(
        matches!(rec.status, FeatureEvaluationStatus::Failed(_)),
        "expected Adjust failure, saw {:?}",
        rec.status
    );
    let msg = format!("{:?}", rec.status);
    assert!(
        msg.contains("one or more feature occurrences failed to execute"),
        "expected Adjust error text, saw {msg}"
    );
}

#[test]
fn symmetric_chamfer_feature_mirror_cuts_reflected_edge() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    // Centered block: X in [-2, 2], Y in [0, 3], Z in [0, 2] => volume = 24.0.
    let mut history = box_part(-2.0, 2.0, 0.0, 3.0, 2.0);
    let base_eval = eval_doc(&history, doc);
    let solid = base_eval.body(FeatureId(1)).unwrap();
    let body_key = solid.body_reference_key(&history, doc).unwrap().to_vec();
    // Pick top-left edge at X = -2, Z = 2, Y in [0, 3].
    let edge_key = solid
        .edge_reference_keys(&history, doc)
        .unwrap()
        .into_iter()
        .find(|ek| {
            let Ok((a, b, _)) = solid.edge_span(&history, doc, ek) else {
                return false;
            };
            let mid = [
                (a[0] + b[0]) * 0.5,
                (a[1] + b[1]) * 0.5,
                (a[2] + b[2]) * 0.5,
            ];
            (mid[0] - (-2.0)).abs() < 1e-4 && (mid[2] - 2.0).abs() < 1e-4
        })
        .expect("expected top-left edge at X=-2, Z=2");

    let chamfer =
        ChamferDefinition::new(body_key, vec![edge_key], DatumLength::Constant(0.2)).unwrap();
    let tok = history.begin("Chamfer1").unwrap();
    let chamfer_id = history
        .edit(&tok, |snap, ids| {
            snap.create_chamfer("Chamfer1", chamfer.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    // Chamfer removes 0.5 * 0.2 * 0.2 * 3.0 = 0.06 cm^3 per edge.
    let mirror = MirrorDefinition::new(MirrorRecipe {
        version: 2,
        sources: vec![chamfer_id],
        origin: [0.0; 3],
        normal: [1.0, 0.0, 0.0],
        mode: MirrorMode::Features,
        target_body: None,
        additional_target_bodies: Vec::new(),
        remove_original: false,
        solid_operation: MirrorSolidOperation::NewSolid,
        compute_method: MirrorComputeMethod::Identical,
        included_surfaces: Vec::new(),
        plane_ref: Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Yz)),
    })
    .unwrap();
    let tok = history.begin("Mirror1").unwrap();
    let mirror_id = history
        .edit(&tok, |snap, ids| {
            snap.create_mirrored_features("Mirror1", mirror.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let eval = eval_doc(&history, doc);
    let body = eval
        .body(mirror_id)
        .expect("expected mirrored chamfer body");
    let vol = body.volume(&history, doc).unwrap();
    let expected = 24.0 - 2.0 * 0.06;
    assert!(
        (vol - expected).abs() < 1e-5,
        "expected volume {expected} after mirroring chamfer onto opposite edge, saw {vol}"
    );
}
