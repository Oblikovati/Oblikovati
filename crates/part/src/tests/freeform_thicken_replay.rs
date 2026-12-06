// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite replay tests for Part Freeform Thicken (#3918).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    feature::{
        freeform::{
            DEFAULT_THICKEN_THICKNESS_CM, FreeformDefinition, FreeformPlaneSpec,
            FreeformThickenDirection, FreeformThickenOp, FreeformThickenType,
        },
        part::PartFeatureDefinition,
        work_axis::WorkAxisReference,
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
};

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

#[test]
fn freeform_thicken_converts_plane_surface_into_certified_solid_on_finish() {
    let doc: DocumentGuid = DOC.parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();
    let plane_def = FreeformDefinition::from_plane(FreeformPlaneSpec::default(), false).unwrap();
    let op = FreeformThickenOp {
        body_index: 0,
        thicken_type: FreeformThickenType::Sharp,
        thickness_cm: DEFAULT_THICKEN_THICKNESS_CM,
        direction: FreeformThickenDirection::Axis(WorkAxisReference::OriginX),
        reverse: true,
    };
    let thickened_unfinished = plane_def.with_appended_thicken(op).unwrap();
    let tok = history.begin("Create Form1").unwrap();
    let form_id = history
        .edit(&tok, |snapshot, ids| {
            snapshot.create_freeform("Form1", thickened_unfinished.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    // Unfinished Form publishes no B-rep body yet.
    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let eval_unfinished = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    assert!(eval_unfinished.body(form_id).is_none());

    // Finish Freeform converts thickened plane into a certified closed solid body (v86/v96).
    let finished = thickened_unfinished.with_finished(true);
    let recipe = PartFeatureDefinition::Freeform(Box::new(finished.clone())).recipe();
    assert_eq!(recipe.version, 86);
    assert_eq!(
        PartFeatureDefinition::from_recipe(recipe).unwrap(),
        PartFeatureDefinition::Freeform(Box::new(finished.clone()))
    );

    let tok2 = history.begin("Finish Freeform").unwrap();
    history
        .edit(&tok2, |snapshot, _| {
            snapshot.edit_freeform(form_id, finished)
        })
        .unwrap();
    history.commit(&tok2, false).unwrap();

    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(resolution()));
    let eval_finished = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let solid = eval_finished.body(form_id).unwrap_or_else(|| {
        panic!(
            "expected thickened solid body after Finish Freeform, health={:?}",
            eval_finished.health()
        )
    });
    assert!(
        !solid.is_surface(),
        "expected Freeform Thicken to produce a solid body, not a surface body"
    );
    let key = solid.body_reference_key(&history, doc).unwrap();
    assert!(!key.is_empty(), "expected non-empty solid body key");
}
