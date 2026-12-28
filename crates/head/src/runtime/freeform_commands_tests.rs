// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for contextual Freeform ribbon mode, display toggles, and command panels (#4432).

use super::super::tests::{call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_DOCUMENTS_CREATE, METHOD_MODEL_SELECT};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiAuthoringContext, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn panel_valid(rt: &DesktopRuntime<MemoryDocumentFiles>) -> bool {
    rt.shell()
        .property_panel()
        .active_spec()
        .unwrap()
        .is_valid()
}

#[test]
fn freeform_ribbon_mode_toggles_and_panels_round_trip() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Freeform.EditForm").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Freeform
    );
    assert_eq!(
        rt.shell()
            .property_panel()
            .active_spec()
            .map(|s| s.title.as_str()),
        Some("Edit Form")
    );
    rt.start_command("Freeform.ToggleSmooth").unwrap();
    assert!(!rt.build_frame_commands().freeform_smooth_display());
    rt.start_command("Freeform.ToggleTranslucent").unwrap();
    assert!(rt.build_frame_commands().freeform_display.translucent);
    rt.start_command("Freeform.SelectThrough").unwrap();
    assert!(!rt.build_frame_commands().freeform_display.select_through);
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Freeform
    );
    rt.start_command("Freeform.Finish").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Part
    );
}

#[test]
fn freeform_flatten_and_thicken_dynamic_selectors_and_validation() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Freeform.Flatten").unwrap();
    assert!(!panel_valid(&rt));
    let verts = json!({"refs": [
        "freeform/0/vertex/0",
        "freeform/0/vertex/1",
        "freeform/0/vertex/2",
        "freeform/0/vertex/3"
    ]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, verts);
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "direction".into(),
        value: PanelValue::Choice("Parallel Plane".into()),
    });
    assert!(!panel_valid(&rt));
    let xy = json!({"refs": ["origin/plane/xy"]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, xy);
    assert!(panel_valid(&rt));

    rt.start_command("Freeform.Thicken").unwrap();
    assert!(!panel_valid(&rt));
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["freeform/0"]}),
    );
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "direction".into(),
        value: PanelValue::Choice("Axis".into()),
    });
    assert!(!panel_valid(&rt));
    let x_axis = json!({"refs": ["origin/axis/x"]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, x_axis);
    assert!(panel_valid(&rt));
}

#[test]
fn freeform_match_edge_preselection_failure_and_insert_edge_confirm_guard() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let edges = json!({"refs": ["freeform/0/edge/0", "body/0/edge/0"]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, edges);
    rt.start_command("Freeform.MatchEdge").unwrap();
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "continuity".into(),
        value: PanelValue::Choice("Position".into()),
    });
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.shell().property_panel().is_open());
    assert_eq!(rt.status_message(), "Match failed");
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "edit".into(),
        value: PanelValue::Toggle(true),
    });
    assert!(rt.shell().property_panel().is_open());

    rt.start_command("Freeform.InsertEdge").unwrap();
    let edge = json!({"refs": ["freeform/0/edge/0"]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, edge);
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "location".into(),
        value: PanelValue::Text("0.3".into()),
    });
    rt.handle_property_panel_event(&PropertyPanelEvent::Confirm);
    assert!(rt.shell().property_panel().is_open());
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
}
