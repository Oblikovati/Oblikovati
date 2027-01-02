// SPDX-License-Identifier: GPL-2.0-only
//! Uncrease Edges counts the edges that have no crease (#4405).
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

#[test]
fn uncrease_skips_the_smooth_edges_and_changes_the_creased_ones() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let form = json!({ "kind": "freeformBox", "args": {} });
    let id = call_wire(&mut rt, METHOD_FEATURES_ADD, form)["id"].clone();
    let mut accept = |tool: &str, edges: &[u32]| {
        rt.start_command(tool).unwrap();
        let named = |edge| format!("freeform/{id}/edge/{edge}");
        let refs: Vec<_> = edges.iter().map(named).collect();
        call_wire(&mut rt, METHOD_MODEL_SELECT, json!({ "refs": refs }));
        rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
        let document = rt.workspace().active_document().unwrap();
        (rt.status_message().to_owned(), document.generation())
    };
    let (_, creased) = accept("Freeform.Crease", &[0]);
    let (message, kept) = accept("Freeform.Uncrease", &[1]);
    assert!(message.contains("1 skipped"), "{message}");
    assert_eq!(kept, creased, "nothing changes");
    let (message, changed) = accept("Freeform.Uncrease", &[0, 1, 2]);
    assert!(message.contains("Uncreased 1 edges"), "{message}");
    assert!(message.contains("2 skipped"), "{message}");
    assert!(changed > kept);
}

/// The panel has a weight up to 10, and the cage keeps a tenth of it.
#[test]
fn modify_crease_sets_the_weight_and_refuses_smooth_edges_and_wrong_values() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let form = json!({ "kind": "freeformBox", "args": {} });
    let id = call_wire(&mut rt, METHOD_FEATURES_ADD, form)["id"].clone();
    let mut accept = |tool: &str, edge: u32, weight: Option<&str>| {
        rt.start_command(tool).unwrap();
        let picked = json!({ "refs": [format!("freeform/{id}/edge/{edge}")] });
        call_wire(&mut rt, METHOD_MODEL_SELECT, picked);
        if let Some(weight) = weight {
            rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
                field_id: "sharpness".into(),
                value: PanelValue::Text(weight.into()),
            });
        }
        rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
        let message = rt.status_message().to_owned();
        rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
        let cage = call_wire(&mut rt, METHOD_FREEFORM_GET_CAGE, json!({ "id": id }));
        (message, cage["creasedEdges"][0]["sharpness"].as_f64())
    };
    accept("Freeform.Crease", 0, None);
    let modify = "Freeform.ModifyCrease";
    assert_eq!(accept(modify, 0, Some("3")).1, Some(0.3));
    assert_eq!(accept(modify, 0, Some("2,5")).1, Some(0.25));
    for wrong in ["10.5", "-1", "NaN", "sharp", ""] {
        let (message, kept) = accept(modify, 0, Some(wrong));
        assert!(message.contains("from 0 to 10"), "{wrong}: {message}");
        assert_eq!(kept, Some(0.25), "{wrong}");
    }
    let (message, kept) = accept(modify, 1, Some("3"));
    assert!(message.contains("expected a creased edge"), "{message}");
    assert_eq!(kept, Some(0.25));
    assert_eq!(accept(modify, 0, Some("0")).1, Some(0.0));
    let (message, _) = accept(modify, 0, Some("3"));
    assert!(message.contains("expected a creased edge"), "{message}");
}
