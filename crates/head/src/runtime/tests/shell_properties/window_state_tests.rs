// SPDX-License-Identifier: GPL-2.0-only
//! The status line, the title, and the menus know the document and the view (#4308).

use super::super::sketch_tool_input_tests::{open_sketch, pixel};
use super::*;
use oblikovati_api::wire::*;
use oblikovati_command_core::OriginItem;
use oblikovati_gui::{GuiBrowserChoice, GuiShellAction};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime_with_part() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Plate", "10 mm");
    rt
}

#[test]
fn an_open_sketch_shows_the_pointer_position_in_the_units_of_the_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let at = pixel(&rt, [2.0, 1.0]);
    rt.sketch_position(at).unwrap();
    rt.note_cursor(at);
    rt.refresh_document_projection();
    let commands = rt.build_frame_commands();
    assert!(commands.active_sketch.is_some());
    let [x, y] = commands.viewport_coordinates.expect("a position");
    assert!((x - 20.0).abs() < 0.5 && (y - 10.0).abs() < 0.5, "{x} {y}");
}

#[test]
fn the_zoom_follows_the_camera() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    rt.current_camera.scale = oblikovati_viewport::ViewportCamera::default().scale / 2.0;
    assert_eq!(rt.build_frame_commands().viewport_zoom_percent, Some(200));
}

#[test]
fn an_origin_plane_can_be_shown_and_hidden_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let document = rt.workspace.active_document_id().unwrap().raw();
    for visible in [true, false] {
        rt.handle_shell_action(&GuiShellAction::BrowserChoice {
            document,
            choice: GuiBrowserChoice::OriginVisible {
                item: OriginItem::XyPlane,
                visible,
            },
        });
        let shown = rt.build_frame_commands().origin_visibility;
        assert_eq!(shown.is_visible(OriginItem::XyPlane), visible);
    }
    let before = rt.status_message().to_owned();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice {
        document,
        choice: GuiBrowserChoice::ShowFeatureDimensions(None),
    });
    assert_eq!(rt.status_message(), before);
}

#[test]
fn an_open_transaction_and_a_second_model_state_are_shown() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let first = rt.build_frame_commands();
    assert!(!first.transaction_open && first.document_model_states.is_empty());
    call_wire(
        &mut rt,
        METHOD_MODEL_STATES_CREATE,
        json!({"name": "Short"}),
    );
    assert_eq!(rt.build_frame_commands().document_model_states.len(), 1);
    call_wire(&mut rt, METHOD_TRANSACTION_BEGIN, json!({"label": "Edit"}));
    assert!(rt.build_frame_commands().transaction_open);
}
