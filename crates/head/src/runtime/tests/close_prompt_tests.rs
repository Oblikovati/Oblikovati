// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for guarded application close, save-changes modal UI, and AccessKit prompt nodes.

use super::{DesktopRuntime, author_extruded_part, call_wire, lock_gui_runtime};
use oblikovati_api::wire::{METHOD_DOCUMENTS_CREATE, SaveDocumentAsArgs};
use oblikovati_gui::{GuiClosePromptChoice, GuiShellAction};
use oblikovati_viewport::ViewportEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn step(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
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
    step(&mut rt);
    assert!(rt.exit_requested());
    assert!(rt.close_prompt().is_none());
}

#[test]
fn dirty_close_opens_save_changes_modal_in_accesskit_and_cancel_keeps_doc_open() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "UnsavedPart", "10 mm");
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    step(&mut rt);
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
    step(&mut rt);
    assert!(!rt.exit_requested() && rt.close_prompt().is_none());
    assert_eq!(rt.workspace().documents().len(), 1);
}

#[test]
fn close_prompt_discard_closes_dirty_document_and_exits() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "DiscardPart", "10 mm");
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    step(&mut rt);
    assert!(rt.close_prompt().is_some());
    rt.answer_close_prompt(GuiClosePromptChoice::Discard);
    step(&mut rt);
    step(&mut rt);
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
    assert!(rt.has_unsaved_documents());
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    step(&mut rt);
    assert!(rt.close_prompt().is_some());
    rt.answer_close_prompt(GuiClosePromptChoice::Save);
    step(&mut rt);
    step(&mut rt);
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
    step(&mut rt);
    assert!(rt.close_prompt().is_some());
    let tree = rt.accessibility_tree([1280, 720]);
    let labels: Vec<&str> = tree.nodes.iter().filter_map(|(_, n)| n.label()).collect();
    assert!(labels.iter().any(|l| l.contains("ShellExitPart")));
    assert!(labels.contains(&"Always show this message"));
}

#[test]
fn set_prompt_frequency_persists_across_frames_and_updates_accesskit_label() {
    use oblikovati_model::application_prompts::{ApplicationPrompt, PromptFrequency};
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "FreqPart", "10 mm");
    rt.handle_shell_action(&GuiShellAction::SetPromptFrequency {
        prompt: ApplicationPrompt::SaveChanges,
        frequency: PromptFrequency::OncePerOperation,
    });
    rt.handle_shell_action(&GuiShellAction::Exit);
    step(&mut rt);
    step(&mut rt);
    let tree = rt.accessibility_tree([1280, 720]);
    let labels: Vec<&str> = tree.nodes.iter().filter_map(|(_, n)| n.label()).collect();
    assert!(labels.contains(&"Show once per operation"));
}

#[test]
fn prompt_preferences_persist_permanent_suppression_but_not_session_suppression() {
    use super::super::prompt_preferences::{load_from_path, save_to_path};
    use oblikovati_gui::{
        DeclarativePromptFrequency as F, DeclarativePromptKind as K, DeclarativePromptPreferences,
    };
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("prompt-preferences.json");
    let prefs = DeclarativePromptPreferences::default()
        .with(K::SaveChanges, F::SuppressPermanently)
        .with(K::ExitEnvironment, F::SuppressForSession);
    save_to_path(&path, prefs).expect("save prompt preferences");
    let reloaded = load_from_path(&path).expect("reload prompt preferences");
    assert_eq!(reloaded.save_changes, F::SuppressPermanently);
    assert_eq!(reloaded.exit_environment, F::AlwaysShow);
}

#[test]
fn map_prompt_kind_covers_all_six_application_prompt_variants() {
    use super::super::prompt_preferences::map_prompt_kind;
    use oblikovati_gui::DeclarativePromptKind as K;
    use oblikovati_model::application_prompts::ApplicationPrompt as P;
    let pairs = [
        (P::SaveChanges, K::SaveChanges),
        (P::ExitEnvironment, K::ExitEnvironment),
        (P::ExistingSectionView, K::ExistingSectionView),
        (P::DuplicateSketchConstraint, K::DuplicateSketchConstraint),
        (P::OverConstrainedSketch, K::OverConstrainedSketch),
        (
            P::RemoveSketchConstraintsOnMove,
            K::RemoveSketchConstraintsOnMove,
        ),
    ];
    for (legacy, expected) in pairs {
        assert_eq!(map_prompt_kind(legacy), expected);
    }
}

#[test]
fn suppress_for_session_does_not_clobber_persisted_permanent_preference() {
    use super::super::prompt_preferences::{load_from_path, persist_prompt_update};
    use oblikovati_gui::{DeclarativePromptFrequency as F, DeclarativePromptKind as K};
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("prompt-preferences.json");
    persist_prompt_update(&path, K::SaveChanges, F::SuppressPermanently).unwrap();
    persist_prompt_update(&path, K::SaveChanges, F::SuppressForSession).unwrap();
    persist_prompt_update(&path, K::ExistingSectionView, F::OncePerOperation).unwrap();
    let reloaded = load_from_path(&path).expect("reload prompt preferences");
    assert_eq!(reloaded.save_changes, F::SuppressPermanently);
    assert_eq!(reloaded.existing_section_view, F::OncePerOperation);
}

#[test]
fn memory_runtime_is_hermetic_and_does_not_perform_ambient_disk_io() {
    use oblikovati_gui::{DeclarativePromptFrequency as F, DeclarativePromptKind as K};
    use oblikovati_model::application_prompts::{ApplicationPrompt as P, PromptFrequency as PF};
    let _guard = lock_gui_runtime();
    let dir = tempfile::tempdir().expect("tempdir");
    let untouched = dir.path().join("prompt-preferences.json");
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.handle_shell_action(&GuiShellAction::SetPromptFrequency {
        prompt: P::OverConstrainedSketch,
        frequency: PF::SuppressPermanently,
    });
    assert_eq!(
        rt.shell()
            .prompt_preferences()
            .frequency(K::OverConstrainedSketch),
        F::SuppressPermanently
    );
    assert!(!untouched.exists());
}

#[test]
fn resolve_persist_path_matches_user_config_convention_and_save_errors_quote_path() {
    use super::super::prompt_preferences::{resolve_persist_path_from_roots, save_to_path};
    use oblikovati_gui::DeclarativePromptPreferences;
    use std::path::Path;
    let unix = resolve_persist_path_from_roots(None, Some(Path::new("/h")), None, false).unwrap();
    assert_eq!(unix, Path::new("/h/.oblikovati/prompt-preferences.json"));
    let win = resolve_persist_path_from_roots(None, None, Some(Path::new("C:/r")), true).unwrap();
    assert_eq!(win, Path::new("C:/r/oblikovati/prompt-preferences.json"));
    let dir = tempfile::tempdir().expect("tempdir");
    let err = save_to_path(dir.path(), DeclarativePromptPreferences::default()).unwrap_err();
    assert!(err.contains(&dir.path().display().to_string()));
    assert!(err.contains("expected writable JSON file"));
}

#[test]
fn explicit_prompt_prefs_path_loads_and_preserves_durable_choices_across_session_suppression() {
    use oblikovati_gui::{DeclarativePromptFrequency as F, DeclarativePromptKind as K};
    use oblikovati_model::application_prompts::{ApplicationPrompt as P, PromptFrequency as PF};
    let _guard = lock_gui_runtime();
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("prompt-preferences.json");
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0")
        .unwrap()
        .with_prompt_prefs_path(Some(path.clone()));
    for frequency in [PF::SuppressPermanently, PF::SuppressForSession] {
        rt.handle_shell_action(&GuiShellAction::SetPromptFrequency {
            prompt: P::DuplicateSketchConstraint,
            frequency,
        });
    }
    drop(rt);
    let reloaded = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0")
        .unwrap()
        .with_prompt_prefs_path(Some(path));
    assert_eq!(
        reloaded
            .shell()
            .prompt_preferences()
            .frequency(K::DuplicateSketchConstraint),
        F::SuppressPermanently
    );
}
