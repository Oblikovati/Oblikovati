// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::legacy::eval_source::PartEvalSnapshot;
use crate::tests::harness::oblikovati_persistence::package::{
    LegacyCapStageVerifier, LegacyExtrusionFaceRole, LegacyStagedFeatureIdentity,
};
use std::collections::BTreeMap;

fn apply_staged(mut base: DocumentSnapshot, staged: PartEvalSnapshot) -> DocumentSnapshot {
    base.parameters = staged.parameters;
    base.sketches = staged.sketches;
    base.work_geometry = staged.work_geometry;
    base.model_states = staged.model_states;
    base.ipart_factory = staged.ipart_factory;
    base
}

struct CurrentBodyVerifier;
impl LegacyCapStageVerifier for CurrentBodyVerifier {
    fn solve(&self, snapshot: &mut PartEvalSnapshot) -> Result<(), String> {
        let limits = crate::legacy::eval_source::SketchSolveLimits::default();
        snapshot.sketches = snapshot
            .sketches
            .solve_pending_with_limits(
                &snapshot.parameters,
                limits.max_iterations,
                limits.max_trial_steps,
                limits.relative_tolerance,
                limits.rank_tolerance,
                || false,
                |_| Ok(Vec::new()),
            )
            .0;
        Ok(())
    }
    fn verify(
        &self,
        snapshot: &PartEvalSnapshot,
        document: DocumentGuid,
        feature: FeatureId,
        key: &[u8],
        role: LegacyExtrusionFaceRole,
    ) -> Result<(), String> {
        let replay =
            crate::legacy::eval_source::SnapshotReplay::new(snapshot).map_err(|e| e.to_string())?;
        let body =
            retain_certified_named_sketch_prism(&replay, document, feature, app_resolution())?;
        let actual = body.face_report(replay.history(), document, key)?.role;
        let expected = match role {
            LegacyExtrusionFaceRole::StartCap => PrismFaceRole::Start,
            LegacyExtrusionFaceRole::EndCap => PrismFaceRole::End,
            other => return Err(format!("role {other:?}: expected a cap")),
        };
        if actual != expected {
            return Err(format!("role {actual:?}: expected {expected:?}"));
        }
        Ok(())
    }
}

// Test-only bypass for exercising replay while #3928 has no production qualifier.
struct TestOnlyAssumeQualified;
impl LegacyCapStageVerifier for TestOnlyAssumeQualified {
    fn solve(&self, snapshot: &mut PartEvalSnapshot) -> Result<(), String> {
        CurrentBodyVerifier.solve(snapshot)
    }
    fn qualify_sketch(
        &self,
        snapshot: &PartEvalSnapshot,
        sketch: crate::tests::harness::oblikovati_model::document_sketch::DocumentSketchId,
    ) -> Result<(), String> {
        assert_eq!(sketch, SKETCH);
        assert!(snapshot.require_resolved_sketch(sketch).is_ok());
        Ok(())
    }
    fn verify(
        &self,
        snapshot: &PartEvalSnapshot,
        document: DocumentGuid,
        feature: FeatureId,
        key: &[u8],
        role: LegacyExtrusionFaceRole,
    ) -> Result<(), String> {
        CurrentBodyVerifier.verify(snapshot, document, feature, key, role)
    }
}

struct TestOnlyDecliningQualifier;
impl LegacyCapStageVerifier for TestOnlyDecliningQualifier {
    fn solve(&self, snapshot: &mut PartEvalSnapshot) -> Result<(), String> {
        CurrentBodyVerifier.solve(snapshot)
    }
    fn qualify_sketch(
        &self,
        _: &PartEvalSnapshot,
        sketch: crate::tests::harness::oblikovati_model::document_sketch::DocumentSketchId,
    ) -> Result<(), String> {
        Err(format!("test-only precision decline for {sketch:?}"))
    }
    fn verify(
        &self,
        _: &PartEvalSnapshot,
        _: DocumentGuid,
        _: FeatureId,
        _: &[u8],
        _: LegacyExtrusionFaceRole,
    ) -> Result<(), String> {
        panic!("cap verification must not run after precision decline")
    }
}

const CAP_PLANE: &[u8] = include_bytes!(
    "../../../../../architecture/rust-port/receipts/2026-11-14-go-cap-plane/cube-with-cap-plane.obk"
);

pub(super) fn candidate_and_base(
    bytes: &[u8],
) -> (
    crate::tests::harness::oblikovati_persistence::package::LegacyPartCandidate,
    DocumentSnapshot,
) {
    let package = DocumentPackage::decode(bytes).unwrap();
    let candidate = package
        .prepare_legacy_part_candidate(&GoCubeProfile)
        .unwrap();
    let mut base = selected_sketch_document();
    base.sketches = candidate.sketches.sketches.clone();
    base.parameters = candidate.sketches.parameters.parameters.clone();
    base.work_geometry = Default::default();
    (candidate, base)
}

pub(super) fn identity_mapping() -> BTreeMap<u64, LegacyStagedFeatureIdentity> {
    BTreeMap::from([
        (
            2,
            LegacyStagedFeatureIdentity {
                id: FeatureId(1),
                name: "Extrusion1".into(),
            },
        ),
        (
            3,
            LegacyStagedFeatureIdentity {
                id: FeatureId(2),
                name: "Cap plane".into(),
            },
        ),
    ])
}

#[test]
fn go_cap_fixture_replays_with_test_only_assumed_precision() {
    let (candidate, base) = candidate_and_base(CAP_PLANE);
    let staged = candidate
        .stage_cap_program(
            &base.part_eval_snapshot(),
            document_guid(),
            &identity_mapping(),
            &TestOnlyAssumeQualified,
        )
        .unwrap();
    assert_eq!(staged.work_geometry.features().len(), 2);
    assert!(base.work_geometry.features().is_empty());
    let staged_doc = apply_staged(base.clone(), staged);
    assert!(base.same_metadata_recipe(&staged_doc));
    let ids = RecipeIdAllocator::restore(None, staged_doc.parameters.ids()).unwrap();
    let mut history = DocumentEditHistory::new(staged_doc, ids).unwrap();
    super::legacy_cap_witness::assert_go_cap_offset(&history, 1.);
    let token = history.begin("size").unwrap();
    history
        .edit(&token, |snapshot, _| {
            let id = snapshot.parameters.find("size").unwrap();
            snapshot.parameters.set_expression(id, "20 mm")?;
            let limits = crate::legacy::eval_source::SketchSolveLimits::default();
            snapshot.sketches = snapshot
                .sketches
                .solve_pending_with_limits(
                    &snapshot.parameters,
                    limits.max_iterations,
                    limits.max_trial_steps,
                    limits.relative_tolerance,
                    limits.rank_tolerance,
                    || false,
                    |_| Ok(Vec::new()),
                )
                .0;
            Ok::<(), crate::tests::harness::oblikovati_model::parameter::ParameterError<u64>>(())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    super::legacy_cap_witness::assert_go_cap_offset(&history, 4.);
    history.undo().unwrap();
    super::legacy_cap_witness::assert_go_cap_offset(&history, 1.);
    history.redo().unwrap();
    super::legacy_cap_witness::assert_go_cap_offset(&history, 4.);
    super::legacy_cap_witness::assert_go_cap_offset(&reopened_history(&history), 4.);
}

#[test]
fn staging_declines_current_solve_without_precision_qualification() {
    let (candidate, base) = candidate_and_base(CAP_PLANE);
    let original = base.clone();
    let error = candidate
        .stage_cap_program(
            &base.part_eval_snapshot(),
            document_guid(),
            &identity_mapping(),
            &CurrentBodyVerifier,
        )
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("qualified spatial and angular solve evidence is unavailable (#3928)"),
        "{error}"
    );
    assert!(base.sketches.same_recipe(&original.sketches));
    assert!(base.parameters.same_recipe(&original.parameters));
    assert!(
        base.work_geometry
            .same_work_geometry_recipe(&original.work_geometry)
    );
}

#[test]
fn staging_preserves_a_qualifier_decline_and_skips_cap_verification() {
    let (candidate, base) = candidate_and_base(CAP_PLANE);
    let original = base.clone();
    let error = candidate
        .stage_cap_program(
            &base.part_eval_snapshot(),
            document_guid(),
            &identity_mapping(),
            &TestOnlyDecliningQualifier,
        )
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("test-only precision decline for DocumentSketchId(1)"),
        "{error}"
    );
    assert!(base.sketches.same_recipe(&original.sketches));
    assert!(
        base.work_geometry
            .same_work_geometry_recipe(&original.work_geometry)
    );
}

struct NoSolve;
impl LegacyCapStageVerifier for NoSolve {
    fn solve(&self, _: &mut PartEvalSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn verify(
        &self,
        _: &PartEvalSnapshot,
        _: DocumentGuid,
        _: FeatureId,
        _: &[u8],
        _: LegacyExtrusionFaceRole,
    ) -> Result<(), String> {
        Ok(())
    }
}

struct TamperingSolve;
impl LegacyCapStageVerifier for TamperingSolve {
    fn solve(&self, snapshot: &mut PartEvalSnapshot) -> Result<(), String> {
        let id = snapshot.parameters.find("size").unwrap();
        snapshot
            .parameters
            .set_expression(id, "20 mm")
            .map_err(|e| e.to_string())
    }
    fn verify(
        &self,
        _: &PartEvalSnapshot,
        _: DocumentGuid,
        _: FeatureId,
        _: &[u8],
        _: LegacyExtrusionFaceRole,
    ) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn staging_refuses_unsolved_or_mutated_source_without_changing_the_base() {
    let (candidate, base) = candidate_and_base(CAP_PLANE);
    let original = base.clone();
    for verifier in [&NoSolve as &dyn LegacyCapStageVerifier, &TamperingSolve] {
        assert!(
            candidate
                .stage_cap_program(
                    &base.part_eval_snapshot(),
                    document_guid(),
                    &identity_mapping(),
                    verifier
                )
                .is_err()
        );
        assert!(base.same_metadata_recipe(&original));
        assert!(base.sketches.same_recipe(&original.sketches));
        assert!(base.parameters.same_recipe(&original.parameters));
        assert!(
            base.work_geometry
                .same_work_geometry_recipe(&original.work_geometry)
        );
    }
}

#[test]
fn staging_refuses_missing_duplicate_and_extra_feature_assignments() {
    let (candidate, base) = candidate_and_base(CAP_PLANE);
    let mut missing = identity_mapping();
    missing.remove(&3);
    let mut duplicate = identity_mapping();
    duplicate.get_mut(&3).unwrap().id = FeatureId(1);
    let mut extra = identity_mapping();
    extra.insert(
        4,
        LegacyStagedFeatureIdentity {
            id: FeatureId(4),
            name: "Extra".into(),
        },
    );
    for mapping in [missing, duplicate, extra] {
        assert!(
            candidate
                .stage_cap_program(
                    &base.part_eval_snapshot(),
                    document_guid(),
                    &mapping,
                    &CurrentBodyVerifier
                )
                .is_err()
        );
    }
}

#[test]
fn staging_refuses_go_side_faces_without_source_curve_evidence() {
    let bytes = include_bytes!(
        "../../../../../architecture/rust-port/receipts/2026-11-14-go-dependent-face/cube-with-face-plane.obk"
    );
    let (candidate, base) = candidate_and_base(bytes);
    let error = candidate
        .stage_cap_program(
            &base.part_eval_snapshot(),
            document_guid(),
            &identity_mapping(),
            &TestOnlyAssumeQualified,
        )
        .unwrap_err();
    assert!(
        error.to_string().contains("source-curve lineage"),
        "{error}"
    );
    assert!(base.work_geometry.features().is_empty());
}
