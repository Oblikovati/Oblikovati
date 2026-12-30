// SPDX-License-Identifier: GPL-2.0-only
//! The panels that change edges, faces, and vertices of a freeform body (#4405).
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
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn with_box() -> (Runtime, u64) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let args = json!({ "sizeX": "4 cm", "sizeY": "3 cm", "sizeZ": "2 cm" });
    let body = json!({ "kind": "freeformBox", "args": args });
    let id = call_wire(&mut rt, METHOD_FEATURES_ADD, body)["id"].as_u64();
    (rt, id.unwrap())
}

/// Open a panel, select parts of the form, give the fields, and press OK.
fn run(rt: &mut Runtime, command: &str, parts: &[String], fields: &[(&str, PanelValue)]) -> String {
    rt.start_command(command).unwrap();
    call_wire(rt, METHOD_MODEL_SELECT, json!({ "refs": parts }));
    for (field, value) in fields {
        rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
            field_id: (*field).into(),
            value: value.clone(),
        });
    }
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    rt.status_message().to_owned()
}

fn cage(rt: &mut Runtime) -> Value {
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    let id = part.document().shown_forms().pop().unwrap();
    call_wire(rt, METHOD_FREEFORM_GET_CAGE, json!({ "id": id }))
}

fn count(cage: &Value, of: &str) -> usize {
    cage[of].as_array().map_or(0, Vec::len)
}

fn text(value: &str) -> PanelValue {
    PanelValue::Text(value.into())
}

fn choice(value: &str) -> PanelValue {
    PanelValue::Choice(value.into())
}

#[test]
fn insert_edge_uses_its_location_and_make_uniform_corrects_it() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = with_box();
    let before = cage(&mut rt);
    let edge = [format!("freeform/{id}/edge/0")];
    let fields = [("location", text("0,3")), ("side", choice("Both"))];
    let message = run(&mut rt, "Freeform.InsertEdge", &edge, &fields);
    let made = cage(&mut rt);
    assert!(count(&made, "faces") > count(&before, "faces"), "{message}");
    let form = format!("freeform/{}", made["id"]);
    let message = run(&mut rt, "Freeform.MakeUniform", &[form], &[]);
    let even = cage(&mut rt);
    assert_eq!(count(&even, "faces"), count(&made, "faces"));
    assert_ne!(even["vertices"], made["vertices"], "{message}");
}

#[test]
fn subdivide_uses_its_counts_and_its_mode() {
    let _guard = lock_gui_runtime();
    let mut places = Vec::new();
    for mode in ["Simple", "Exact"] {
        let (mut rt, id) = with_box();
        let before = count(&cage(&mut rt), "faces");
        let face = [format!("freeform/{id}/face/0")];
        let fields = [("width", text("3")), ("mode", choice(mode))];
        let message = run(&mut rt, "Freeform.Subdivide", &face, &fields);
        let made = cage(&mut rt);
        assert_eq!(count(&made, "faces"), before + 5, "{message}");
        places.push(made["vertices"].clone());
    }
    assert_ne!(places[0], places[1]);
}

#[test]
fn weld_vertices_uses_its_mode_and_its_tolerance() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = with_box();
    let before = count(&cage(&mut rt), "vertices");
    let ends = [0, 1].map(|vertex| format!("freeform/{id}/vertex/{vertex}"));
    let mode = ("mode", choice("Weld to Tolerance"));
    let small = [mode.clone(), ("tolerance", text("0,010 mm"))];
    let message = run(&mut rt, "Freeform.WeldVertices", &ends, &small);
    assert!(message.contains("tolerance 0.001 cm"), "{message}");
    assert_eq!(count(&cage(&mut rt), "vertices"), before);
    let large = [mode, ("tolerance", text("50 mm"))];
    let message = run(&mut rt, "Freeform.WeldVertices", &ends, &large);
    assert_eq!(count(&cage(&mut rt), "vertices"), before - 1, "{message}");
}

#[test]
fn parts_of_two_bodies_are_refused() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = with_box();
    let faces = [format!("freeform/{id}/face/0"), "freeform/99/face/0".into()];
    let message = run(&mut rt, "Freeform.Subdivide", &faces, &[]);
    assert!(
        message.contains(&format!("the features {id} and 99")),
        "{message}"
    );
}
