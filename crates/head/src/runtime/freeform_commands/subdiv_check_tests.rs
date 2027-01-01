// SPDX-License-Identifier: GPL-2.0-only
//! Subdiv Check Model stays open while other tools work (#4405).
use super::*;
use crate::runtime::tests::{call_wire, lock_gui_runtime, part_panel_picks_tests::frame};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_FEATURES_DELETE, METHOD_MODEL_SELECT,
};
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn with_box() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    add_box(&mut rt);
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    rt
}

fn add_box(rt: &mut Runtime) -> u64 {
    let body = json!({ "kind": "freeformBox", "args": {} });
    let id = call_wire(rt, METHOD_FEATURES_ADD, body)["id"].as_u64();
    frame(rt);
    id.unwrap()
}

fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    let field_id = field.to_owned();
    let event = PropertyPanelEvent::FieldChanged { field_id, value };
    rt.handle_shell_action(&GuiShellAction::SubdivCheck(event));
    frame(rt);
}

fn faults(rt: &Runtime) -> usize {
    rt.frame
        .subdiv_check
        .as_ref()
        .expect("the window")
        .faults
        .len()
}

fn drawn(rt: &Runtime) -> GuiCommandState {
    rt.build_frame_commands()
}

/// A box has eight corners with three edges.
#[test]
fn the_faults_follow_the_model_while_another_tool_is_open() {
    let _guard = lock_gui_runtime();
    let mut rt = with_box();
    assert_eq!(faults(&rt), 0);
    change(&mut rt, "checkStarPoints", PanelValue::Toggle(true));
    assert_eq!(faults(&rt), 8);
    let second = add_box(&mut rt);
    assert_eq!(faults(&rt), 16);
    rt.start_command("Surface.SubdivDelete").unwrap();
    frame(&mut rt);
    assert_eq!(drawn(&rt).gizmo_lines.len(), 16);
    call_wire(&mut rt, METHOD_FEATURES_DELETE, json!({ "id": second }));
    frame(&mut rt);
    assert_eq!(faults(&rt), 8);
}

#[test]
fn picked_waits_for_a_selection() {
    let _guard = lock_gui_runtime();
    let mut rt = with_box();
    change(&mut rt, "checkStarPoints", PanelValue::Toggle(true));
    change(&mut rt, "checkedForms", PanelValue::Choice("Picked".into()));
    assert_eq!(faults(&rt), 0);
    call_wire(&mut rt, METHOD_MODEL_SELECT, json!({ "refs": ["body/0"] }));
    frame(&mut rt);
    assert_eq!(faults(&rt), 8);
}

#[test]
fn a_row_marks_its_fault_and_closing_removes_all_marks() {
    let _guard = lock_gui_runtime();
    let mut rt = with_box();
    change(&mut rt, "checkStarPoints", PanelValue::Toggle(true));
    assert!(drawn(&rt).backed_labels.is_empty());
    change(&mut rt, "3", PanelValue::Choice("Show".into()));
    assert_eq!(drawn(&rt).backed_labels[0].2, "Star Point with 3 edges");
    change(&mut rt, "reset", PanelValue::Toggle(true));
    assert_eq!(faults(&rt), 0);
    change(&mut rt, "checkStarPoints", PanelValue::Toggle(true));
    rt.handle_shell_action(&GuiShellAction::SubdivCheck(PropertyPanelEvent::Cancel));
    let commands = drawn(&rt);
    assert!(commands.subdiv_check.is_none() && commands.gizmo_lines.is_empty());
}

#[test]
fn the_window_needs_a_part() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let refusal = rt.try_subdiv_check(COMMAND).unwrap_err();
    assert!(refusal.contains("expected an open part"), "{refusal}");
    assert!(rt.frame.subdiv_check.is_none());
}

#[test]
fn a_ring_is_closed_around_its_place() {
    let square = ring([100, 50], 4);
    assert_eq!(
        square,
        [[106, 56], [94, 56], [94, 44], [106, 44], [106, 56]]
    );
}
