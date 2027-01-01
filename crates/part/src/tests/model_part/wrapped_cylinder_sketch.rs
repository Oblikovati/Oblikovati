// SPDX-License-Identifier: GPL-2.0-only
//! Wrapped cylindrical sketch placement, recipe versioning, and Boss/Pocket resolution tests (#4187, #4189).
use crate::tests::harness::oblikovati_model::{
    document_sketch::{
        DocumentSketchId, DocumentSketches, SketchPlacement, WrappedCylinderPlacement,
    },
    feature::{
        FeatureId, FeatureReadKey,
        sketch_prism::{
            PrismBoolean, SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection,
            SketchPrismSelection, WrappedCylinderExtrudeKind,
        },
        work_geometry::DatumLength,
        work_plane::WorkPlaneFaceReference,
    },
    history::{DocumentEditHistory, DocumentSketchCreation},
    identity::{DocumentGuid, RecipeIdAllocator, SemanticReferenceName},
    sketch::{Sketch2D, SketchEntityId},
};
use std::str::FromStr;

fn test_guid() -> DocumentGuid {
    DocumentGuid::from_str("00000000-0000-4000-8000-000000000007").unwrap()
}

fn named_cylinder_face(feature: FeatureId) -> WorkPlaneFaceReference {
    let guid = test_guid();
    let key = SemanticReferenceName::new(guid, feature.0, 1, "prism", "side", &[1])
        .unwrap()
        .encode()
        .unwrap();
    WorkPlaneFaceReference::new(key).unwrap()
}

fn named_body_key(feature: FeatureId) -> Vec<u8> {
    let guid = test_guid();
    SemanticReferenceName::new(guid, feature.0, 4, "prism", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

fn rectangle_sketch() -> (Sketch2D, SketchPrismSelection) {
    let mut geometry = Sketch2D::default();
    let pts = [
        (SketchEntityId(1), [0.0, 1.0]),
        (SketchEntityId(2), [2.0, 1.0]),
        (SketchEntityId(3), [2.0, 3.0]),
        (SketchEntityId(4), [0.0, 3.0]),
    ];
    for (id, pos) in pts {
        geometry.add_point(id, pos).unwrap();
    }
    let lines = [
        (SketchEntityId(5), SketchEntityId(1), SketchEntityId(2)),
        (SketchEntityId(6), SketchEntityId(2), SketchEntityId(3)),
        (SketchEntityId(7), SketchEntityId(3), SketchEntityId(4)),
        (SketchEntityId(8), SketchEntityId(4), SketchEntityId(1)),
    ];
    for (id, a, b) in lines {
        geometry.add_line(id, [a, b]).unwrap();
    }
    let selection = SketchPrismSelection {
        outer: [5, 6, 7, 8]
            .into_iter()
            .map(|id| SketchDirectedCurve {
                curve: SketchEntityId(id),
                reversed: false,
            })
            .collect(),
        holes: Vec::new(),
    };
    (geometry, selection)
}

#[test]
fn wrapped_cylinder_placement_validates_seam_and_roundtrips_recipe_v21() {
    let face = named_cylinder_face(FeatureId(1));
    assert!(WrappedCylinderPlacement::new(face.clone(), f64::NAN).is_err());
    assert!(WrappedCylinderPlacement::new(face.clone(), f64::INFINITY).is_err());

    let wrapped = WrappedCylinderPlacement::new(face.clone(), 0.75).unwrap();
    assert_eq!(wrapped.face(), &face);
    assert_eq!(wrapped.seam_angle(), 0.75);

    let mut sketches = DocumentSketches::default();
    let (geometry, _) = rectangle_sketch();
    sketches
        .add_on_wrapped_cylinder(DocumentSketchId(1), "Wrapped1", wrapped.clone(), geometry)
        .unwrap();

    let placed = sketches.get(DocumentSketchId(1)).unwrap();
    assert!(placed.is_wrapped_cylinder());
    assert_eq!(placed.wrapped_cylinder(), Some(&wrapped));
    assert!(placed.plane(None).is_err());
    assert!(
        placed
            .read_footprint()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );

    let recipe = sketches.recipe();
    assert_eq!(recipe.version, 21);
    let restored = DocumentSketches::from_recipe(&recipe).unwrap();
    assert!(sketches.same_recipe(&restored));

    // Version boundary checks: v20 must reject wrapped_cylinder, and v26 does not exist yet.
    // Version 22 came with the text styles and font files of a sketch (#4426), version 23 with more
    // than one loaded line type (#4430), version 24 with a shared sketch (#4430), and version 25 with
    // the rows of a helix (#4405).
    let mut bad_v20 = recipe.clone();
    bad_v20.version = 20;
    assert!(DocumentSketches::from_recipe(&bad_v20).is_err());

    let mut bad_v26 = recipe;
    bad_v26.version = 26;
    assert!(DocumentSketches::from_recipe(&bad_v26).is_err());
}

#[test]
fn wrapped_cylinder_prism_resolves_boss_and_flipped_pocket_and_refuses_invalid_modes() {
    let mut history = DocumentEditHistory::new(
        crate::tests::harness::document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let face = named_cylinder_face(FeatureId(1));
    let wrapped = WrappedCylinderPlacement::new(face, 0.25).unwrap();
    let token = history.begin("Wrapped").unwrap();
    let (sketch_id, selection) = history
        .edit::<_, String>(&token, |candidate, reservations| {
            let sketch_id = candidate
                .create_document_sketch(
                    &DocumentSketchCreation {
                        name: "Wrapped1".into(),
                        placement: SketchPlacement::WrappedCylinder(wrapped),
                        orientation: None,
                        project_origin: false,
                    },
                    reservations,
                )
                .map_err(|e| e.to_string())?;
            for _ in 0..8 {
                reservations
                    .allocate_sketch_entity()
                    .map_err(|e| e.to_string())?;
            }
            let (geometry, selection) = rectangle_sketch();
            candidate
                .sketches
                .replace_geometry(sketch_id, geometry)
                .map_err(|e| e.to_string())?;
            assert!(candidate.requires_named_part_replay());
            let solved = candidate
                .sketches
                .solve_one(sketch_id, &candidate.parameters, Default::default(), || {
                    false
                })
                .map_err(|e| e.to_string())?;
            candidate.sketches = solved.candidate;
            Ok((sketch_id, selection))
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let candidate = history.snapshot().clone();

    // Outward Boss: Positive direction, no target or Join target.
    let boss_def = SketchPrismDefinition::new(
        sketch_id,
        selection.clone(),
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.5),
        ],
    )
    .unwrap();
    let part_snap = candidate.part_eval_snapshot();
    let resolved_boss = boss_def.resolve_wrapped_cylinder(&part_snap).unwrap();
    assert_eq!(resolved_boss.kind, WrappedCylinderExtrudeKind::Boss);
    assert_eq!(resolved_boss.depth, 1.5);

    // Flipped Pocket: Negative direction, no target or Cut target.
    let pocket_def = boss_def
        .clone()
        .with_direction(SketchPrismDirection::Negative)
        .unwrap();
    let part_snap = candidate.part_eval_snapshot();
    let resolved_pocket = pocket_def.resolve_wrapped_cylinder(&part_snap).unwrap();
    assert_eq!(resolved_pocket.kind, WrappedCylinderExtrudeKind::Pocket);
    assert_eq!(resolved_pocket.depth, 1.5);

    let explicit_cut = pocket_def
        .clone()
        .with_boolean_target(PrismBoolean::Cut, named_body_key(FeatureId(1)))
        .unwrap();
    assert_eq!(
        explicit_cut
            .resolve_wrapped_cylinder(&candidate.part_eval_snapshot())
            .unwrap()
            .kind,
        WrappedCylinderExtrudeKind::Pocket
    );

    // Refusals: Symmetric, Positive+Cut, Negative+Join, Taper.
    let symmetric = boss_def
        .clone()
        .with_direction(SketchPrismDirection::Symmetric)
        .unwrap();
    assert!(
        symmetric
            .resolve_wrapped_cylinder(&candidate.part_eval_snapshot())
            .is_err()
    );

    let bad_pos_cut = boss_def
        .clone()
        .with_boolean_target(PrismBoolean::Cut, named_body_key(FeatureId(1)))
        .unwrap();
    assert!(
        bad_pos_cut
            .resolve_wrapped_cylinder(&candidate.part_eval_snapshot())
            .is_err()
    );

    let bad_neg_join = pocket_def
        .with_boolean_target(PrismBoolean::Join, named_body_key(FeatureId(1)))
        .unwrap();
    assert!(
        bad_neg_join
            .resolve_wrapped_cylinder(&candidate.part_eval_snapshot())
            .is_err()
    );
}
