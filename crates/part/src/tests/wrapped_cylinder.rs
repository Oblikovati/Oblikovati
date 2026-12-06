// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end Martensite v0.18.1 wrapped cylindrical sketch, Boss (#4187), and Flipped Pocket (#4189) tests.
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, NamedSolid, PrismMeshOptions, PrismResolution,
    PrismResolutionPolicy, certified_sketch_regions_with_policy,
    inspect_named_cylinder_face_with_policy, named_solid_part_properties,
    preview_wrapped_cylinder_extrusion,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchPlacement, WrappedCylinderPlacement},
    feature::{
        FeatureId,
        sketch_prism::{
            SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection, SketchPrismSelection,
        },
        work_geometry::DatumLength,
        work_plane::{WorkPlaneFaceReference, WorkPlaneOrigin},
    },
    history::{DocumentEditHistory, DocumentSketchCreation},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::Sketch2D,
};
use std::str::FromStr;

fn test_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-5,
        sew: 1e-4,
        angular: 1e-4,
        display_chordal: 1e-2,
        display_angular: 0.25,
        maximum_tolerance: 1e-3,
    })
}

fn mesh_options() -> PrismMeshOptions {
    PrismMeshOptions {
        chord_error: 0.05,
        angular_error: 0.25,
    }
}

/// Build a named cylindrical part (radius = 10, height = 20 along +Z) and return (history, guid, cylinder_feature, lateral_face_ref, base_volume).
fn build_named_cylinder_part() -> (
    DocumentEditHistory,
    DocumentGuid,
    FeatureId,
    WorkPlaneFaceReference,
    f64,
) {
    let guid = DocumentGuid::from_str("00000000-0000-4000-8000-000000000042").unwrap();
    let mut history = DocumentEditHistory::new(
        crate::tests::harness::document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let token = history.begin("Base Cylinder").unwrap();
    let cyl_feature = history
        .edit::<_, String>(&token, |candidate, reservations| {
            let base_sketch = candidate
                .create_document_sketch(
                    &DocumentSketchCreation {
                        name: "BaseCircle".into(),
                        placement: SketchPlacement::OriginPlane(WorkPlaneOrigin::XY),
                        orientation: None,
                        project_origin: false,
                    },
                    reservations,
                )
                .map_err(|e| e.to_string())?;
            let mut circle_geom = Sketch2D::default();
            let center = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            let circle = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            circle_geom
                .add_point(center, [0.0, 0.0])
                .map_err(|e| e.to_string())?;
            circle_geom
                .add_circle(circle, center, 10.0)
                .map_err(|e| e.to_string())?;
            candidate
                .sketches
                .replace_geometry(base_sketch, circle_geom)
                .map_err(|e| e.to_string())?;
            let solved = candidate
                .sketches
                .solve_one(
                    base_sketch,
                    &candidate.parameters,
                    Default::default(),
                    || false,
                )
                .map_err(|e| e.to_string())?;
            candidate.sketches = solved.candidate;

            let regions =
                certified_sketch_regions_with_policy(candidate, base_sketch, test_policy())
                    .map_err(|e| e.to_string())?;
            assert_eq!(regions.len(), 1);
            let cyl_def = SketchPrismDefinition::new(
                base_sketch,
                regions[0].selection(),
                [
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(20.0),
                ],
            )
            .map_err(|e| e.to_string())?;
            candidate
                .create_sketch_prism("Cylinder1", cyl_def, reservations)
                .map_err(|e| e.to_string())
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .unwrap();
    let body = eval.body(cyl_feature).expect("cylinder body");
    let base_volume = named_solid_part_properties(&history, guid, [body])
        .unwrap()
        .unwrap()
        .geometry
        .volume;
    let expected_vol = std::f64::consts::PI * 10.0 * 10.0 * 20.0;
    assert!(
        (base_volume - expected_vol).abs() < 1e-2,
        "base cylinder volume {base_volume} vs {expected_vol}"
    );

    let lateral_key = find_cylindrical_face_key(body, &history, guid);
    let face_ref = WorkPlaneFaceReference::new(lateral_key).unwrap();
    (history, guid, cyl_feature, face_ref, base_volume)
}

fn find_cylindrical_face_key(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Vec<u8> {
    for key in body.face_reference_keys(history, guid).unwrap() {
        if inspect_named_cylinder_face_with_policy(body, history, guid, &key, 0.0, test_policy())
            .unwrap()
            .is_some()
        {
            return key;
        }
    }
    panic!("expected one named cylindrical lateral face on extruded circle");
}

fn add_wrapped_rect_sketch(
    history: &mut DocumentEditHistory,
    face: WorkPlaneFaceReference,
    seam_angle: f64,
    s_range: [f64; 2],
    z_range: [f64; 2],
) -> (DocumentSketchId, SketchPrismSelection) {
    let token = history.begin("Wrapped Rect").unwrap();
    let result = history
        .edit::<_, String>(&token, |candidate, reservations| {
            let wrapped =
                WrappedCylinderPlacement::new(face, seam_angle).map_err(|e| e.to_string())?;
            let sketch = candidate
                .create_document_sketch(
                    &DocumentSketchCreation {
                        name: "WrappedRect".into(),
                        placement: SketchPlacement::WrappedCylinder(wrapped),
                        orientation: None,
                        project_origin: false,
                    },
                    reservations,
                )
                .map_err(|e| e.to_string())?;
            let mut geom = Sketch2D::default();
            let p0 = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            let p1 = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            let p2 = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            let p3 = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            geom.add_point(p0, [s_range[0], z_range[0]])
                .map_err(|e| e.to_string())?;
            geom.add_point(p1, [s_range[1], z_range[0]])
                .map_err(|e| e.to_string())?;
            geom.add_point(p2, [s_range[1], z_range[1]])
                .map_err(|e| e.to_string())?;
            geom.add_point(p3, [s_range[0], z_range[1]])
                .map_err(|e| e.to_string())?;
            let l0 = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            let l1 = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            let l2 = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            let l3 = reservations
                .allocate_sketch_entity()
                .map_err(|e| e.to_string())?;
            geom.add_line(l0, [p0, p1]).map_err(|e| e.to_string())?;
            geom.add_line(l1, [p1, p2]).map_err(|e| e.to_string())?;
            geom.add_line(l2, [p2, p3]).map_err(|e| e.to_string())?;
            geom.add_line(l3, [p3, p0]).map_err(|e| e.to_string())?;
            candidate
                .sketches
                .replace_geometry(sketch, geom)
                .map_err(|e| e.to_string())?;
            let solved = candidate
                .sketches
                .solve_one(sketch, &candidate.parameters, Default::default(), || false)
                .map_err(|e| e.to_string())?;
            candidate.sketches = solved.candidate;
            let selection = SketchPrismSelection {
                outer: [l0, l1, l2, l3]
                    .into_iter()
                    .map(|curve| SketchDirectedCurve {
                        curve,
                        reversed: false,
                    })
                    .collect(),
                holes: Vec::new(),
            };
            Ok((sketch, selection))
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    result
}

#[test]
fn wrapped_cylinder_boss_and_seam_crossing_preview_and_commit_match_analytic_volume() {
    let (mut history, guid, cyl_feature, face_ref, base_volume) = build_named_cylinder_part();
    // Straddle the seam s = 0: [-1.5, 1.5] x [5.0, 9.0] on R = 10 cylinder, depth = 2.0 outward.
    let (sketch, selection) =
        add_wrapped_rect_sketch(&mut history, face_ref, 0.25, [-1.5, 1.5], [5.0, 9.0]);

    let boss_def = SketchPrismDefinition::new(
        sketch,
        selection,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap();

    // Preview via trim-band extrusion before committing.
    {
        let mut eval_backend =
            CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
        let eval = history
            .snapshot()
            .evaluate_part_features(&mut eval_backend)
            .unwrap();
        let support_body = eval.body(cyl_feature).unwrap();
        let part_snap = history.snapshot().part_eval_snapshot();
        let resolved = boss_def.resolve_wrapped_cylinder(&part_snap).unwrap();
        let preview = preview_wrapped_cylinder_extrusion(
            support_body,
            &history,
            guid,
            resolved,
            test_policy(),
            mesh_options(),
            || false,
        )
        .unwrap();
        assert!(!preview.faces.is_empty(), "expected non-empty boss preview");
        // Cancellation refuses cleanly before publishing.
        let part_snap_cancel = history.snapshot().part_eval_snapshot();
        let resolved_cancel = boss_def
            .resolve_wrapped_cylinder(&part_snap_cancel)
            .unwrap();
        assert!(
            preview_wrapped_cylinder_extrusion(
                support_body,
                &history,
                guid,
                resolved_cancel,
                test_policy(),
                mesh_options(),
                || true,
            )
            .is_err()
        );
    }

    // Commit Boss feature through normal part history & evaluator.
    let token = history.begin("Wrapped Boss").unwrap();
    let boss_feature = history
        .edit::<_, String>(&token, |candidate, reservations| {
            candidate
                .create_sketch_prism("WrappedBoss1", boss_def, reservations)
                .map_err(|e| e.to_string())
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .unwrap();
    let boss_body = eval
        .body(boss_feature)
        .expect("committed wrapped boss body");
    let final_volume = named_solid_part_properties(&history, guid, [boss_body])
        .unwrap()
        .unwrap()
        .geometry
        .volume;

    // Analytic boss volume: A_dev * ((R+h)^2 - R^2) / (2R) = (3 * 4) * (144 - 100) / 20 = 26.4.
    let expected_delta = 12.0 * (12.0_f64.powi(2) - 10.0_f64.powi(2)) / (2.0 * 10.0);
    let actual_delta = final_volume - base_volume;
    assert!(
        (actual_delta - expected_delta).abs() < 0.05,
        "boss volume delta {actual_delta} vs expected {expected_delta}"
    );
}

#[test]
fn wrapped_cylinder_flipped_pocket_cuts_analytic_volume_and_refuses_invalid_cut() {
    let (mut history, guid, cyl_feature, face_ref, base_volume) = build_named_cylinder_part();
    // Seam-crossing inward pocket: [-1.5, 1.5] x [6.0, 10.0] on R = 10, depth = 1.5 inward.
    let (sketch, selection) = add_wrapped_rect_sketch(
        &mut history,
        face_ref.clone(),
        0.0,
        [-1.5, 1.5],
        [6.0, 10.0],
    );

    let pocket_def = SketchPrismDefinition::new(
        sketch,
        selection.clone(),
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.5),
        ],
    )
    .unwrap()
    .with_direction(SketchPrismDirection::Negative)
    .unwrap();

    // Preview Flipped Pocket.
    {
        let mut eval_backend =
            CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
        let eval = history
            .snapshot()
            .evaluate_part_features(&mut eval_backend)
            .unwrap();
        let support_body = eval.body(cyl_feature).unwrap();
        let part_snap = history.snapshot().part_eval_snapshot();
        let resolved = pocket_def.resolve_wrapped_cylinder(&part_snap).unwrap();
        let preview = preview_wrapped_cylinder_extrusion(
            support_body,
            &history,
            guid,
            resolved,
            test_policy(),
            mesh_options(),
            || false,
        )
        .unwrap();
        assert!(
            !preview.faces.is_empty(),
            "expected non-empty pocket preview"
        );
    }

    // Invalid cut (depth = 12.0 > radius 10.0) must be refused before publishing.
    {
        let invalid_cut = SketchPrismDefinition::new(
            sketch,
            selection,
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(12.0),
            ],
        )
        .unwrap()
        .with_direction(SketchPrismDirection::Negative)
        .unwrap();
        let token = history.begin("Bad Pocket").unwrap();
        let bad_feature = history
            .edit::<_, String>(&token, |candidate, reservations| {
                let bad_feature = candidate
                    .create_sketch_prism("BadPocket", invalid_cut, reservations)
                    .map_err(|e| e.to_string())?;
                Ok(bad_feature)
            })
            .unwrap();
        history.commit(&token, false).unwrap();
        let mut eval_backend =
            CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
        let eval = history
            .snapshot()
            .evaluate_part_features(&mut eval_backend)
            .unwrap();
        assert!(
            eval.body(bad_feature).is_none(),
            "inward pocket deeper than cylinder radius must be refused"
        );
        history.undo().unwrap();
    }

    // Commit valid Flipped Pocket.
    let token = history.begin("Wrapped Pocket").unwrap();
    let pocket_feature = history
        .edit::<_, String>(&token, |candidate, reservations| {
            candidate
                .create_sketch_prism("WrappedPocket1", pocket_def, reservations)
                .map_err(|e| e.to_string())
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .unwrap();
    let pocket_body = eval
        .body(pocket_feature)
        .expect("committed wrapped pocket body");
    let final_volume = named_solid_part_properties(&history, guid, [pocket_body])
        .unwrap()
        .unwrap()
        .geometry
        .volume;

    // Analytic cut volume: -A_dev * (R^2 - (R-h)^2) / (2R) = -12 * (100 - 72.25) / 20 = -16.65.
    let expected_delta = -12.0 * (10.0_f64.powi(2) - 8.5_f64.powi(2)) / (2.0 * 10.0);
    let actual_delta = final_volume - base_volume;
    assert!(
        (actual_delta - expected_delta).abs() < 0.05,
        "pocket volume delta {actual_delta} vs expected {expected_delta}"
    );
}

#[path = "wrapped_cylinder_continuity.rs"]
mod continuity;
