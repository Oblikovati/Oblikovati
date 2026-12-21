// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for guarded application close, prompt modals, persistence, and sketch context.

use super::{DesktopRuntime, author_extruded_part, call_wire, lock_gui_runtime};
use oblikovati_api::wire::{
    CloseDocumentArgs, METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_CREATE, SaveDocumentAsArgs,
};
use oblikovati_gui::{
    DeclarativePromptFrequency as DF, DeclarativePromptKind as DK, DeclarativePromptPreferences,
    GuiAuthoringContext, GuiClosePromptChoice, GuiConstraintDialogKind, GuiSectionViewAction,
    GuiSectionViewMode, GuiShellAction, GuiSketchMoveAction, GuiSketchMoveStage,
};
use oblikovati_viewport::ViewportEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;
use std::path::PathBuf;

fn runtime_with_prefs(
    path: Option<PathBuf>,
) -> Result<DesktopRuntime<MemoryDocumentFiles>, String> {
    let files = MemoryDocumentFiles::default();
    let rt = DesktopRuntime::new(files, "0.170.0")?;
    let rt = rt.with_prompt_prefs_path(path)?;
    Ok(rt)
}

#[test]
fn untouched_new_document_is_not_dirty_and_exits_without_modal_prompt() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "UntouchedPart"}),
    );
    assert!(!rt.has_unsaved_documents());
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(rt.exit_requested());
    assert!(rt.close_prompt().is_none());
}

#[test]
fn dirty_close_opens_save_changes_modal_in_accesskit_and_cancel_keeps_doc_open() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "UnsavedPart", "10 mm");
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let prompt = rt.close_prompt().expect("save-changes modal prompt open");
    assert_eq!(prompt.title, "Save changes");
    assert!(prompt.message.contains("UnsavedPart"));
    let tree = rt.accessibility_tree([1280, 720]);
    let has_dialog = tree
        .nodes
        .iter()
        .any(|(_, n)| n.role() == accesskit::Role::Dialog && n.label() == Some("Save changes"));
    assert!(has_dialog);
    rt.answer_close_prompt(GuiClosePromptChoice::Cancel);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(!rt.exit_requested() && rt.close_prompt().is_none());
    assert_eq!(rt.workspace().documents().len(), 1);
}

#[test]
fn close_prompt_discard_closes_dirty_document_and_exits() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "DiscardPart", "10 mm");
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(rt.close_prompt().is_some());
    rt.answer_close_prompt(GuiClosePromptChoice::Discard);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(rt.workspace().documents().is_empty());
    assert!(rt.exit_requested());
}

#[test]
fn close_prompt_save_persists_path_backed_dirty_document_and_exits() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "SavedPart", "10 mm");
    rt.handle_shell_action(&GuiShellAction::SaveDocumentAs(SaveDocumentAsArgs {
        document: 0,
        new_full_document_name: "/mem/SavedPart.opd".into(),
    }));
    let _ = rt.start_sketch_on_plane("XY").unwrap();
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    assert!(rt.has_unsaved_documents());
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(rt.close_prompt().is_some());
    rt.answer_close_prompt(GuiClosePromptChoice::Save);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(rt.workspace().documents().is_empty());
    assert!(rt.exit_requested());
}

#[test]
fn gui_shell_exit_action_on_dirty_doc_opens_prompt_with_accesskit_text_and_frequency() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "ShellExitPart", "10 mm");
    rt.handle_shell_action(&GuiShellAction::Exit);
    assert!(!rt.exit_requested());
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(rt.close_prompt().is_some());
    let tree = rt.accessibility_tree([1280, 720]);
    let labels: Vec<&str> = tree.nodes.iter().filter_map(|(_, n)| n.label()).collect();
    assert!(labels.iter().any(|l| l.contains("ShellExitPart")));
    assert!(labels.contains(&"Always show this message"));
}

#[test]
fn set_prompt_frequency_persists_across_frames_and_updates_accesskit_label() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "FreqPart", "10 mm");
    let action =
        GuiShellAction::set_declarative_prompt_frequency(DK::SaveChanges, DF::OncePerOperation);
    rt.handle_shell_action(&action);
    rt.handle_shell_action(&GuiShellAction::Exit);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let tree = rt.accessibility_tree([1280, 720]);
    let labels: Vec<&str> = tree.nodes.iter().filter_map(|(_, n)| n.label()).collect();
    assert!(labels.contains(&"Show once per operation"));
}

#[test]
fn prompt_preferences_persist_permanent_suppression_but_not_session_suppression() {
    use super::super::prompt_preferences::{load_from_path, save_to_path};
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("options.yaml");
    let prefs = DeclarativePromptPreferences::default()
        .with(DK::SaveChanges, DF::SuppressPermanently)
        .with(DK::ExitEnvironment, DF::SuppressForSession);
    save_to_path(&path, prefs).expect("save prompt preferences");
    let reloaded = load_from_path(&path).expect("reload prompt preferences");
    assert_eq!(reloaded.save_changes, DF::SuppressPermanently);
    assert_eq!(reloaded.exit_environment, DF::AlwaysShow);
}

#[test]
fn suppress_for_session_does_not_clobber_persisted_permanent_preference() {
    use super::super::prompt_preferences::{load_from_path, persist_prompt_update};
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("options.yaml");
    persist_prompt_update(&path, DK::SaveChanges, DF::SuppressPermanently).unwrap();
    persist_prompt_update(&path, DK::SaveChanges, DF::SuppressForSession).unwrap();
    persist_prompt_update(&path, DK::ExistingSectionView, DF::OncePerOperation).unwrap();
    let reloaded = load_from_path(&path).expect("reload prompt preferences");
    assert_eq!(reloaded.save_changes, DF::SuppressPermanently);
    assert_eq!(reloaded.existing_section_view, DF::OncePerOperation);
}

#[test]
fn memory_runtime_is_hermetic_and_does_not_perform_ambient_disk_io() {
    if std::env::var_os("OBK_TEST_HERMETIC_CHILD").is_some() {
        verify_hermetic_child_runtime();
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let canary = dir.path().join("options.yaml");
    let corrupt = "prompts: [not: valid: yaml\n";
    std::fs::write(&canary, corrupt).unwrap();
    let test_name = "runtime::tests::close_prompt_tests::memory_runtime_is_hermetic_and_does_not_perform_ambient_disk_io";
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .env("OBK_CONFIG_DIR", dir.path())
        .env("OBK_TEST_HERMETIC_CHILD", "1")
        .status()
        .expect("spawn hermetic child");
    assert!(status.success(), "hermetic child failed: {status}");
    assert_eq!(std::fs::read_to_string(&canary).unwrap(), corrupt);
}

fn verify_hermetic_child_runtime() {
    let resolved = super::super::prompt_preferences::resolve_native_persist_path().unwrap();
    assert!(
        resolved.ends_with("options.yaml"),
        "got {}",
        resolved.display()
    );
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    assert!(rt.frame.prompt_prefs_path.is_none());
    assert_eq!(rt.shell().prompt_preferences().save_changes, DF::AlwaysShow);
    let action = GuiShellAction::set_declarative_prompt_frequency(
        DK::OverConstrainedSketch,
        DF::SuppressPermanently,
    );
    rt.handle_shell_action(&action);
    assert_eq!(
        rt.shell().prompt_preferences().over_constrained_sketch,
        DF::SuppressPermanently
    );
}

#[test]
fn failed_prompt_persistence_keeps_in_memory_frequency_unchanged() {
    let _guard = lock_gui_runtime();
    let dir = tempfile::tempdir().expect("tempdir");
    let mut rt = runtime_with_prefs(None).unwrap();
    rt.frame.prompt_prefs_path = Some(dir.path().to_path_buf());
    let action =
        GuiShellAction::set_declarative_prompt_frequency(DK::SaveChanges, DF::SuppressPermanently);
    rt.handle_shell_action(&action);
    assert_eq!(rt.shell().prompt_preferences().save_changes, DF::AlwaysShow);
    assert!(
        rt.status_message()
            .contains(&dir.path().display().to_string()),
        "{}",
        rt.status_message()
    );
}

#[test]
fn save_to_path_rejects_directory_path_and_quotes_offending_path() {
    use super::super::prompt_preferences::save_to_path;
    let dir = tempfile::tempdir().expect("tempdir");
    let err = save_to_path(dir.path(), DeclarativePromptPreferences::default()).unwrap_err();
    assert!(err.contains(&dir.path().display().to_string()), "{err}");
    assert!(err.contains("expected"), "{err}");
}

#[test]
fn explicit_prompt_prefs_path_loads_and_preserves_durable_choices_across_session_suppression() {
    let _guard = lock_gui_runtime();
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("options.yaml");
    let mut rt = runtime_with_prefs(Some(path.clone())).unwrap();
    for frequency in [DF::SuppressPermanently, DF::SuppressForSession] {
        let action = GuiShellAction::set_declarative_prompt_frequency(
            DK::DuplicateSketchConstraint,
            frequency,
        );
        rt.handle_shell_action(&action);
    }
    drop(rt);
    let reloaded = runtime_with_prefs(Some(path)).unwrap();
    let freq = reloaded
        .shell()
        .prompt_preferences()
        .duplicate_sketch_constraint;
    assert_eq!(freq, DF::SuppressPermanently);
}

#[test]
fn corrupt_options_yaml_is_surfaced_not_silently_ignored() {
    use super::super::prompt_preferences::load_from_path;
    let _guard = lock_gui_runtime();
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("options.yaml");
    std::fs::write(&path, "prompts: [not: valid: yaml").unwrap();
    let err = load_from_path(&path).unwrap_err();
    assert!(err.contains(&path.display().to_string()), "{err}");
    let runtime_err = runtime_with_prefs(Some(path.clone()))
        .err()
        .expect("corrupt yaml fails");
    assert!(
        runtime_err.contains(&path.display().to_string()),
        "{runtime_err}"
    );
}

#[test]
fn options_yaml_preserves_other_application_option_groups() {
    use super::super::prompt_preferences::{load_from_path, persist_prompt_update};
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("options.yaml");
    std::fs::write(&path, "ui:\n  iconScale: 1.25\n").unwrap();
    persist_prompt_update(&path, DK::OverConstrainedSketch, DF::SuppressPermanently).unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    assert!(raw.contains("iconScale: 1.25"), "{raw}");
    let reloaded = load_from_path(&path).unwrap();
    assert_eq!(reloaded.over_constrained_sketch, DF::SuppressPermanently);
}

#[test]
fn section_view_and_ui_scale_are_projected_into_desktop_frame_commands() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_prefs(None).unwrap();
    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "M"}),
    );
    assert!(rt.build_frame_commands().ui_scale.is_some());
    let req = |m| GuiShellAction::SectionView(GuiSectionViewAction::RequestMode(m));
    rt.handle_shell_action(&req(GuiSectionViewMode::Half));
    rt.handle_shell_action(&req(GuiSectionViewMode::Quarter));
    let mode = rt.build_frame_commands().section_view.existing_prompt_mode;
    assert_eq!(mode, Some(GuiSectionViewMode::Quarter));
    rt.handle_shell_action(&GuiShellAction::SectionView(
        GuiSectionViewAction::PromptCancel,
    ));
    assert_eq!(
        rt.build_frame_commands().section_view.existing_prompt_mode,
        None
    );
}

#[test]
fn constraint_and_sketch_move_prompt_modals_are_reachable_in_desktop_runtime() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_prefs(None).unwrap();
    rt.open_constraint_dialog(GuiConstraintDialogKind::AlreadyExists);
    assert!(rt.build_frame_commands().constraint_dialog.is_some());
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    assert!(rt.build_frame_commands().constraint_dialog.is_none());
    rt.open_constraint_dialog(GuiConstraintDialogKind::OverConstrained);
    assert!(rt.build_frame_commands().constraint_dialog.is_some());
    rt.request_sketch_move_constraint_removal();
    let mv = rt.build_frame_commands().sketch_move.expect("move prompt");
    assert_eq!(mv.stage, GuiSketchMoveStage::ConfirmConstraintRemoval);
    let ok = GuiShellAction::SketchMove(GuiSketchMoveAction::RespondConstraintRemoval(true));
    rt.handle_shell_action(&ok);
    assert_eq!(
        rt.build_frame_commands().sketch_move.unwrap().stage,
        GuiSketchMoveStage::Target
    );
}

#[test]
fn save_during_active_wire_sketch_opens_exit_environment_prompt() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_prefs(None).unwrap();
    let create = json!({"type": "part", "name": "Sk"});
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, create);
    let _ = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Sketch
    );
    rt.handle_shell_action(&GuiShellAction::Save);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.close_prompt().map(|p| p.title), Some("Exit environment"));
    rt.answer_close_prompt(GuiClosePromptChoice::Cancel);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert!(rt.close_prompt().is_none());
}

#[test]
fn active_sketch_survives_tool_panel_and_escape_until_finish_or_document_close() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_prefs(None).unwrap();
    let create = json!({"type": "part", "name": "Sk2"});
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, create);
    let doc_id = rt.workspace().active_document_id().unwrap().raw();
    let _ = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    rt.open_sketch_panel(
        oblikovati_gui::SketchPanelKind::Line,
        oblikovati_command_core::ToolLaunchMode::Create,
    );
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Sketch
    );
    rt.escape_active_interaction();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Sketch
    );
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Part
    );
    let _ = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let close = CloseDocumentArgs {
        id: doc_id,
        force: true,
    };
    rt.handle_shell_action(&GuiShellAction::CloseDocument(close));
    assert!(rt.frame.active_sketch_doc.is_none());
}
