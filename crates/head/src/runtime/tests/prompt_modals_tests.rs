// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Round 17 prompt modal reachability, `OncePerOperation` suppression,
//! `PromptEditExisting` vs `PromptCancel`, and `suppress_for_session` load rejection (#4307).

use super::super::prompt_preferences::load_from_path;
use super::super::{DesktopRuntime, tests::lock_gui_runtime};
use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use oblikovati_gui::{
    DeclarativePromptFrequency as DF, DeclarativePromptKind as DK, GuiConstraintDialogKind,
    GuiSectionStage, GuiSectionViewAction, GuiSectionViewMode, GuiShellAction, GuiSketchMoveAction,
    GuiSketchMoveStage,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn make_runtime() -> DesktopRuntime<MemoryDocumentFiles> {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0")
        .unwrap()
        .with_prompt_prefs_path(None)
        .unwrap()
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
fn sketch_move_start_opens_constraint_removal_modal_and_respects_once_per_operation() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    rt.handle_shell_action(&GuiShellAction::set_declarative_prompt_frequency(
        DK::RemoveSketchConstraintsOnMove,
        DF::OncePerOperation,
    ));
    let start = GuiShellAction::SketchMove(GuiSketchMoveAction::Start);
    rt.handle_shell_action(&start);
    assert_eq!(
        rt.build_frame_commands().sketch_move.unwrap().stage,
        GuiSketchMoveStage::ConfirmConstraintRemoval
    );
    rt.handle_shell_action(&start);
    assert_eq!(
        rt.build_frame_commands().sketch_move.unwrap().stage,
        GuiSketchMoveStage::Target
    );
    rt.handle_shell_action(&GuiShellAction::SketchMove(GuiSketchMoveAction::Done));
    rt.handle_shell_action(&start);
    assert_eq!(
        rt.build_frame_commands().sketch_move.unwrap().stage,
        GuiSketchMoveStage::ConfirmConstraintRemoval
    );
}

#[test]
fn section_view_prompt_edit_existing_opens_session_while_prompt_cancel_does_not() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let req_bytes = serde_json::to_vec(&json!({"type": "part", "name": "Sec"})).unwrap();
    let mut no_cap = || Err("no cap".to_owned());
    let _ = rt
        .dispatch_wire(METHOD_DOCUMENTS_CREATE, &req_bytes, &mut no_cap)
        .unwrap();
    let req = |m| GuiShellAction::SectionView(GuiSectionViewAction::RequestMode(m));
    rt.handle_shell_action(&req(GuiSectionViewMode::Half));
    rt.handle_shell_action(&req(GuiSectionViewMode::Quarter));
    rt.handle_shell_action(&GuiShellAction::SectionView(
        GuiSectionViewAction::PromptCancel,
    ));
    assert!(rt.build_frame_commands().section_view.session.is_none());
    rt.handle_shell_action(&req(GuiSectionViewMode::Quarter));
    rt.handle_shell_action(&GuiShellAction::SectionView(
        GuiSectionViewAction::PromptEditExisting,
    ));
    let session = rt
        .build_frame_commands()
        .section_view
        .session
        .expect("PromptEditExisting must open section editing session");
    assert_eq!(session.mode, GuiSectionViewMode::Half);
    assert_eq!(session.stage, GuiSectionStage::EditPlane1);
}

#[test]
fn constraint_error_opens_dialog_and_once_per_operation_suppresses_repeat() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    rt.handle_shell_action(&GuiShellAction::set_declarative_prompt_frequency(
        DK::DuplicateSketchConstraint,
        DF::OncePerOperation,
    ));
    rt.on_panel_commit_err("constraint already exists on selected entities".into());
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::AlreadyExists)
    );
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    rt.on_panel_commit_err("constraint already exists on selected entities".into());
    assert!(rt.build_frame_commands().constraint_dialog.is_none());
    rt.on_panel_commit_err("adding this constraint would over-constrain the sketch".into());
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::OverConstrained)
    );
}
