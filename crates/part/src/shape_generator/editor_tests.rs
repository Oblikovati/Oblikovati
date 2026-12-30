// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the declarative Shape Generator document editor (#4424).

use super::{COMMAND, MassTargetMode, ShapeGeneratorStudy, StudyConstraint, StudyConstraintKind};
use crate::{PartCodec, PartDocument, PartEvaluationService};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolStepOutcome};
use oblikovati_foundation::DocumentId;

fn open_editor(doc: &mut PartDocument) -> Box<dyn InteractiveTool> {
    let evaluated = PartEvaluationService::new().evaluate(doc).unwrap();
    doc.editor(COMMAND, &evaluated).unwrap()
}

fn text(value: &str) -> PanelValue {
    PanelValue::Text(value.into())
}

fn choice(value: &str) -> PanelValue {
    PanelValue::Choice(value.into())
}

#[test]
fn shape_generator_editor_updates_study_and_round_trips_opd() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Bracket");
    assert!(PartDocument::has_editor(COMMAND));
    let mut tool = open_editor(&mut doc);
    assert_eq!(tool.panel_spec().title, "Shape Generator");
    assert_eq!(tool.panel_spec().sections.len(), 2);

    assert!(matches!(
        tool.on_panel_edit("name", text("Bracket Lightening")),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("target_mode", choice("Target Mass (kg)")),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("target_mass_kg", text("0.125")),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("minimum_member_size_enabled", PanelValue::Toggle(true)),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("minimum_member_size_mm", text("4.5")),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("mesh_resolution_percent", text("75")),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("average_element_size", text("0.08")),
        ToolStepOutcome::Continue { .. }
    ));
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));

    let values = tool.commit_values();
    doc.adopt_editor(COMMAND, &values).unwrap();
    let bytes = PartCodec::save_opd(&doc).unwrap();
    let reopened = PartCodec::load_opd(&bytes).unwrap();
    let study = reopened.shape_generator_study().expect("persisted study");
    assert_eq!(study.name, "Bracket Lightening");
    assert_eq!(study.settings.target_mode, MassTargetMode::TargetMass);
    assert!((study.settings.target_mass_kg - 0.125).abs() < 1e-9);
    assert!(study.settings.minimum_member_size_enabled);
    assert!((study.settings.minimum_member_size_mm - 4.5).abs() < 1e-9);
    assert!((study.settings.mesh_resolution_percent - 75.0).abs() < 1e-9);
    assert!((study.mesh_settings.average_element_size - 0.08).abs() < 1e-9);
}

#[test]
fn shape_generator_editor_preserves_existing_constraints_and_rejects_invalid_inputs() {
    let mut doc = PartDocument::new(DocumentId::new(2).unwrap(), "Arm");
    let mut existing = ShapeGeneratorStudy::default();
    let id = existing.allocate_id();
    existing.constraints.push(StudyConstraint {
        id,
        name: "Fixed:1".into(),
        kind: StudyConstraintKind::Fixed {
            face_ref: "face/1".into(),
            face_center: [0.0, 0.0, 0.0],
            face_normal: [0.0, 0.0, 1.0],
        },
    });
    doc.set_shape_generator_study(Some(existing));

    let mut tool = open_editor(&mut doc);
    assert!(matches!(
        tool.on_panel_edit("target_reduction_percent", text("not-a-number")),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("target_mode", choice("Unknown")),
        ToolStepOutcome::Rejected { .. }
    ));
    assert!(matches!(
        tool.on_panel_edit("unknown_field", text("1")),
        ToolStepOutcome::Rejected { .. }
    ));

    tool.on_panel_edit("minimum_member_size_enabled", PanelValue::Toggle(true));
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));

    tool.on_panel_edit("minimum_member_size_mm", text("3"));
    tool.on_panel_edit("target_reduction_percent", text("55"));
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
    doc.adopt_editor(COMMAND, &tool.commit_values()).unwrap();

    let study = doc.shape_generator_study().expect("updated study");
    assert_eq!(study.constraints.len(), 1);
    assert_eq!(study.constraints[0].name, "Fixed:1");
    assert!((study.settings.target_reduction_percent - 55.0).abs() < 1e-9);
}

#[test]
fn only_the_field_of_the_chosen_mass_target_can_change() {
    let mut doc = PartDocument::new(DocumentId::new(3).unwrap(), "Arm");
    let mut tool = open_editor(&mut doc);
    let disabled = tool.panel_spec().disabled_fields;
    assert!(disabled.contains("target_mass_kg"));
    assert!(!disabled.contains("target_reduction_percent"));

    tool.on_panel_edit("target_mode", choice("Target Mass (kg)"));
    let disabled = tool.panel_spec().disabled_fields;
    assert!(disabled.contains("target_reduction_percent"));
    assert!(!disabled.contains("target_mass_kg"));
}

#[test]
fn a_member_size_of_zero_is_refused_in_its_field_until_it_is_positive() {
    let mut doc = PartDocument::new(DocumentId::new(4).unwrap(), "Arm");
    let mut tool = open_editor(&mut doc);
    assert!(tool.panel_spec().refused_fields.is_empty());

    tool.on_panel_edit("minimum_member_size_enabled", PanelValue::Toggle(true));
    tool.on_panel_edit("minimum_member_size_mm", text("0 mm"));
    let panel = tool.panel_spec();
    assert!(panel.refused_fields.contains("minimum_member_size_mm"));
    assert!(!panel.is_valid());

    tool.on_panel_edit("minimum_member_size_mm", text("2.5 mm"));
    let panel = tool.panel_spec();
    assert!(panel.refused_fields.is_empty() && panel.is_valid());
    doc.adopt_editor(COMMAND, &tool.commit_values()).unwrap();
    let study = doc.shape_generator_study().expect("stored study");
    assert!((study.settings.minimum_member_size_mm - 2.5).abs() < 1e-9);
}
