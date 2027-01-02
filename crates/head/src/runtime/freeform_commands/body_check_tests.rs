// SPDX-License-Identifier: GPL-2.0-only
//! A form without a body after OK (#4405).
use super::*;
use crate::runtime::tests::{call_wire, lock_gui_runtime};
use oblikovati_api::wire::{METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_MODEL_SELECT};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

/// Two corners go onto the vertices between them and the other corners. OK reported a success.
#[test]
fn flatten_without_a_body_tells_the_cause_and_changes_nothing() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let form = json!({ "kind": "freeformBox", "args": {} });
    let id = call_wire(&mut rt, METHOD_FEATURES_ADD, form)["id"].clone();
    let id = id.as_u64().unwrap();
    let before = rt.query_freeform_cage(id).unwrap().vertices;
    let vertices = [0, 1, 15, 17].map(|vertex| format!("freeform/{id}/vertex/{vertex}"));
    rt.start_command("Freeform.Flatten").unwrap();
    call_wire(&mut rt, METHOD_MODEL_SELECT, json!({ "refs": vertices }));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "direction".into(),
        value: PanelValue::Choice("Parallel Plane".into()),
    });
    let plane = json!({ "refs": ["origin/plane/xy"] });
    call_wire(&mut rt, METHOD_MODEL_SELECT, plane);
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    let message = rt.status_message().to_owned();
    assert!(message.contains("zero area"), "{message}");
    assert!(rt.shell().property_panel().is_open());
    assert_eq!(rt.query_freeform_cage(id).unwrap().vertices, before);
}

#[test]
fn each_reply_tells_why_there_is_no_body() {
    let edited = |health: &str| json!({ "feature": { "health": health } });
    let added = |healthy: bool| json!({ "healthy": healthy, "reason": "too thick" });
    assert_eq!(cause_of_no_body(&edited("healthy")), None);
    assert_eq!(cause_of_no_body(&edited("zero area")), Some("zero area"));
    assert_eq!(cause_of_no_body(&added(true)), None);
    assert_eq!(cause_of_no_body(&added(false)), Some("too thick"));
}
