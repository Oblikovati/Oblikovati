// SPDX-License-Identifier: GPL-2.0-only
//! A drawing that is open in defer mode keeps its views when its model changes (#4422).

use super::{
    call_wire,
    sheet_view_tests::{block_drawing, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiShellAction, PropertyPanelEvent, ShellPanelKind};
use serde_json::json;

const FILE: &str = "sheet.odd";

/// The drawing of the block, open in defer mode. Returns the documents of the part and the drawing.
fn deferred_drawing() -> (Runtime, [u64; 2]) {
    let (mut rt, [part, drawing]) = block_drawing();
    let name = json!({"newFullDocumentName": FILE});
    call_wire(&mut rt, METHOD_DOCUMENTS_SAVE_AS, name);
    let close = json!({"id": drawing, "force": true});
    call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, close);
    show(&mut rt);
    rt.handle_shell_action(&GuiShellAction::OpenDeferredDrawing(FILE.into()));
    show(&mut rt);
    let drawing = rt.active_drawing().expect("the drawing in front");
    (rt, [part, drawing])
}

/// Make the block higher, and come back to the drawing.
fn change_model(rt: &mut Runtime, [part, drawing]: [u64; 2]) {
    call_wire(rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
    let extrude = json!({"sketchIndex": 0, "distance": "35 mm"});
    let extrude = json!({"kind": "extrude", "args": extrude});
    call_wire(rt, METHOD_FEATURES_ADD, extrude);
    call_wire(rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": drawing}));
    show(rt);
}

fn view_height(rt: &Runtime) -> f64 {
    let scene = rt.active_sheet().expect("a sheet");
    let (_, [min, max]) = &scene.views[0];
    max[1] - min[1]
}

#[test]
fn a_deferred_drawing_updates_its_views_only_after_the_user_ends_the_mode() {
    let _lease = crate::test_context::acquire();
    let (mut rt, documents) = deferred_drawing();
    let before = view_height(&rt);
    change_model(&mut rt, documents);
    assert_eq!(view_height(&rt), before, "{}", rt.status_message);
    rt.open_shell_panel(ShellPanelKind::DocumentSettings);
    rt.edit_shell_panel_field("defer_updates", PanelValue::Toggle(false));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    show(&mut rt);
    assert!(view_height(&rt) > before, "{}", rt.status_message);
}

#[test]
fn a_deferred_drawing_refuses_a_new_view_by_name() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = deferred_drawing();
    let state = rt.build_frame_commands();
    assert!(!GuiShellAction::Command("Drawing.BaseView").enabled(&state));
    assert!(GuiShellAction::Command("Drawing.NewSheet").enabled(&state));
    let refused = rt.start_command("Drawing.BaseView").unwrap_err();
    assert!(refused.contains("Defer Updates"), "{refused}");
}

#[test]
fn a_file_that_is_not_there_is_refused_and_not_deferred() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.handle_shell_action(&GuiShellAction::OpenDeferredDrawing("none.odd".into()));
    assert!(
        rt.status_message.contains("none.odd"),
        "{}",
        rt.status_message
    );
    assert_eq!(rt.drawing_defers_updates(), Some(false));
}
