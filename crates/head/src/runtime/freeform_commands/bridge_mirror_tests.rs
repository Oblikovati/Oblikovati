// SPDX-License-Identifier: GPL-2.0-only
//! Bridge and Mirror through their panels (#4405).
use crate::runtime::{
    DesktopRuntime,
    tests::{call_wire, lock_gui_runtime},
};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_FREEFORM_GET_CAGE, METHOD_MODEL_SELECT,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime_with(kind: &str) -> (Runtime, u64) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let args = json!({ "sizeX": "4 cm", "sizeY": "4 cm" });
    let body = json!({ "kind": kind, "args": args });
    let id = call_wire(&mut rt, METHOD_FEATURES_ADD, body)["id"].as_u64();
    (rt, id.unwrap())
}

fn select(rt: &mut Runtime, items: &[String]) {
    call_wire(rt, METHOD_MODEL_SELECT, json!({ "refs": items }));
}

fn give(rt: &mut Runtime, field: &str, value: PanelValue) {
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value,
    });
}

fn faces(rt: &mut Runtime, id: u64) -> usize {
    let cage = call_wire(rt, METHOD_FREEFORM_GET_CAGE, json!({ "id": id }));
    cage["faces"].as_array().map_or(0, Vec::len)
}

fn features(rt: &Runtime) -> usize {
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    part.document().features().features().len()
}

fn accept(rt: &mut Runtime) -> (bool, String) {
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    let is_open = rt.shell().property_panel().is_open();
    (is_open, rt.status_message().to_owned())
}

#[test]
fn bridge_connects_both_sides_with_the_number_of_faces_in_the_panel() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_with("freeformBox");
    let before = faces(&mut rt, id);
    rt.start_command("Freeform.Bridge").unwrap();
    select(&mut rt, &[format!("freeform/{id}/face/3")]);
    select(&mut rt, &[format!("freeform/{id}/face/1")]);
    give(&mut rt, "faces", PanelValue::Text("3".into()));
    let (is_open, message) = accept(&mut rt);
    assert!(!is_open, "{message}");
    assert!(faces(&mut rt, id + 1) > before);
}

/// The first side gets a second face after the second side has its face.
#[test]
fn a_side_keeps_the_faces_that_its_selection_took() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_with("freeformBox");
    rt.start_command("Freeform.Bridge").unwrap();
    let face = |number: u64| format!("freeform/{id}/face/{number}");
    select(&mut rt, &[face(0)]);
    select(&mut rt, &[face(5)]);
    let panel = rt.shell.property_panel_mut();
    panel.set_active_selector(Some("side1".into()));
    select(&mut rt, &[face(1)]);
    assert_eq!(rt.picked_side("side1"), Ok((id, vec![0, 1])));
    assert_eq!(rt.picked_side("side2"), Ok((id, vec![5])));
}

#[test]
fn bridge_names_a_wrong_number_and_adds_no_feature() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_with("freeformBox");
    rt.start_command("Freeform.Bridge").unwrap();
    select(&mut rt, &[format!("freeform/{id}/face/3")]);
    select(&mut rt, &[format!("freeform/{id}/face/1")]);
    for (field, wrong, right) in [("twists", "0,1", "0,00"), ("faces", "2,5", "2")] {
        give(&mut rt, field, PanelValue::Text(wrong.into()));
        let (is_open, message) = accept(&mut rt);
        assert!(is_open && message.contains(field), "{message}");
        assert_eq!(features(&rt), 1);
        give(&mut rt, field, PanelValue::Text(right.into()));
    }
    let (is_open, message) = accept(&mut rt);
    assert!(!is_open, "{message}");
}

#[test]
fn mirror_tells_when_the_weld_joins_nothing() {
    let _guard = lock_gui_runtime();
    for weld in [true, false] {
        let (mut rt, id) = runtime_with("freeformPlane");
        rt.start_command("Freeform.Mirror").unwrap();
        select(
            &mut rt,
            &[format!("freeform/{id}"), "origin/plane/yz".into()],
        );
        give(&mut rt, "weld", PanelValue::Toggle(weld));
        let (is_open, message) = accept(&mut rt);
        assert!(!is_open, "{message}");
        assert_eq!(message.contains("two bodies"), weld, "{message}");
        assert_eq!(faces(&mut rt, id + 1), faces(&mut rt, id));
    }
}
