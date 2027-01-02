// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the `Freeform.AlignForm` declarative panel and cage alignment (#4424).

use super::COMMAND;
use crate::{
    PartDocument, PartEvaluationService,
    feature::{
        freeform::{FreeformBoxSpec, FreeformDefinition, FreeformPrimitive, FreeformRecipe},
        part::PartFeatureDefinition,
    },
};
use oblikovati_command_core::{PanelValue, ToolStepOutcome};
use oblikovati_foundation::DocumentId;

fn part_with_freeform_box() -> PartDocument {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "AlignTest");
    let box_spec = FreeformBoxSpec {
        center_cm: [2.0, 0.0],
        ..FreeformBoxSpec::default()
    };
    let recipe = FreeformRecipe {
        version: crate::feature::freeform::FORM_VERSION,
        finished: false,
        primitives: vec![FreeformPrimitive::Box(box_spec)],
        thickens: Vec::new(),
    };
    let def = FreeformDefinition::from_recipe(recipe).unwrap();
    doc.append_feature("Freeform1", PartFeatureDefinition::Freeform(Box::new(def)))
        .unwrap();
    doc
}

#[test]
fn align_form_panel_blocks_ok_until_geometry_and_target_plane_selected() {
    assert!(PartDocument::has_editor(COMMAND));
    let mut doc = part_with_freeform_box();
    let eval = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    let mut tool = doc.editor(COMMAND, &eval).unwrap();
    let initial = tool.panel_spec();
    assert_eq!(initial.title, "Align Form");
    assert_eq!(initial.diagnostics.len(), 2);
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));

    tool.on_panel_edit(
        "geometry",
        PanelValue::Selection(vec!["freeform/0/vertex/0".into()]),
    );
    assert_eq!(tool.panel_spec().diagnostics.len(), 1);
    tool.on_panel_edit(
        "target_plane",
        PanelValue::Selection(vec!["origin/plane/yz".into()]),
    );
    assert!(tool.panel_spec().diagnostics.is_empty());
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
}

#[test]
fn align_form_commit_translates_freeform_cage_onto_target_plane() {
    let mut doc = part_with_freeform_box();
    let eval = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    let mut tool = doc.editor(COMMAND, &eval).unwrap();
    tool.on_panel_edit("mode", PanelValue::Choice("Vertex".into()));
    tool.on_panel_edit(
        "geometry",
        PanelValue::Selection(vec!["freeform/0/vertex/0".into()]),
    );
    tool.on_panel_edit(
        "target_plane",
        PanelValue::Selection(vec!["origin/plane/yz".into()]),
    );
    tool.on_panel_edit("flip", PanelValue::Toggle(false));
    doc.adopt_editor(COMMAND, &tool.commit_values()).unwrap();

    let feature_id = doc.features().features()[0].id().0;
    let edits = doc.freeform_cage(feature_id).expect("cage edits persisted");
    assert!(!edits.vertex_offsets.is_empty());
    let first_dx = edits.vertex_offsets[&0][0];
    assert!(
        first_dx.abs() > 1e-6,
        "expected non-zero X shift onto YZ plane"
    );
}

#[test]
fn align_form_refuses_part_without_freeform_body() {
    let mut doc = PartDocument::new(DocumentId::new(2).unwrap(), "Empty");
    let eval = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    let mut tool = doc.editor(COMMAND, &eval).unwrap();
    tool.on_panel_edit(
        "geometry",
        PanelValue::Selection(vec!["freeform/0/vertex/0".into()]),
    );
    tool.on_panel_edit(
        "target_plane",
        PanelValue::Selection(vec!["origin/plane/xz".into()]),
    );
    let err = doc
        .adopt_editor(COMMAND, &tool.commit_values())
        .unwrap_err();
    assert!(err.to_string().contains("freeform"), "{err}");
}

#[test]
fn align_form_resolves_custom_work_plane_and_work_point_anchor() {
    use crate::{
        feature::{
            work_geometry::DatumLength,
            work_point::{WorkPointConstruction, WorkPointDefinition},
        },
        sketch::SketchPlane,
    };

    let mut doc = part_with_freeform_box();
    let plane = SketchPlane::from_directions(
        [0.0, 0.0, 5.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    let wp_id = doc
        .append_feature("OffsetZ5", PartFeatureDefinition::work_plane_fixed(plane))
        .unwrap();
    let pt = WorkPointDefinition::new(WorkPointConstruction::Grounded([
        DatumLength::Constant(1.0),
        DatumLength::Constant(2.0),
        DatumLength::Constant(1.5),
    ]))
    .unwrap();
    let pt_id = doc
        .append_feature("AnchorPt", PartFeatureDefinition::WorkPoint(Box::new(pt)))
        .unwrap();

    let eval = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    let mut tool = doc.editor(COMMAND, &eval).unwrap();
    tool.on_panel_edit("mode", PanelValue::Choice("Vertex".into()));
    tool.on_panel_edit(
        "geometry",
        PanelValue::Selection(vec![format!("point/{}", pt_id.0)]),
    );
    tool.on_panel_edit(
        "target_plane",
        PanelValue::Selection(vec![format!("plane/{}", wp_id.0)]),
    );
    doc.adopt_editor(COMMAND, &tool.commit_values()).unwrap();

    let feature_id = doc.features().features()[0].id().0;
    let edits = doc.freeform_cage(feature_id).expect("cage edits persisted");
    let dz = edits.vertex_offsets[&0][2];
    assert!(
        (dz - 3.5).abs() < 1e-6,
        "expected anchor z=1.5 shifted onto work plane z=5.0 (dz=3.5), got {dz}"
    );
}

#[test]
fn align_form_resolves_face_pick_and_refuses_unresolvable_pick() {
    let mut doc = part_with_freeform_box();
    let eval = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    let mut tool = doc.editor(COMMAND, &eval).unwrap();
    tool.on_panel_edit("mode", PanelValue::Choice("Vertex".into()));
    tool.on_panel_edit(
        "geometry",
        PanelValue::Selection(vec!["freeform/0/face/0".into()]),
    );
    tool.on_panel_edit(
        "target_plane",
        PanelValue::Selection(vec!["origin/plane/yz".into()]),
    );
    doc.adopt_editor(COMMAND, &tool.commit_values()).unwrap();

    let mut bad_tool = doc.editor(COMMAND, &eval).unwrap();
    bad_tool.on_panel_edit("mode", PanelValue::Choice("Vertex".into()));
    bad_tool.on_panel_edit(
        "geometry",
        PanelValue::Selection(vec!["viewport/unknown-entity".into()]),
    );
    bad_tool.on_panel_edit(
        "target_plane",
        PanelValue::Selection(vec!["origin/plane/yz".into()]),
    );
    let err = doc
        .adopt_editor(COMMAND, &bad_tool.commit_values())
        .unwrap_err();
    assert!(err.to_string().contains("geometry"), "{err}");
}

#[test]
fn align_form_matches_freeform_by_one_based_feature_id_before_positional_fallback() {
    let mut doc = part_with_freeform_box();
    let second_box = FreeformBoxSpec {
        center_cm: [6.0, 0.0],
        ..FreeformBoxSpec::default()
    };
    let second_recipe = FreeformRecipe {
        version: crate::feature::freeform::FORM_VERSION,
        finished: false,
        primitives: vec![FreeformPrimitive::Box(second_box)],
        thickens: Vec::new(),
    };
    let second_def = FreeformDefinition::from_recipe(second_recipe).unwrap();
    let second_id = doc
        .append_feature(
            "Freeform2",
            PartFeatureDefinition::Freeform(Box::new(second_def)),
        )
        .unwrap();
    let first_id = doc.features().features()[0].id();
    assert_ne!(first_id, second_id);

    let eval = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    let mut tool = doc.editor(COMMAND, &eval).unwrap();
    tool.on_panel_edit("mode", PanelValue::Choice("Vertex".into()));
    tool.on_panel_edit(
        "geometry",
        PanelValue::Selection(vec![format!("freeform/{}/vertex/0", first_id.0)]),
    );
    tool.on_panel_edit(
        "target_plane",
        PanelValue::Selection(vec!["origin/plane/yz".into()]),
    );
    doc.adopt_editor(COMMAND, &tool.commit_values()).unwrap();

    assert!(
        doc.freeform_cage(first_id.0).is_some(),
        "expected first freeform (FeatureId {}) to receive cage edits",
        first_id.0
    );
    assert!(
        doc.freeform_cage(second_id.0).is_none(),
        "expected second freeform (FeatureId {}) to remain untouched",
        second_id.0
    );

    let eval2 = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    let mut tool2 = doc.editor(COMMAND, &eval2).unwrap();
    tool2.on_panel_edit("mode", PanelValue::Choice("Vertex".into()));
    tool2.on_panel_edit(
        "geometry",
        PanelValue::Selection(vec![format!("freeform/{}/vertex/0", second_id.0)]),
    );
    tool2.on_panel_edit(
        "target_plane",
        PanelValue::Selection(vec!["origin/plane/yz".into()]),
    );
    doc.adopt_editor(COMMAND, &tool2.commit_values()).unwrap();

    assert!(
        doc.freeform_cage(second_id.0).is_some(),
        "expected second freeform (FeatureId {}) to receive cage edits",
        second_id.0
    );
}
