// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for surface-only Solid/Body mirror (Join, NewSolid, and remove_original).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::{
    document_snapshot,
    oblikovati_martensite::{CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy},
    oblikovati_model::{
        feature::{
            FeatureEvaluationStatus,
            mirror::{
                MirrorComputeMethod, MirrorDefinition, MirrorMode, MirrorRecipe,
                MirrorSolidOperation,
            },
            surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
        },
        history::DocumentEditHistory,
        identity::{DocumentGuid, RecipeIdAllocator},
    },
};
use std::collections::BTreeSet;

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

fn build_surface_plane_history() -> (DocumentEditHistory, DocumentGuid, Vec<u8>) {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let snapshot = document_snapshot::empty_snapshot();
    let mut history = DocumentEditHistory::new(
        snapshot,
        RecipeIdAllocator::restore(Some(500), &[1]).unwrap(),
    )
    .unwrap();
    let plane_def = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
        origin: [3.0, 0.0, 0.0],
        u_axis: [1.0, 0.0, 0.0],
        v_axis: [0.0, 1.0, 0.0],
        width: 2.0,
        height: 5.0,
        degree: None,
        spans: None,
    })
    .unwrap();
    let tok = history.begin("PlaneSurface1").unwrap();
    history
        .edit(&tok, |snap, ids| {
            snap.create_surfacing_feature("PlaneSurface1", plane_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let before = eval_doc(&history, doc);
    let body = before.ordered_bodies().next().unwrap();
    assert!(body.is_surface(), "expected open surface body");
    let body_key = body.body_reference_key(&history, doc).unwrap().to_vec();
    (history, doc, body_key)
}

fn add_surface_body_mirror(
    history: &mut DocumentEditHistory,
    name: &str,
    body_key: Vec<u8>,
    normal: [f64; 3],
    operation: MirrorSolidOperation,
    remove_original: bool,
) {
    let mirror_def = MirrorDefinition::new(MirrorRecipe {
        version: 2,
        sources: Vec::new(),
        origin: [0.0, 0.0, 0.0],
        normal,
        mode: MirrorMode::Solid,
        target_body: Some(body_key),
        additional_target_bodies: Vec::new(),
        remove_original,
        solid_operation: operation,
        compute_method: MirrorComputeMethod::Identical,
        included_surfaces: Vec::new(),
        plane_ref: None,
    })
    .unwrap();
    let tok = history.begin(name).unwrap();
    history
        .edit(&tok, |snap, ids| {
            snap.create_mirrored_features(name, mirror_def.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
}

#[test]
fn surface_only_body_mirror_join_preserves_lineage_and_doubles_faces() {
    let (mut history, doc, body_key) = build_surface_plane_history();
    let before = eval_doc(&history, doc);
    let pre_body = before.ordered_bodies().next().unwrap();
    let pre_faces = pre_body.face_reference_keys(&history, doc).unwrap();
    let pre_subentities = pre_body.subentity_reference_keys(&history, doc).unwrap();
    let pre_area = pre_body.surface_area_mm2(&history, doc).unwrap();

    add_surface_body_mirror(
        &mut history,
        "MirrorJoin1",
        body_key.clone(),
        [1.0, 0.0, 0.0],
        MirrorSolidOperation::Join,
        false,
    );

    let after = eval_doc(&history, doc);
    assert!(
        after
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "after mirror health: {:?}",
        after.health()
    );
    let bodies: Vec<_> = after.ordered_bodies().collect();
    assert_eq!(bodies.len(), 1, "join mirror must keep one surface body");
    let post_body = bodies[0];
    assert!(post_body.is_surface(), "joined mirror must stay a surface");
    assert_eq!(
        post_body.body_reference_key(&history, doc).unwrap(),
        body_key.as_slice(),
        "primary body key must remain preserved for verify_replaced_mirror_refs"
    );

    let post_faces = post_body.face_reference_keys(&history, doc).unwrap();
    assert_eq!(
        post_faces.len(),
        2 * pre_faces.len(),
        "surface join mirror must double face count"
    );
    let post_area = post_body.surface_area_mm2(&history, doc).unwrap();
    assert!(
        (post_area - 2.0 * pre_area).abs() < 1e-2,
        "expected doubled surface area ~{:.2} mm^2, got {:.2}",
        2.0 * pre_area,
        post_area
    );

    let pre_set: BTreeSet<&[u8]> = pre_faces.iter().map(Vec::as_slice).collect();
    for orig in &pre_faces {
        assert!(
            post_faces.contains(orig),
            "original surface face key must stay live after join mirror"
        );
    }
    let post_subentities = post_body.subentity_reference_keys(&history, doc).unwrap();
    for orig in &pre_subentities {
        assert!(
            post_subentities.contains(orig),
            "original surface edge/vertex key must stay live after join mirror"
        );
    }
    for reflected in post_faces
        .iter()
        .filter(|k| !pre_set.contains(k.as_slice()))
    {
        let derived = crate::identity::DerivedReferenceName::decode(reflected)
            .expect("reflected surface face must decode as provenance DerivedReferenceName");
        assert!(
            derived
                .parents()
                .iter()
                .any(|p| pre_set.contains(p.as_slice())),
            "reflected surface face must reference its original source face key"
        );
    }

    // Chaining a second join mirror across XZ must also retain lineage and double faces again.
    add_surface_body_mirror(
        &mut history,
        "MirrorJoin2",
        body_key.clone(),
        [0.0, 0.0, 1.0],
        MirrorSolidOperation::Join,
        false,
    );
    let after2 = eval_doc(&history, doc);
    assert!(
        after2
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "second mirror health: {:?}",
        after2.health()
    );
    let post2_faces = after2
        .ordered_bodies()
        .next()
        .unwrap()
        .face_reference_keys(&history, doc)
        .unwrap();
    assert_eq!(post2_faces.len(), 4 * pre_faces.len());
}

#[test]
fn surface_only_body_mirror_new_solid_and_remove_original_preserve_expected_bodies() {
    let (mut history_new, doc, body_key_new) = build_surface_plane_history();
    add_surface_body_mirror(
        &mut history_new,
        "MirrorNewSurface",
        body_key_new,
        [1.0, 0.0, 0.0],
        MirrorSolidOperation::NewSolid,
        false,
    );
    let after_new = eval_doc(&history_new, doc);
    assert!(
        after_new
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "new surface mirror health: {:?}",
        after_new.health()
    );
    assert_eq!(
        after_new.ordered_bodies().count(),
        2,
        "NewSolid surface mirror must produce a separate second surface body"
    );

    let (mut history_rm, doc, body_key_rm) = build_surface_plane_history();
    add_surface_body_mirror(
        &mut history_rm,
        "MirrorReplaceSurface",
        body_key_rm.clone(),
        [1.0, 0.0, 0.0],
        MirrorSolidOperation::Join,
        true,
    );
    let after_rm = eval_doc(&history_rm, doc);
    assert!(
        after_rm
            .health()
            .iter()
            .all(|h| h.status == FeatureEvaluationStatus::Healthy),
        "remove_original surface mirror health: {:?}",
        after_rm.health()
    );
    let rm_bodies: Vec<_> = after_rm.ordered_bodies().collect();
    assert_eq!(rm_bodies.len(), 1);
    assert_eq!(
        rm_bodies[0].body_reference_key(&history_rm, doc).unwrap(),
        body_key_rm.as_slice()
    );
    assert_eq!(
        rm_bodies[0]
            .face_reference_keys(&history_rm, doc)
            .unwrap()
            .len(),
        1
    );
}
