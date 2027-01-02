// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for command enablement rules in [`super`].

use crate::{GuiCommandState, GuiShellAction};
use oblikovati_api::wire::DocumentInfo;

#[test]
fn express_mode_disables_finish_and_simplify_commands() {
    let mut state = GuiCommandState {
        document: Some(1),
        documents: vec![DocumentInfo {
            id: 1,
            name: "Assembly1.oad".into(),
            active: true,
            express: true,
            ..Default::default()
        }],
        ..Default::default()
    };
    assert!(!GuiShellAction::Command("Modify.Finish").enabled(&state));
    assert!(!GuiShellAction::Command("Assembly.Simplify").enabled(&state));
    state.documents[0].express = false;
    assert!(GuiShellAction::Command("Modify.Finish").enabled(&state));
    assert!(GuiShellAction::Command("Assembly.Simplify").enabled(&state));
}

#[test]
fn project_cut_edges_requires_an_open_sketch() {
    let mut state = GuiCommandState {
        document: Some(1),
        ..Default::default()
    };
    let project = GuiShellAction::Command("Sketch.ProjectCutEdges");
    assert!(!project.enabled(&state));
    state.active_sketch = Some(oblikovati_foundation::DocumentSketchId(1));
    assert!(project.enabled(&state));
}

#[test]
fn slice_graphics_requires_a_sketch_with_a_plane() {
    let mut state = GuiCommandState {
        document: Some(1),
        ..Default::default()
    };
    let slice = GuiShellAction::Command("View.SliceGraphics");
    assert!(!slice.enabled(&state));
    state.active_sketch = Some(oblikovati_foundation::DocumentSketchId(1));
    assert!(slice.enabled(&state));
    state.active_sketch = None;
    state.active_spatial_sketch = Some(oblikovati_foundation::DocumentSketchId(1));
    assert!(!slice.enabled(&state));
}

#[test]
fn copy_and_cut_need_a_pick_and_paste_does_not() {
    let mut state = GuiCommandState {
        document: Some(1),
        ..Default::default()
    };
    let enabled = |state: &GuiCommandState| {
        ["Edit.Copy", "Edit.Cut", "Edit.Paste"].map(|id| GuiShellAction::Command(id).enabled(state))
    };
    assert_eq!(enabled(&state), [false, false, true]);
    state.can_copy = true;
    assert_eq!(enabled(&state), [true; 3]);
}
