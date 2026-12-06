// SPDX-License-Identifier: GPL-2.0-only
//! Check Go visibility transfer without asserting kernel precision.
use super::*;
use crate::tests::harness::oblikovati_model::{
    feature::FeatureId, history::DocumentSnapshot, identity::DocumentGuid,
};
use crate::tests::harness::oblikovati_persistence::package::{
    LegacyExtrusionFaceRole, LegacyPartCandidate, LegacyPartStageVerifier,
    LegacyStagedFeatureIdentity,
};
use std::collections::BTreeMap;

use crate::tests::sketch_prism::fixtures as fixture;

struct FakeCapBinding;
impl crate::tests::harness::oblikovati_persistence::package::LegacyCapBindingVerifier
    for FakeCapBinding
{
    fn verify(&self, _: &[u8], _: LegacyExtrusionFaceRole) -> Result<(), String> {
        Ok(())
    }
}

struct FakeStageVerifier;
impl LegacyPartStageVerifier for FakeStageVerifier {
    fn solve(
        &self,
        snapshot: &mut crate::legacy::eval_source::PartEvalSnapshot,
    ) -> Result<(), String> {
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
    fn qualify_sketch(
        &self,
        snapshot: &crate::legacy::eval_source::PartEvalSnapshot,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        snapshot
            .require_resolved_sketch(sketch)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
    fn verify(
        &self,
        _: &crate::legacy::eval_source::PartEvalSnapshot,
        _: DocumentGuid,
        _: FeatureId,
        _: &[u8],
        role: LegacyExtrusionFaceRole,
    ) -> Result<(), String> {
        if role == LegacyExtrusionFaceRole::EndCap {
            Ok(())
        } else {
            Err(format!("role {role:?}: expected end cap"))
        }
    }
}
fn cap_source(visibility: &str) -> String {
    let source = include_str!(
        "../../../../../../architecture/rust-port/receipts/2026-11-14-go-cap-plane/cube-with-cap-plane.obk"
    )
    .replace("\r\n", "\n");
    source.replacen(
        "          offset: 0.5",
        &format!("          offset: 0.5\n          {visibility}"),
        1,
    )
}
fn identities() -> BTreeMap<u64, LegacyStagedFeatureIdentity> {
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
fn candidate_base(candidate: &LegacyPartCandidate) -> DocumentSnapshot {
    let mut base = fixture::selected_sketch_document();
    base.sketches = candidate.sketches.sketches.clone();
    base.parameters = candidate.sketches.parameters.parameters.clone();
    base.work_geometry = Default::default();
    base
}

fn assert_hidden_after_recipe_roundtrip(staged: &DocumentSnapshot) {
    assert!(!staged.work_geometry.get(FeatureId(2)).unwrap().is_visible());
    let recipe = staged.work_geometry.work_geometry_recipe().unwrap();
    let restored =
        crate::tests::harness::oblikovati_model::feature::FeatureSequence::from_work_geometry_recipe(&recipe).unwrap();
    assert!(!restored.get(FeatureId(2)).unwrap().is_visible());
}

#[test]
fn hidden_go_face_plane_is_retained_in_the_staged_recipe() {
    let source = cap_source("visible: false");
    let package = DocumentPackage::decode(source.as_bytes()).unwrap();
    let original = package.clone();
    assert!(
        package
            .prepare_legacy_face_offsets()
            .unwrap_err()
            .to_string()
            .contains("retains visibility")
    );
    let candidate = package
        .prepare_legacy_part_candidate(&GoCubeProfile)
        .unwrap();
    let document = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let base = candidate_base(&candidate);
    let staged = candidate
        .stage_part_program(
            &base.part_eval_snapshot(),
            document,
            &identities(),
            &FakeStageVerifier,
        )
        .unwrap();
    let target = staged.work_geometry.get(FeatureId(1)).unwrap();
    let error = candidate
        .migrate_cap_offset(3, document, target, &FakeCapBinding)
        .unwrap_err();
    assert!(error.to_string().contains("retains visibility"));
    let mut staged_doc = base;
    staged_doc.work_geometry = staged.work_geometry;
    staged_doc.sketches = staged.sketches;
    staged_doc.parameters = staged.parameters;
    assert_hidden_after_recipe_roundtrip(&staged_doc);
    assert_eq!(package, original);
}
#[test]
fn malformed_visibility_does_not_change_the_source() {
    for value in ["null", "not-a-boolean", "123"] {
        let package =
            DocumentPackage::decode(cap_source(&format!("visible: {value}")).as_bytes()).unwrap();
        let before = package.clone();
        assert!(
            package
                .prepare_legacy_part_candidate(&GoCubeProfile)
                .is_err(),
            "{value}"
        );
        assert_eq!(package, before);
    }
}
