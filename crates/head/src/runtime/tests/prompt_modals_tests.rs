// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for live prompt triggers, `OncePerOperation` boundaries, section-view toolbar,
//! sketch-move geometry-first flow, and `active_sketch_doc` transitions (#4307).

use super::super::prompt_preferences::load_from_path;
use super::super::{DesktopRuntime, tests::call_wire, tests::lock_gui_runtime};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_DIMENSION,
    METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{ApplicationPrompt as DK, PromptFrequency as DF};
use oblikovati_gui::{
    GuiAuthoringContext, GuiConstraintDialogKind, GuiSectionManipulationMode, GuiSectionStage,
    GuiSectionViewAction as Sva, GuiSectionViewMode as Svm, GuiShellAction,
    GuiSketchMoveAction as Sma, GuiSketchMoveStage, PartPanelKind,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn make_runtime() -> DesktopRuntime<MemoryDocumentFiles> {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0")
        .unwrap()
        .with_prompt_prefs_path(None)
        .unwrap()
}

fn set_freq(rt: &mut DesktopRuntime<MemoryDocumentFiles>, prompt: DK, frequency: DF) {
    let action = GuiShellAction::SetPromptFrequency { prompt, frequency };
    rt.handle_shell_action(&action);
    assert_eq!(rt.shell().prompt_preferences().frequency(prompt), frequency);
}

fn seed_constrained_line_sketch(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> u64 {
    let _ = call_wire(rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let _ = call_wire(rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [1.0, 0.0]]});
    let line_id = call_wire(rt, METHOD_SKETCH_ADD_ENTITY, line)["entityId"]
        .as_u64()
        .unwrap();
    let horiz = json!({"sketchIndex": 0, "kind": "horizontal", "entities": [line_id]});
    let _ = call_wire(rt, METHOD_SKETCH_ADD_CONSTRAINT, horiz);
    line_id
}

#[test]
fn load_from_path_rejects_stored_suppress_for_session_with_expected_shape() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("options.yaml");
    std::fs::write(&path, "prompts:\n  save_changes: suppress_for_session\n").unwrap();
    let err = load_from_path(&path).unwrap_err();
    assert!(err.contains("SaveChanges"), "{err}");
    assert!(err.contains("SuppressForSession"), "{err}");
    assert!(err.contains("expected a durable frequency"), "{err}");
}

#[test]
fn sketch_move_starts_in_geometry_then_prompts_on_constrained_pick() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    let (p, f) = (DK::RemoveSketchConstraintsOnMove, DF::OncePerOperation);
    set_freq(&mut rt, p, f);
    let stage = |r: &DesktopRuntime<_>| r.build_frame_commands().sketch_move.map(|m| m.stage);
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::Start));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Geometry));
    let _ = rt.record_sketch_viewport_pick([0.5, 0.0]);
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::ChooseBase));
    assert_eq!(
        stage(&rt),
        Some(GuiSketchMoveStage::ConfirmConstraintRemoval)
    );
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::ChooseBase));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Target));
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::Done));
    assert_eq!(stage(&rt), None);
}

#[test]
fn section_view_prompt_edit_existing_and_toolbar_actions_update_session() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    for sv in [
        Sva::RequestMode(Svm::Half),
        Sva::RequestMode(Svm::Quarter),
        Sva::PromptCancel,
        Sva::RequestMode(Svm::Quarter),
        Sva::PromptEditExisting,
        Sva::Flip,
        Sva::SetManipulationMode(GuiSectionManipulationMode::Rotate),
        Sva::SetAngleDeg(30.0),
    ] {
        rt.handle_shell_action(&GuiShellAction::SectionView(sv));
    }
    let session = rt.build_frame_commands().section_view.session.unwrap();
    assert_eq!(session.stage, GuiSectionStage::EditPlane1);
    assert!(session.flipped && (session.angle_deg - 30.0).abs() < 1e-6);
}

#[test]
fn live_wire_duplicate_and_overconstrained_sketch_open_dialogs_and_reset_between_commands() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let id = seed_constrained_line_sketch(&mut rt);
    set_freq(&mut rt, DK::DuplicateSketchConstraint, DF::OncePerOperation);
    let kind = |r: &DesktopRuntime<_>| r.build_frame_commands().constraint_dialog.map(|d| d.kind);
    let dup = json!({"sketchIndex": 0, "kind": "horizontal", "entities": [id]});
    let _ = call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, dup.clone());
    assert_eq!(kind(&rt), Some(GuiConstraintDialogKind::AlreadyExists));
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    let _ = call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, dup);
    assert_eq!(kind(&rt), None);
    for expr in ["10 mm", "20 mm"] {
        let dim =
            json!({"sketchIndex": 0, "kind": "distance", "entities": [id], "expression": expr});
        let _ = call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, dim);
    }
    assert_eq!(kind(&rt), Some(GuiConstraintDialogKind::OverConstrained));
}

#[test]
fn file_save_builtin_guards_sketch_and_part_panel_clears_active_sketch() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    assert!(rt.try_builtin_workspace_command("File.Save").unwrap());
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.close_prompt().map(|p| p.title), Some("Exit environment"));
    rt.open_part_panel(PartPanelKind::Extrude, ToolLaunchMode::Create);
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Part
    );
}

#[test]
fn section_view_once_per_operation_resets_on_replace_existing_and_cancel() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    set_freq(&mut rt, DK::ExistingSectionView, DF::OncePerOperation);
    let prompt_mode =
        |r: &DesktopRuntime<_>| r.build_frame_commands().section_view.existing_prompt_mode;
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::RequestMode(Svm::Half)));
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::RequestMode(Svm::Quarter)));
    assert_eq!(prompt_mode(&rt), Some(Svm::Quarter));
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::PromptReplaceExisting));
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::RequestMode(
        Svm::ThreeQuarter,
    )));
    assert_eq!(prompt_mode(&rt), Some(Svm::ThreeQuarter));
}
