// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::GuiCommandBarState;
use crate::dockable_lifecycle::DockRegistry;

#[test]
fn command_bar_registers_with_dock_lifecycle_and_toggles() {
    let mut registry = DockRegistry::default();
    let mut panel = CommandBarPanel::default();
    panel.register_dockable(&mut registry).unwrap();
    assert!(!panel.is_open());
    panel.toggle();
    assert!(panel.is_open());
    panel.toggle();
    assert!(!panel.is_open());
}

#[test]
fn pending_action_consumes_once_per_sequence() {
    let mut panel = CommandBarPanel::default();
    let mut state = GuiCommandState {
        command_bar: GuiCommandBarState {
            pending_action: Some((1, Box::new(GuiShellAction::OpenExtrude))),
            ..Default::default()
        },
        ..Default::default()
    };
    let mut actions = Vec::new();
    panel.consume_pending_action(&state, &mut actions);
    assert_eq!(actions, vec![GuiShellAction::OpenExtrude]);
    actions.clear();
    panel.consume_pending_action(&state, &mut actions);
    assert!(actions.is_empty());

    state.command_bar.pending_action = Some((2, Box::new(GuiShellAction::Home)));
    panel.consume_pending_action(&state, &mut actions);
    assert_eq!(actions, vec![GuiShellAction::Home]);
}

#[test]
fn history_recall_walks_back_and_forward_cleanly() {
    let mut panel = CommandBarPanel::default();
    let history = vec!["LINE".to_owned(), "CIRCLE".to_owned(), "EXTRUDE".to_owned()];
    panel.navigate_up(&history);
    assert_eq!(panel.input, "EXTRUDE");
    panel.navigate_up(&history);
    assert_eq!(panel.input, "CIRCLE");
    panel.navigate_up(&history);
    assert_eq!(panel.input, "LINE");
    panel.navigate_up(&history);
    assert_eq!(panel.input, "LINE");
    panel.navigate_down(&history);
    assert_eq!(panel.input, "CIRCLE");
    panel.navigate_down(&history);
    assert_eq!(panel.input, "EXTRUDE");
    panel.navigate_down(&history);
    assert_eq!(panel.input, "");
    assert_eq!(panel.history_cursor, None);
}

#[test]
fn completions_rank_active_context_and_clear_with_spaces() {
    let mut panel = CommandBarPanel::default();
    let state = GuiCommandState {
        authoring: GuiAuthoringContext::Sketch,
        ..Default::default()
    };
    panel.input = "RE".into();
    panel.refresh_completions(&state);
    assert!(!panel.completions.is_empty());
    assert_eq!(panel.completions[0].canonical, "RECTANG");

    panel.input = "LINE 0,0".into();
    panel.refresh_completions(&state);
    assert!(panel.completions.is_empty());
}

#[test]
fn command_ids_resolve_go_manual_and_unified_surfacing_actions() {
    for id in [
        "Sketch.Line",
        "Sketch.Circle",
        "Sketch.Trim",
        "Sketch.Extend",
        "Sketch.Copy",
        "Sketch.Coincident",
        "Sketch.Smooth",
        "Sketch3D.Line",
        "Create.Extrude",
        "Create.Revolve",
        "Create.Loft",
        "Create.Sweep",
        "Modify.Hole",
        "Modify.Fillet",
        "Modify.Chamfer",
        "Modify.Shell",
        "Modify.Combine",
        "Modify.DirectEdit",
        "Surface.Patch",
        "Surface.Trim",
        "Surface.Extend",
        "Surface.Ruled",
        "Surface.Stitch",
        "Surface.Sculpt",
        "Surface.Skin",
        "Surface.Rail",
        "Surface.Square",
        "Surface.CvCurve",
        "Surface.EditCvs",
        "Surface.FitNurbsFromMesh",
        "Surface.Symmetry",
        "WorkPlane.Offset",
        "WorkPlane.Midplane",
        "Assembly.Mate",
        "Assembly.JointRigid",
        "Assembly.BOM",
        "View.Home",
        "View.ZoomAll",
        "View.Orient.Front",
        "View.CommandWindow",
        "edit.undo",
        "edit.redo",
        "file.save",
        "GetStarted.NewPart",
    ] {
        assert!(
            GuiShellAction::from_command_id(id).is_some(),
            "expected GuiShellAction for {id}"
        );
    }
}
