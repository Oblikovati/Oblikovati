// SPDX-License-Identifier: GPL-2.0-only
//! A drawing command asks before it needs a file or turns more views than the user edits (#4434).

use crate::runtime::tests::{
    call_wire, kept_path,
    sheet_view_tests::{block_drawing, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiDrawingPrompt, GuiShellAction, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn question(rt: &Runtime) -> Option<GuiDrawingPrompt> {
    rt.build_frame_commands().drawing_prompt
}

fn orientations(rt: &mut Runtime) -> Vec<String> {
    let listed = call_wire(rt, METHOD_DRAWING_VIEWS_LIST, json!({}));
    let views = listed["views"].as_array().cloned().unwrap_or_default();
    let name = |view: &serde_json::Value| view["orientation"].as_str().unwrap().to_owned();
    views.iter().map(name).collect()
}

#[test]
fn a_base_view_of_a_model_without_a_file_asks_to_save_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    for kind in ["part", "drawing"] {
        let new = json!({"type": kind, "name": format!("new {kind}")});
        call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, new);
    }
    rt.start_command("Drawing.BaseView").unwrap();
    let model = "new part".to_owned();
    assert_eq!(question(&rt), Some(GuiDrawingPrompt::SaveSource { model }));
    assert!(!rt.shell().property_panel().is_open());
    rt.handle_shell_action(&GuiShellAction::AnswerDrawingPrompt(false));
    assert_eq!(question(&rt), None);
}

/// Front has a view below it, and its panel has the orientation Top.
fn turned_front() -> Runtime {
    let (mut rt, _) = block_drawing();
    let below = json!({
        "name": "Below", "baseView": "Front", "direction": "down",
        "centerXmm": 100.0, "centerYmm": 80.0
    });
    call_wire(&mut rt, METHOD_DRAWING_VIEWS_ADD_PROJECTED, below);
    show(&mut rt);
    rt.edit_drawing_view("Front").unwrap();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "orientation".into(),
        value: PanelValue::Choice("Top".into()),
    });
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    rt
}

#[test]
fn a_turn_of_a_view_with_a_child_waits_for_the_answer() {
    let _lease = crate::test_context::acquire();
    let mut rt = turned_front();
    let views = vec!["Below".to_owned()];
    assert_eq!(
        question(&rt),
        Some(GuiDrawingPrompt::DependentViews { views })
    );
    let before = orientations(&mut rt);
    assert_eq!(before[0], "front");
    rt.handle_shell_action(&GuiShellAction::AnswerDrawingPrompt(true));
    let after = orientations(&mut rt);
    assert_eq!(after[0], "top", "{}", rt.status_message());
    assert!(!rt.shell().property_panel().is_open());
}

#[test]
fn cancel_keeps_the_panel_with_its_values() {
    let _lease = crate::test_context::acquire();
    let mut rt = turned_front();
    rt.escape_active_interaction();
    assert_eq!(question(&rt), None);
    assert!(rt.shell().property_panel().is_open());
    assert_eq!(orientations(&mut rt)[0], "front");
}

/// A closed part on disk, and an empty drawing in front with the panel of a base view.
fn drawing_without_model() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "block"});
    let part = call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let id = part["document"]["id"].clone();
    let save = json!({"document": id, "newFullDocumentName": "/block.opd"});
    call_wire(&mut rt, METHOD_DOCUMENTS_SAVE_AS, save);
    call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, json!({"id": id}));
    let drawing = json!({"type": "drawing", "name": "sheets"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, drawing);
    rt.start_command("Drawing.BaseView").unwrap();
    rt
}

fn model_field(rt: &Runtime) -> Option<PanelValue> {
    let tool = rt.workspace().repl().active_tool()?;
    tool.commit_values().remove("model")
}

fn browse(rt: &mut Runtime) {
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "browse".into(),
        value: PanelValue::Toggle(true),
    });
    assert!(rt.build_frame_commands().chooses_model_file);
}

#[test]
fn browse_gives_the_chosen_file_to_the_open_panel() {
    let _lease = crate::test_context::acquire();
    let mut rt = drawing_without_model();
    let front = rt.workspace().active_document_id();
    browse(&mut rt);
    let chosen = OpenDocumentArgs {
        full_document_name: "/block.opd".into(),
        ..Default::default()
    };
    rt.handle_shell_action(&GuiShellAction::OpenDocument(chosen));
    let wanted = PanelValue::Text(kept_path("/block.opd"));
    assert_eq!(model_field(&rt), Some(wanted), "{}", rt.status_message());
    assert_eq!(rt.workspace().active_document_id(), front);
    assert!(!rt.build_frame_commands().chooses_model_file);
}

#[test]
fn browse_can_end_without_a_file_or_with_a_wrong_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = drawing_without_model();
    browse(&mut rt);
    rt.handle_shell_action(&GuiShellAction::CancelModelFile);
    assert!(!rt.build_frame_commands().chooses_model_file);
    browse(&mut rt);
    let missing = OpenDocumentArgs {
        full_document_name: "/none.opd".into(),
        ..Default::default()
    };
    rt.handle_shell_action(&GuiShellAction::OpenDocument(missing));
    assert!(rt.status_message().contains("none.opd"));
    assert!(rt.shell().property_panel().is_open());
}
