// SPDX-License-Identifier: GPL-2.0-only
//! The bodies of a new primitive are the selection after OK (#4405).

use super::{author_extruded_part, call_wire, part_panel_picks_tests::frame};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::{GuiShellAction, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A part with one solid, which is the selection.
fn part_with_selected_block() -> (Runtime, Vec<String>) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Block", "20 mm");
    let block = bodies(&mut rt);
    let select = json!({ "refs": block, "mode": "replace" });
    call_wire(&mut rt, METHOD_MODEL_SELECT, select);
    frame(&mut rt);
    assert_eq!(selected(&mut rt), block);
    (rt, block)
}

fn bodies(rt: &mut Runtime) -> Vec<String> {
    let listed = rt.listed_bodies().unwrap();
    listed.into_iter().map(|body| body.key).collect()
}

/// The selection that an add-in reads; that of the window must be the same.
fn selected(rt: &mut Runtime) -> Vec<String> {
    frame(rt);
    let reply = call_wire(rt, METHOD_MODEL_SELECTION, json!({}));
    let reply: SelectionResult = serde_json::from_value(reply).unwrap();
    let refs = reply.refs.unwrap_or_default();
    assert_eq!(rt.selected_model_items(), refs);
    refs
}

fn open(rt: &mut Runtime, command: &str, fields: &[(&str, PanelValue)]) {
    rt.start_command(command).unwrap();
    for (field, value) in fields {
        let edited = rt
            .workspace_mut()
            .edit_active_tool_field(field, value.clone());
        assert_eq!(edited.error, "", "{field}");
    }
    rt.show_tool_panel();
    frame(rt);
}

fn finish(rt: &mut Runtime, event: &PropertyPanelEvent) {
    rt.handle_property_panel_event(event);
    frame(rt);
}

fn shape(name: &str) -> (&'static str, PanelValue) {
    ("shape", PanelValue::Choice(name.into()))
}

#[test]
fn a_new_primitive_is_the_selection_until_undo_removes_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, block) = part_with_selected_block();
    open(&mut rt, "Surface.Primitive", &[shape("Cube")]);
    finish(&mut rt, &PropertyPanelEvent::Ok);
    let all = bodies(&mut rt);
    let new: Vec<String> = all.into_iter().filter(|key| !block.contains(key)).collect();
    assert_eq!(new.len(), 1, "{}", rt.status_message());
    assert_eq!(selected(&mut rt), new);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(bodies(&mut rt), block);
    assert!(selected(&mut rt).is_empty());
}

#[test]
fn undo_keeps_the_selection_of_a_body_that_stays() {
    let _lease = crate::test_context::acquire();
    let (mut rt, block) = part_with_selected_block();
    open(&mut rt, "Surface.Primitive", &[]);
    finish(&mut rt, &PropertyPanelEvent::Ok);
    let select = json!({ "refs": block, "mode": "replace" });
    call_wire(&mut rt, METHOD_MODEL_SELECT, select);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(selected(&mut rt), block);
}

#[test]
fn a_cancel_and_a_refused_ok_keep_the_selection() {
    let _lease = crate::test_context::acquire();
    let (mut rt, block) = part_with_selected_block();
    let thick = ("minorRadius", PanelValue::Expression("9 mm".into()));
    let cases: [(&[_], _); 2] = [
        (&[], PropertyPanelEvent::Cancel),
        (&[shape("Torus"), thick], PropertyPanelEvent::Ok),
    ];
    for (fields, event) in cases {
        open(&mut rt, "Surface.Primitive", fields);
        let before = selected(&mut rt);
        finish(&mut rt, &event);
        assert_eq!(bodies(&mut rt), block, "{event:?} makes nothing");
        assert_eq!(selected(&mut rt), before, "{event:?}");
    }
}

#[test]
fn the_edit_of_a_primitive_and_another_command_select_nothing_new() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = part_with_selected_block();
    let history = ("history", PanelValue::Toggle(true));
    open(&mut rt, "Surface.Primitive", &[shape("Sphere"), history]);
    finish(&mut rt, &PropertyPanelEvent::Ok);
    let sphere = rt.listed_bodies().unwrap().pop().unwrap().feature_id;
    call_wire(&mut rt, METHOD_MODEL_CLEAR_SELECTION, json!({}));
    rt.handle_shell_action(&GuiShellAction::OpenFeatureEdit(DatumFeatureId(sphere)));
    frame(&mut rt);
    let size = PanelValue::Expression("3 mm".into());
    let edited = rt.workspace_mut().edit_active_tool_field("radius", size);
    assert_eq!(edited.error, "");
    finish(&mut rt, &PropertyPanelEvent::Ok);
    assert!(selected(&mut rt).is_empty(), "after an edit");
    for command in ["Part.Extrude", "Part.WorkPlane"] {
        open(&mut rt, command, &[]);
        assert!(rt.workspace().repl().active_tool().is_some(), "{command}");
        assert!(rt.workspace().features_before_commit().is_none());
        finish(&mut rt, &PropertyPanelEvent::Cancel);
    }
}
