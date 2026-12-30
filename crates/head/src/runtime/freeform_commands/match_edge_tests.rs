// SPDX-License-Identifier: GPL-2.0-only
//! Match Edge moves a freeform edge to an edge of another body (#4405).
use crate::runtime::{
    DesktopRuntime,
    tests::{call_wire, lock_gui_runtime},
};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_MODEL_REFERENCE_KEYS, METHOD_MODEL_SELECT,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn frame(rt: &mut Runtime) {
    rt.step_frame([1280, 800], [1.0; 2], 0.016).expect("frame");
}

fn add(rt: &mut Runtime, kind: &str, args: &Value) -> u64 {
    let body = json!({ "kind": kind, "args": args });
    let reply = call_wire(rt, METHOD_FEATURES_ADD, body);
    reply["id"].as_u64().unwrap()
}

/// A sheet and a box with the panel open and one edge of each selected.
fn runtime_with_edges() -> (Runtime, u64) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let size = json!({ "sizeX": "4 cm", "sizeY": "4 cm", "level": 2 });
    let sheet = add(&mut rt, "freeformPlane", &size);
    add(
        &mut rt,
        "freeformBox",
        &json!({ "sizeX": "4 cm", "sizeY": "3 cm", "sizeZ": "2 cm" }),
    );
    let keys = call_wire(&mut rt, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let bodies = keys["bodies"].as_array().unwrap();
    let target = bodies.last().unwrap()["edges"][0]["key"].as_str().unwrap();
    rt.start_command("Freeform.MatchEdge").unwrap();
    let items = json!({ "refs": [format!("freeform/{sheet}/edge/0"), format!("edge:{target}")] });
    call_wire(&mut rt, METHOD_MODEL_SELECT, items);
    frame(&mut rt);
    (rt, sheet)
}

fn note(rt: &Runtime, id: &str) -> Option<String> {
    let spec = rt.shell().property_panel().active_spec()?;
    let mut all = spec.sections.iter().flat_map(|section| &section.controls);
    all.find_map(|control| match control {
        PanelControlSpec::Note { id: own, text } if own == id => Some(text.clone()),
        _ => None,
    })
}

fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value,
    });
    frame(rt);
}

#[test]
fn each_continuity_has_its_own_achieved_tolerance() {
    let _guard = lock_gui_runtime();
    let (mut rt, sheet) = runtime_with_edges();
    let before = rt.query_freeform_cage(sheet).unwrap().vertices;
    let smooth = note(&rt, "achieved_tolerance").unwrap();
    assert!(smooth.ends_with(" mm"), "{smooth} {}", rt.status_message());
    change(&mut rt, "continuity", PanelValue::Choice("Position".into()));
    let position = note(&rt, "achieved_tolerance").unwrap();
    assert!(
        position.ends_with(" mm") && position != smooth,
        "{position}"
    );
    let after = rt.query_freeform_cage(sheet).unwrap().vertices;
    assert_eq!(after, before, "the preview changes no document");
}

#[test]
fn a_match_outside_the_tolerance_fails_and_edit_continues() {
    let _guard = lock_gui_runtime();
    let (mut rt, sheet) = runtime_with_edges();
    let before = rt.query_freeform_cage(sheet).unwrap().vertices;
    change(
        &mut rt,
        "tolerance",
        PanelValue::Text("0.0000001 mm".into()),
    );
    change(&mut rt, "continuity", PanelValue::Choice("Position".into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    let message = note(&rt, "match_error").expect("the panel tells the failure");
    assert!(
        message.starts_with("Match failed: the edge stays"),
        "{message}"
    );
    assert_eq!(rt.query_freeform_cage(sheet).unwrap().vertices, before);
    change(&mut rt, "edit", PanelValue::Toggle(true));
    let panel = rt.shell().property_panel();
    assert!(panel.active_spec().unwrap().is_valid());
    assert_eq!(note(&rt, "match_error"), None);
}

#[test]
fn a_match_inside_the_tolerance_moves_the_form() {
    let _guard = lock_gui_runtime();
    let (mut rt, sheet) = runtime_with_edges();
    let before = rt.query_freeform_cage(sheet).unwrap().vertices;
    change(&mut rt, "tolerance", PanelValue::Text("50 mm".into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    let message = rt.status_message().to_owned();
    assert!(!rt.shell().property_panel().is_open(), "{message}");
    assert_ne!(rt.query_freeform_cage(sheet).unwrap().vertices, before);
}

#[test]
fn a_tolerance_must_be_a_length_and_curvature_is_refused_by_name() {
    let _guard = lock_gui_runtime();
    let (mut rt, _) = runtime_with_edges();
    for (field, value, cause) in [
        (
            "tolerance",
            PanelValue::Text("3 deg".into()),
            "expected a length",
        ),
        (
            "continuity",
            PanelValue::Choice("Curvature".into()),
            "Curvature",
        ),
    ] {
        change(&mut rt, field, value);
        rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
        let message = note(&rt, "match_error").unwrap();
        assert!(message.contains(cause), "{message}");
        change(&mut rt, "edit", PanelValue::Toggle(true));
        change(&mut rt, "tolerance", PanelValue::Text("1 mm".into()));
    }
}
