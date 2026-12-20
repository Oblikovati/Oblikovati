// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for guarded application close, save-changes modal UI, and AccessKit prompt nodes.

use super::{DesktopRuntime, author_extruded_part, call_wire, lock_gui_runtime};
use oblikovati_api::wire::{METHOD_DOCUMENTS_CREATE, SaveDocumentAsArgs};
use oblikovati_gui::{
    DeclarativePromptFrequency as DF, DeclarativePromptKind as DK, DeclarativePromptPreferences,
    GuiAuthoringContext, GuiClosePromptChoice, GuiCommandState, GuiShellAction,
};
use oblikovati_model::application_prompts::{ApplicationPrompt as AP, PromptFrequency as PF};
use oblikovati_viewport::ViewportEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;
use std::path::PathBuf;

const PROMPT_PROJECTION_CASES: [(DK, AP, DF, PF); 6] = [
    (
        DK::SaveChanges,
        AP::SaveChanges,
        DF::OncePerOperation,
        PF::OncePerOperation,
    ),
    (
        DK::ExitEnvironment,
        AP::ExitEnvironment,
        DF::SuppressPermanently,
        PF::SuppressPermanently,
    ),
    (
        DK::ExistingSectionView,
        AP::ExistingSectionView,
        DF::SuppressForSession,
        PF::SuppressForSession,
    ),
    (
        DK::DuplicateSketchConstraint,
        AP::DuplicateSketchConstraint,
        DF::OncePerOperation,
        PF::OncePerOperation,
    ),
    (
        DK::OverConstrainedSketch,
        AP::OverConstrainedSketch,
        DF::SuppressPermanently,
        PF::SuppressPermanently,
    ),
    (
        DK::RemoveSketchConstraintsOnMove,
        AP::RemoveSketchConstraintsOnMove,
        DF::SuppressForSession,
        PF::SuppressForSession,
    ),
];

fn runtime_with_prefs(
    path: Option<PathBuf>,
) -> Result<DesktopRuntime<MemoryDocumentFiles>, String> {
    let files = MemoryDocumentFiles::default();
    let rt = DesktopRuntime::new(files, "0.170.0")?;
    let rt = rt.with_prompt_prefs_path(path)?;
    Ok(rt)
}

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
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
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
    let path = dir.path().join("options.yaml");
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
    let path = dir.path().join("options.yaml");
    persist_prompt_update(&path, K::SaveChanges, F::SuppressPermanently).unwrap();
    persist_prompt_update(&path, K::SaveChanges, F::SuppressForSession).unwrap();
    persist_prompt_update(&path, K::ExistingSectionView, F::OncePerOperation).unwrap();
    let reloaded = load_from_path(&path).expect("reload prompt preferences");
    assert_eq!(reloaded.save_changes, F::SuppressPermanently);
    assert_eq!(reloaded.existing_section_view, F::OncePerOperation);
}

#[test]
fn memory_runtime_is_hermetic_and_does_not_perform_ambient_disk_io() {
    let _guard = lock_gui_runtime();
    let dir = tempfile::tempdir().expect("tempdir");
    let canary = dir.path().join("options.yaml");
    std::fs::write(&canary, "prompts:\n  save_changes: suppress_permanently\n").unwrap();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    assert!(rt.frame.prompt_prefs_path.is_none());
    assert_eq!(rt.shell().prompt_preferences().save_changes, DF::AlwaysShow);
    rt.handle_shell_action(&GuiShellAction::SetPromptFrequency {
        prompt: AP::OverConstrainedSketch,
        frequency: PF::SuppressPermanently,
    });
    let prefs = rt.shell().prompt_preferences();
    assert_eq!(prefs.over_constrained_sketch, DF::SuppressPermanently);
    drop(rt);
    let loaded = runtime_with_prefs(Some(canary)).unwrap();
    assert_eq!(
        loaded.shell().prompt_preferences().save_changes,
        DF::SuppressPermanently
    );
}

#[test]
fn resolve_persist_path_matches_user_config_convention_and_save_errors_quote_path() {
    use super::super::prompt_preferences::{resolve_persist_path_from_roots, save_to_path};
    use std::path::Path;
    let unix = resolve_persist_path_from_roots(None, Some(Path::new("/h")), None, false).unwrap();
    assert_eq!(unix, Path::new("/h/.oblikovati/options.yaml"));
    let win = resolve_persist_path_from_roots(None, None, Some(Path::new("C:/r")), true).unwrap();
    assert_eq!(win, Path::new("C:/r/oblikovati/options.yaml"));
    let dir = tempfile::tempdir().expect("tempdir");
    let err = save_to_path(dir.path(), DeclarativePromptPreferences::default()).unwrap_err();
    assert!(err.contains(&dir.path().display().to_string()), "{err}");
}

#[test]
fn explicit_prompt_prefs_path_loads_and_preserves_durable_choices_across_session_suppression() {
    let _guard = lock_gui_runtime();
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("options.yaml");
    let mut rt = runtime_with_prefs(Some(path.clone())).unwrap();
    for frequency in [PF::SuppressPermanently, PF::SuppressForSession] {
        rt.handle_shell_action(&GuiShellAction::SetPromptFrequency {
            prompt: AP::DuplicateSketchConstraint,
            frequency,
        });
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
fn apply_declarative_prompts_projects_all_six_variants_onto_gui_command_state() {
    use super::super::prompt_preferences::apply_declarative_prompts;
    let mut prefs = DeclarativePromptPreferences::default();
    for (dk, _, df, _) in PROMPT_PROJECTION_CASES {
        prefs = prefs.with(dk, df);
    }
    let mut commands = GuiCommandState::default();
    apply_declarative_prompts(&mut commands, prefs);
    for (_, ap, _, pf) in PROMPT_PROJECTION_CASES {
        assert_eq!(commands.prompts.frequency(ap), pf);
    }
}

#[test]
fn active_sketch_sets_sketch_authoring_context_and_finishes_back_to_part() {
    use oblikovati_command_core::ToolLaunchMode;
    use oblikovati_gui::SketchPanelKind;
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_prefs(None).unwrap();
    let create = json!({"type": "part", "name": "SkPart"});
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, create);
    let ctx = |rt: &DesktopRuntime<MemoryDocumentFiles>| rt.build_frame_commands().authoring;
    assert_eq!(ctx(&rt), GuiAuthoringContext::Part);
    let _ = rt.start_sketch_on_plane("XY").unwrap();
    assert_eq!(ctx(&rt), GuiAuthoringContext::Sketch);
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    assert_eq!(ctx(&rt), GuiAuthoringContext::Part);
    rt.open_sketch_panel(SketchPanelKind::Line, ToolLaunchMode::Create);
    assert_eq!(ctx(&rt), GuiAuthoringContext::Sketch);
    let _ = rt.cancel_sketch_panel();
    assert_eq!(ctx(&rt), GuiAuthoringContext::Part);
}
