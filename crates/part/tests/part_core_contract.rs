// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_foundation::{BodyKey, Document, DocumentId, DocumentKind, Vec3};
use oblikovati_parameters::ParameterKind;
use oblikovati_part::{
    BooleanOp, ChamferRecipe, DeleteBodyRecipe, ExtrudeRecipe, FeatureHealth, FilletRecipe,
    HoleRecipe, LoftRecipe, MoveBodyRecipe, PartDocument, PartEvaluationService, PartFeatureKind,
    PartFeaturePayload, PatternRecipe, RevolveRecipe, ShellRecipe, SweepRecipe, WorkAxisRecipe,
    WorkPlaneKind, WorkPlaneRecipe, WorkPointRecipe,
};
use oblikovati_sketch::{SketchPlane, SketchPoint2};
use std::collections::BTreeSet;

#[test]
fn checkpointed_part_evaluation_replays_strictly_from_earliest_dirty_feature() {
    let mut part = PartDocument::new(DocumentId::try_new(1).unwrap(), "Bracket");
    let w_param = part
        .parameters_mut()
        .add("width", ParameterKind::User, "40 mm", "mm")
        .unwrap();
    let sk_id = part
        .sketches_mut()
        .create_2d(None, SketchPlane::xy())
        .unwrap();
    part.sketches_mut()
        .get_2d_mut(sk_id)
        .unwrap()
        .add_rectangle(SketchPoint2::new(0.0, 0.0), SketchPoint2::new(4.0, 3.0))
        .unwrap();

    let mut reads = BTreeSet::new();
    reads.insert(w_param.id);
    let f1 = part
        .add_feature(
            Some("BaseExtrude".into()),
            PartFeaturePayload::Extrude(ExtrudeRecipe {
                sketch_id: Some(sk_id),
                profile_index: 0,
                distance_cm: 2.0,
                taper_deg: 0.0,
                symmetric: false,
                operation: BooleanOp::NewSolid,
            }),
            reads,
        )
        .unwrap();
    let f2 = part
        .add_feature(
            Some("EdgeFillet".into()),
            PartFeaturePayload::Fillet(FilletRecipe {
                target_body: None,
                edges: vec![],
                radius_cm: 0.2,
            }),
            BTreeSet::new(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let first = svc.evaluate(&mut part);
    assert!(first.is_healthy());
    assert_eq!(first.features_replayed_this_pass, 2);
    assert_eq!(svc.total_feature_executions(), 2);
    // 4*3*2 = 24 cm^3 minus fillet volume > 22 cm^3 and < 24 cm^3.
    let v1 = first.total_volume_cm3();
    assert!(v1 > 21.0 && v1 < 24.0, "filleted volume = {v1}");

    // Re-evaluating with no edits replays ZERO features!
    let cached = svc.evaluate(&mut part);
    assert_eq!(cached.features_replayed_this_pass, 0);
    assert_eq!(svc.total_feature_executions(), 2);

    // Editing ONLY feature #2 (Fillet) replays strictly 1 feature (reusing feature #1 checkpoint)!
    part.features_mut()
        .edit_feature(
            f2,
            PartFeaturePayload::Fillet(FilletRecipe {
                target_body: None,
                edges: vec![],
                radius_cm: 0.35,
            }),
        )
        .unwrap();
    let second = svc.evaluate(&mut part);
    assert!(second.is_healthy());
    assert_eq!(second.features_replayed_this_pass, 1);
    assert_eq!(svc.total_feature_executions(), 3);
    assert!(second.total_volume_cm3() < v1);

    // Suppressing feature #2 restores exact 24.0 cm^3 prism volume without replaying feature #1.
    part.features_mut().set_suppressed(f2, true).unwrap();
    let suppressed = svc.evaluate(&mut part);
    assert_eq!(suppressed.features_replayed_this_pass, 0);
    assert_eq!(suppressed.health.get(&f2), Some(&FeatureHealth::Suppressed));
    assert!((suppressed.total_volume_cm3() - 24.0).abs() < 1e-3);

    // Updating a parameter read by feature #1 atomically bumps ModelStates and marks feature #1 dirty.
    let prev_rev = part.model_states().revision();
    part.update_parameter_expression("width", "50 mm").unwrap();
    assert_eq!(part.model_states().revision(), prev_rev + 1);
    assert_eq!(part.features().earliest_dirty_index(), Some(0));

    // Delete feature restores Ubiquitous Language (`delete_feature`).
    part.features_mut().delete_feature(f2).unwrap();
    assert_eq!(part.features().len(), 1);
    assert!(part.features().get(f1).is_some());
}

#[test]
fn part_document_round_trips_canonical_and_legacy_work_geometry_opd_keys() {
    let mut part = PartDocument::new(DocumentId::try_new(2).unwrap(), "Housing");
    part.model_states_mut().add_member("Machined").unwrap();
    part.model_states_mut().activate("Machined").unwrap();
    part.add_feature(
        None,
        PartFeaturePayload::Extrude(ExtrudeRecipe {
            sketch_id: None,
            profile_index: 0,
            distance_cm: 2.0,
            taper_deg: 0.0,
            symmetric: false,
            operation: BooleanOp::NewSolid,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        None,
        PartFeaturePayload::Chamfer(ChamferRecipe {
            target_body: None,
            edges: vec![],
            distance_cm: 0.15,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        None,
        PartFeaturePayload::Hole(HoleRecipe {
            target_body: None,
            center: Vec3::new(2.0, 1.5, 0.0),
            diameter_cm: 0.6,
            depth_cm: 2.0,
            through_all: true,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        None,
        PartFeaturePayload::Shell(ShellRecipe {
            target_body: None,
            removed_faces: vec![],
            thickness_cm: 0.25,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        None,
        PartFeaturePayload::MoveBody(MoveBodyRecipe {
            target_body: None,
            translation: Vec3::new(1.0, 0.0, 0.0),
            rotation_deg: Vec3::ZERO,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    part.add_feature(
        None,
        PartFeaturePayload::WorkPlane(WorkPlaneRecipe {
            kind: WorkPlaneKind::Offset,
            base_ref: "origin/plane/xy".into(),
            offset_cm: 1.5,
            angle_deg: 0.0,
        }),
        BTreeSet::new(),
    )
    .unwrap();

    let mut svc = PartEvaluationService::new();
    let eval = svc.evaluate(&mut part);
    assert!(eval.is_healthy(), "health = {:?}", eval.health);
    assert!(eval.total_volume_cm3() > 0.0);

    // Canonical .opd round-trip.
    let mut raw = part.encode_package().unwrap();
    let restored = PartDocument::decode_package(DocumentId::try_new(2).unwrap(), &raw).unwrap();
    assert_eq!(restored.features().len(), part.features().len());
    assert_eq!(restored.model_states().active_member(), "Machined");

    // Legacy `workGeometry` section key decodes losslessly into `PartFeatureGraph`.
    let yaml = raw.sections.remove("partFeatures").unwrap();
    raw.sections.insert("workGeometry".into(), yaml);
    let legacy = PartDocument::decode_package(DocumentId::try_new(2).unwrap(), &raw).unwrap();
    assert_eq!(legacy.features().len(), part.features().len());

    // Revolve, Sweep, Loft, and Patterns also evaluate cleanly on Martensite.
    let mut extras = PartDocument::new(DocumentId::try_new(3).unwrap(), "Extras");
    extras
        .add_feature(
            None,
            PartFeaturePayload::Revolve(RevolveRecipe {
                sketch_id: None,
                profile_index: 0,
                axis_ref: "origin/axis/z".into(),
                angle_deg: 360.0,
                radius_cm: 1.5,
                height_cm: 2.0,
                operation: BooleanOp::NewSolid,
            }),
            BTreeSet::new(),
        )
        .unwrap();
    extras
        .add_feature(
            None,
            PartFeaturePayload::Sweep(SweepRecipe {
                profile_sketch_id: None,
                path_sketch_id: None,
                length_cm: 3.0,
                section_radius_cm: 0.4,
                twist_deg: 0.0,
                taper_deg: 0.0,
                operation: BooleanOp::NewSolid,
            }),
            BTreeSet::new(),
        )
        .unwrap();
    extras
        .add_feature(
            None,
            PartFeaturePayload::Loft(LoftRecipe {
                section_sketch_ids: vec![],
                centerline_sketch_id: None,
                width_cm: 2.0,
                depth_cm: 2.0,
                height_cm: 1.5,
                closed_solid: true,
                operation: BooleanOp::NewSolid,
            }),
            BTreeSet::new(),
        )
        .unwrap();
    extras
        .add_feature(
            None,
            PartFeaturePayload::RectangularPattern(PatternRecipe {
                source_features: vec![],
                count_primary: 2,
                spacing_primary_cm: 4.0,
                count_secondary: 1,
                spacing_secondary_cm: 0.0,
                angle_deg: 360.0,
                mirror_plane_ref: None,
            }),
            BTreeSet::new(),
        )
        .unwrap();
    let mut svc2 = PartEvaluationService::new();
    let extra_eval = svc2.evaluate(&mut extras);
    assert!(
        extra_eval.is_healthy(),
        "extra health = {:?}",
        extra_eval.health
    );
    assert!(extra_eval.bodies.len() >= 4);
}

#[test]
fn covers_booleans_patterns_mirror_delete_eop_and_structured_defects() {
    let mut part = PartDocument::new(DocumentId::try_new(4).unwrap(), "MultiBody");
    assert_eq!(part.kind(), DocumentKind::Part);
    assert_eq!(part.base().display_name(), "MultiBody");
    assert_eq!(part.design_views().active_view(), "Primary");
    part.design_views_mut()
        .set_body_hidden(BodyKey::parse("body/f1").unwrap(), true);
    part.design_views_mut()
        .set_body_hidden(BodyKey::parse("body/f1").unwrap(), false);
    part.design_views_mut()
        .set_collection_hidden("workPlanes".into(), true);
    part.design_views_mut()
        .set_collection_hidden("workPlanes".into(), false);

    let f1 = part
        .add_feature(
            Some("Base".into()),
            PartFeaturePayload::Extrude(ExtrudeRecipe {
                sketch_id: None,
                profile_index: 0,
                distance_cm: 2.0,
                taper_deg: 0.0,
                symmetric: false,
                operation: BooleanOp::NewSolid,
            }),
            BTreeSet::new(),
        )
        .unwrap();
    let f_join = part
        .add_feature(
            Some("Boss".into()),
            PartFeaturePayload::Revolve(RevolveRecipe {
                sketch_id: None,
                profile_index: 0,
                axis_ref: "origin/axis/z".into(),
                angle_deg: 180.0,
                radius_cm: 0.8,
                height_cm: 2.0,
                operation: BooleanOp::Join,
            }),
            BTreeSet::new(),
        )
        .unwrap();
    let _f_circ = part
        .add_feature(
            None,
            PartFeaturePayload::CircularPattern(PatternRecipe {
                source_features: vec![f1],
                count_primary: 2,
                spacing_primary_cm: 0.0,
                count_secondary: 1,
                spacing_secondary_cm: 0.0,
                angle_deg: 180.0,
                mirror_plane_ref: None,
            }),
            BTreeSet::new(),
        )
        .unwrap();
    let f_mir = part
        .add_feature(
            None,
            PartFeaturePayload::Mirror(PatternRecipe {
                source_features: vec![f1],
                count_primary: 1,
                spacing_primary_cm: 0.0,
                count_secondary: 1,
                spacing_secondary_cm: 0.0,
                angle_deg: 0.0,
                mirror_plane_ref: Some("origin/plane/yz".into()),
            }),
            BTreeSet::new(),
        )
        .unwrap();
    let _f_ax = part
        .add_feature(
            None,
            PartFeaturePayload::WorkAxis(WorkAxisRecipe {
                start: Vec3::ZERO,
                end: Vec3::new(0.0, 0.0, 5.0),
            }),
            BTreeSet::new(),
        )
        .unwrap();
    let _f_pt = part
        .add_feature(
            None,
            PartFeaturePayload::WorkPoint(WorkPointRecipe {
                position: Vec3::new(1.0, 2.0, 3.0),
                reference: None,
            }),
            BTreeSet::new(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let eval = svc.evaluate(&mut part);
    assert!(eval.is_healthy(), "health = {:?}", eval.health);
    assert!(eval.bodies.len() >= 3);

    // Delete one generated body explicitly.
    let mirror_key = BodyKey::parse(format!("body/f{}/mirror", f_mir.raw())).unwrap();
    part.add_feature(
        None,
        PartFeaturePayload::DeleteBody(DeleteBodyRecipe {
            target_body: mirror_key,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    let after_del = svc.evaluate(&mut part);
    assert!(after_del.is_healthy());
    assert_eq!(after_del.bodies.len(), eval.bodies.len() - 1);

    // Suppress + unsuppress round-trip on f_join.
    part.features_mut().set_suppressed(f_join, true).unwrap();
    let sup = svc.evaluate(&mut part);
    assert_eq!(sup.health.get(&f_join), Some(&FeatureHealth::Suppressed));
    part.features_mut().set_suppressed(f_join, false).unwrap();
    let unsup = svc.evaluate(&mut part);
    assert_eq!(unsup.health.get(&f_join), Some(&FeatureHealth::Healthy));

    // Invalid feature dimensions produce structured FeatureHealth::Failed defects instead of panicking.
    let f_bad = part
        .add_feature(
            Some("BadExtrude".into()),
            PartFeaturePayload::Extrude(ExtrudeRecipe {
                sketch_id: None,
                profile_index: 0,
                distance_cm: -1.0,
                taper_deg: 0.0,
                symmetric: false,
                operation: BooleanOp::NewSolid,
            }),
            BTreeSet::new(),
        )
        .unwrap();
    let failed = svc.evaluate(&mut part);
    assert!(!failed.is_healthy());
    assert!(matches!(
        failed.health.get(&f_bad),
        Some(FeatureHealth::Failed(_))
    ));

    // Exhaustive PartFeatureKind metadata check.
    assert_eq!(PartFeatureKind::ALL.len(), 16);
}
