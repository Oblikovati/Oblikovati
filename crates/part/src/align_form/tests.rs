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
        version: 1,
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
