// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for live prompt triggers, `OncePerOperation` boundaries, section-view toolbar,
//! sketch-move geometry-first flow, and `active_sketch_doc` transitions (#4307).

use super::super::prompt_preferences::load_from_path;
use super::super::{DesktopRuntime, tests::call_wire, tests::lock_gui_runtime};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_DIMENSION,
    METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CONSTRAINT_STATUS, METHOD_SKETCH_CREATE,
    METHOD_SKETCH_ENTITIES, METHOD_SKETCH_LIST,
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{ApplicationPrompt as DK, PromptFrequency as DF};
use oblikovati_gui::{
    GuiAuthoringContext, GuiClosePromptChoice, GuiConstraintDialogKind, GuiDimensionAction,
    GuiSectionManipulationMode, GuiSectionViewAction as Sva, GuiSectionViewMode as Svm,
    GuiShellAction, GuiSketchConstraint, GuiSketchMoveAction as Sma, GuiSketchMoveStage,
    PartPanelKind,
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};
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
    let actual = rt.frame.prompt_preferences.frequency(prompt);
    assert_eq!(actual, frequency);
}

fn seed_constrained_line_sketch(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> u64 {
    let _ = call_wire(rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let _ = call_wire(rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [0.1, 0.0]]});
    let line_id = call_wire(rt, METHOD_SKETCH_ADD_ENTITY, line)["entityId"]
        .as_u64()
        .unwrap();
    let horiz = json!({"sketchIndex": 0, "kind": "horizontal", "entities": [line_id]});
    let _ = call_wire(rt, METHOD_SKETCH_ADD_CONSTRAINT, horiz);
    line_id
}

/// Fix the first `count` ends of the line of the sketch.
fn fix_line_ends(rt: &mut DesktopRuntime<MemoryDocumentFiles>, count: usize) {
    let listed = call_wire(rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 0}));
    let rows = listed["entities"].as_array().unwrap().clone();
    let points = rows.iter().filter(|row| row["kind"] == "point");
    let ends = points.filter_map(|row| row["id"].as_u64().filter(|&id| id != 1));
    for end in ends.take(count) {
        let fix = json!({"sketchIndex": 0, "kind": "fix", "entities": [end]});
        let _ = call_wire(rt, METHOD_SKETCH_ADD_CONSTRAINT, fix);
    }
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

/// A file of an earlier version does not have the later prompts.
#[test]
fn a_file_without_the_later_prompts_opens_with_their_defaults() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("options.yaml");
    std::fs::write(
        &path,
        "prompts:\n  exit_environment: suppress_permanently\n",
    )
    .unwrap();
    let read = load_from_path(&path).expect("an old file");
    assert_eq!(read.exit_environment, DF::SuppressPermanently);
    assert_eq!(read.frequency(DK::UpdateCenterOfGravity), DF::AlwaysShow);
}

#[test]
fn sketch_move_hit_tests_transitions_base_and_preserves_once_on_cancel() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    // A horizontal line can move in all directions; only the fixed end needs the question.
    fix_line_ends(&mut rt, 1);
    set_freq(
        &mut rt,
        DK::RemoveSketchConstraintsOnMove,
        DF::OncePerOperation,
    );
    let stage = |r: &DesktopRuntime<_>| r.build_frame_commands().sketch_move.map(|m| m.stage);
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::Start));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Geometry));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::ChooseBase));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Base));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(
        stage(&rt),
        Some(GuiSketchMoveStage::ConfirmConstraintRemoval)
    );
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::RespondConstraintRemoval(
        false,
    )));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Target));
    rt.give_sketch_point([0.05, 0.2], 0.02);
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::ConstrainedRejection));
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::CancelRejection));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::ChooseBase));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(
        stage(&rt),
        Some(GuiSketchMoveStage::ConfirmConstraintRemoval)
    );
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::RespondConstraintRemoval(
        true,
    )));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Target));
}

#[test]
fn sketch_move_single_select_status_zero_displacement_and_constrained_rejection() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    fix_line_ends(&mut rt, 2);
    let stage = |r: &DesktopRuntime<_>| r.build_frame_commands().sketch_move.map(|m| m.stage);

    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::Start));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Geometry));

    // Optimize for Single Selection is on by default: picking one entity advances to Base.
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Base));
    assert_eq!(rt.status_message, "Select base point");

    // Zero displacement transitions to ZeroDisplacement and CancelRejection returns to Geometry.
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::SetCopy(true)));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Target));
    assert_eq!(rt.status_message, "Select endpoint for Move");
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::ZeroDisplacement));
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::CancelRejection));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Geometry));
    assert_eq!(rt.status_message, "Select sketch geometry to move");

    // Never geometric policy on a constrained line transitions to ConstrainedRejection.
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::SetCopy(false)));
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::SetGeomPolicy(
        oblikovati_gui::GuiSketchMoveGeomPolicy::Never,
    )));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Base));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Target));
    rt.give_sketch_point([0.05, 0.5], 0.02);
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::ConstrainedRejection));
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::CancelRejection));
    assert_eq!(stage(&rt), Some(GuiSketchMoveStage::Geometry));
}

#[test]
fn sketch_move_with_the_copy_option_keeps_the_picked_line_and_adds_one() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    let sketch = call_wire(&mut rt, METHOD_SKETCH_LIST, json!({}))["sketches"][0]["index"].clone();
    let lines = |rt: &mut _| {
        let listed = call_wire(rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": sketch}));
        let mut rows = listed["entities"].as_array().unwrap().clone();
        rows.retain(|row| row["kind"] == "line");
        rows.into_iter()
            .map(|row| row["points"].clone())
            .collect::<Vec<_>>()
    };
    let before = lines(&mut rt);
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::Start));
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::SetCopy(true)));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    rt.handle_shell_action(&GuiShellAction::SketchMove(Sma::ChooseBase));
    rt.give_sketch_point([0.0, 0.0], 0.02);
    rt.give_sketch_point([0.0, 2.0], 0.02);
    let after = lines(&mut rt);
    assert_eq!(after[..before.len()], before);
    let moved = |axis: usize| after[before.len()][0][axis].as_f64().unwrap();
    let start = |axis: usize| before[0][0][axis].as_f64().unwrap();
    assert!((moved(0) - start(0)).abs() < 1.0e-9);
    assert!((moved(1) - start(1) - 2.0).abs() < 1.0e-9);
}

#[test]
fn section_view_initializes_session_preserves_planes_and_accepts_into_design_view() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::RequestMode(Svm::Quarter)));
    assert!(rt.build_frame_commands().section_view.session.is_some());
    for sv in [
        Sva::SetOffsetMm(12.0),
        Sva::NextPlane,
        Sva::SetOffsetMm(-5.0),
        Sva::SetManipulationMode(GuiSectionManipulationMode::Rotate),
        Sva::SetAngleDeg(30.0),
        Sva::SelectPlane(0),
    ] {
        rt.handle_shell_action(&GuiShellAction::SectionView(sv));
    }
    let s0 = rt.build_frame_commands().section_view.session.unwrap();
    assert!((s0.offset_mm - 12.0).abs() < 1e-6 && s0.angle_deg.abs() < 1e-6);
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::Accept));
    let (mode, planes) = rt.workspace().active_part_section_view().unwrap();
    assert_eq!(mode, "quarter");
    assert_eq!(planes.len(), 2);
}

#[test]
fn a_refused_constraint_or_dimension_shows_its_notice_and_changes_nothing() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let id = seed_constrained_line_sketch(&mut rt);
    let before = call_wire(
        &mut rt,
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({"sketchIndex": 0}),
    );
    rt.handle_shell_action(&GuiShellAction::ConstrainSketch(
        oblikovati_gui::GuiSketchConstraint::Horizontal,
    ));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::AlreadyExists)
    );
    let after = call_wire(
        &mut rt,
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(before["equations"], after["equations"]);
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    for expr in ["10 mm", "20 mm"] {
        let dim =
            json!({"sketchIndex": 0, "kind": "distance", "entities": [id], "expression": expr});
        let body = dim.to_string();
        let reply = rt.dispatch_wire(METHOD_SKETCH_ADD_DIMENSION, body.as_bytes(), &mut || {
            Err("no picture".into())
        });
        assert_eq!(reply.is_ok(), expr == "10 mm", "{reply:?}");
    }
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::OverConstrained)
    );
}

#[test]
fn gui_constrain_sketch_and_dimension_reset_once_per_operation_and_open_modals() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    set_freq(&mut rt, DK::DuplicateSketchConstraint, DF::OncePerOperation);
    rt.handle_shell_action(&GuiShellAction::ConstrainSketch(
        GuiSketchConstraint::Horizontal,
    ));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::AlreadyExists)
    );
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    rt.handle_shell_action(&GuiShellAction::ConstrainSketch(
        GuiSketchConstraint::Horizontal,
    ));
    rt.give_sketch_point([0.05, 0.0], 0.02);
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::AlreadyExists)
    );
    rt.handle_shell_action(&GuiShellAction::Dimension(GuiDimensionAction::Start));
    let tool = rt.workspace().repl().active_tool().unwrap();
    assert_eq!(tool.command_id(), "Sketch.Dimension");
}

#[test]
fn file_save_opens_save_as_on_unsaved_doc_and_part_panel_cancel_keeps_sketch() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    set_freq(&mut rt, DK::ExitEnvironment, DF::OncePerOperation);
    assert!(rt.try_builtin_workspace_command("File.Save").unwrap());
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.close_prompt().map(|p| p.title), Some("Exit environment"));
    rt.answer_close_prompt(GuiClosePromptChoice::Cancel);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    rt.open_part_panel(PartPanelKind::Extrude, ToolLaunchMode::Create);
    let _ = rt.cancel_part_panel();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Sketch
    );
    set_freq(&mut rt, DK::ExitEnvironment, DF::SuppressForSession);
    assert!(rt.try_builtin_workspace_command("File.Save").unwrap());
    assert!(rt.status_message().contains("Save As"));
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
    assert!(rt.build_frame_commands().section_view.session.is_some());
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::RequestMode(
        Svm::ThreeQuarter,
    )));
    assert_eq!(prompt_mode(&rt), Some(Svm::ThreeQuarter));
}

/// A single facet has a cut line but no closed border (#4400).
#[test]
fn a_section_cut_without_a_cap_tells_the_user_one_time() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::RequestMode(Svm::Half)));
    rt.handle_shell_action(&GuiShellAction::SectionView(Sva::Accept));
    let (_, planes) = rt.workspace().active_part_section_view().unwrap();
    let [origin, normal, u_axis] = planes[0];
    let at = |n: f64, u: f64| [0, 1, 2].map(|k| (origin[k] + n * normal[k] + u * u_axis[k]) as f32);
    let facet = ViewportTriangle {
        positions: [at(-1.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)],
        normals: None,
        color: [0.5; 4],
        face_index: None,
    };
    let scene = ViewportScene {
        background: [0.0; 3],
        triangles: vec![facet],
    };
    let kept = rt.clip_display_scene(scene.clone());
    assert!(!kept.triangles.is_empty());
    let message = rt.status_message().to_owned();
    assert!(message.contains("without a cap"), "{message}");
    rt.status_message = "Ready".into();
    rt.clip_display_scene(scene);
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn smooth_constraint_failure_opens_failed_to_create_modal() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    set_freq(
        &mut rt,
        DK::DuplicateSketchConstraint,
        DF::SuppressForSession,
    );
    rt.maybe_open_constraint_dialog_for_error(
        "sketch constraint \"smooth\" of [1, 2]: expected a new constraint; this one already exists",
    );
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::FailedToCreate)
    );
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    assert!(rt.build_frame_commands().constraint_dialog.is_none());
    rt.maybe_open_constraint_dialog_for_error(
        "smooth curves [1, 2]: expected two distinct adjacent curves including an open spline",
    );
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::FailedToCreate)
    );
}

#[test]
fn slot_overall_failure_opens_modal_and_dismiss_restores_tool_prompt() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    rt.start_command("Sketch.Slot.Overall")
        .expect("start overall slot");
    rt.maybe_open_constraint_dialog_for_error(
        "slot overall length 1, width 2: expected length greater than width",
    );
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::FailedToCreate)
    );
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    assert!(rt.build_frame_commands().constraint_dialog.is_none());
    assert_eq!(rt.status_message(), "Select start point");
}

#[test]
fn failed_constraint_closes_panel_until_cancel_then_escape_returns_ready() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = seed_constrained_line_sketch(&mut rt);
    rt.start_command("Sketch.Tangent").expect("start tangent");
    assert!(rt.shell.property_panel().is_open());

    rt.on_panel_commit_err(
        "sketch constraint \"tangent\" of [1, 2]: expected a new constraint; this one already exists"
            .into(),
    );
    assert_eq!(
        rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::AlreadyExists)
    );
    assert!(
        !rt.shell.property_panel().is_open(),
        "tool panel must yield to the modal Create Constraint dialog so Cancel targets the modal"
    );

    rt.frame.popup_open = true;
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    assert!(rt.build_frame_commands().constraint_dialog.is_none());
    assert!(!rt.frame.popup_open);
    assert!(rt.shell.property_panel().is_open());

    let handled = rt.route_physical_key(
        oblikovati_viewport::ViewportPhysicalKey::Escape,
        oblikovati_viewport::ViewportModifiers::default(),
        true,
    );
    assert!(handled);
    assert_eq!(rt.status_message(), "Ready");
    assert!(rt.workspace().repl().active_tool().is_none());
}

/// Vertical-02 and horizontal-02: other geometry solves the problem, thus the notice names it.
#[test]
fn a_constraint_on_a_fixed_line_names_fixed_geometry() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let _ = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [2.0, 1.0]]});
    let line = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line)["entityId"].clone();
    let ground = json!({"sketchIndex": 0, "kind": "ground", "entities": [line]});
    let _ = call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, ground);
    for constraint in [
        GuiSketchConstraint::Horizontal,
        GuiSketchConstraint::Vertical,
    ] {
        rt.handle_shell_action(&GuiShellAction::ConstrainSketch(constraint));
        rt.give_sketch_point([0.5, 0.25], 0.02);
        assert_eq!(
            rt.build_frame_commands().constraint_dialog.map(|d| d.kind),
            Some(GuiConstraintDialogKind::FixedOrReference)
        );
        rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    }
}

/// Parallel-08: the notice is about the two picked lines, thus both keep the selection color.
#[test]
fn the_lines_of_a_refused_relation_stay_marked_while_its_notice_is_open() {
    let _guard = lock_gui_runtime();
    let mut rt = make_runtime();
    let _ = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let _ = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let lines = [[[0.0, 0.0], [2.0, 1.0]], [[0.0, 3.0], [2.0, 3.5]]].map(|points| {
        let line = json!({"sketchIndex": 0, "kind": "line", "points": points});
        let line = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line)["entityId"].clone();
        let ground = json!({"sketchIndex": 0, "kind": "ground", "entities": [line]});
        let _ = call_wire(&mut rt, METHOD_SKETCH_ADD_CONSTRAINT, ground);
        line.as_u64().expect("entity id")
    });
    rt.handle_shell_action(&GuiShellAction::ConstrainSketch(
        GuiSketchConstraint::Parallel,
    ));
    rt.give_sketch_point([0.5, 0.25], 0.02);
    rt.give_sketch_point([0.5, 3.125], 0.02);
    assert!(rt.frame.constraint_dialog.is_some());
    assert_eq!(rt.entities_of_marks(), lines);
    rt.handle_shell_action(&GuiShellAction::DismissConstraintDialog);
    assert!(rt.entities_of_marks().is_empty());
}
