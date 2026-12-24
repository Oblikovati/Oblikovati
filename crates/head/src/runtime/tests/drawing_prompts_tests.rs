// SPDX-License-Identifier: GPL-2.0-only
//! A drawing command asks before it needs a file or turns more views than the user edits (#4434).

use crate::runtime::tests::{
    call_wire,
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
