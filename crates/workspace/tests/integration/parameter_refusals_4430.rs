// SPDX-License-Identifier: GPL-2.0-only
//! The API refuses a wrong equation, as the reference does, and each type of value comes back
//! from the file (#4430).
use crate::{
    host_caller::{call, call_err},
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn send(part: &mut TestPart, method: &str, args: Value) -> Value {
    call(&part.host(), method, args)
}

fn refuse(part: &mut TestPart, method: &str, name: &str, expression: &str) -> String {
    let args = json!({"name": name, "expression": expression});
    format!("{:?}", call_err(&part.host(), method, args))
}

fn expression(part: &mut TestPart, name: &str) -> Value {
    send(part, METHOD_PARAMETERS_GET_DETAIL, json!({"name": name}))["expression"].clone()
}

/// `depth` reads `plate`.
fn plate_and_depth() -> TestPart {
    let mut part = part_mm();
    for (name, source) in [("plate", "20 mm"), ("depth", "plate / 2")] {
        let args = json!({"name": name, "expression": source});
        let _ = send(&mut part, METHOD_PARAMETERS_ADD, args);
    }
    part
}

#[test]
fn an_unknown_name_a_cycle_and_a_wrong_unit_are_refused() {
    let mut part = plate_and_depth();
    let unknown = refuse(&mut part, METHOD_PARAMETERS_ADD, "level", "missing * 2");
    assert!(unknown.contains("missing"), "{unknown}");
    let unknown = refuse(&mut part, METHOD_PARAMETERS_SET, "plate", "missing * 2");
    assert!(unknown.contains("missing"), "{unknown}");
    let cycle = refuse(&mut part, METHOD_PARAMETERS_SET, "plate", "depth * 2");
    assert!(cycle.contains("depth already uses plate"), "{cycle}");
    let unit = refuse(&mut part, METHOD_PARAMETERS_SET, "depth", "plate + 3 deg");
    assert!(unit.contains("depth"), "{unit}");
    let listed = send(&mut part, METHOD_PARAMETERS_LIST, json!({}));
    assert_eq!(listed["parameters"].as_array().map(Vec::len), Some(2));
    assert_eq!(expression(&mut part, "plate"), "20 mm");
    assert_eq!(expression(&mut part, "depth"), "plate / 2");
}

#[test]
fn a_new_name_a_text_and_a_true_value_come_back_from_the_file() {
    let mut part = plate_and_depth();
    let text = json!({"name": "material", "expression": "Steel", "valueType": "text"});
    let _ = send(&mut part, METHOD_PARAMETERS_ADD, text);
    let switch = json!({"name": "vented", "expression": "true", "valueType": "boolean"});
    let _ = send(&mut part, METHOD_PARAMETERS_ADD, switch);
    let name = json!({"name": "plate", "newName": "breadth"});
    let _ = send(&mut part, METHOD_PARAMETERS_RENAME, name);
    let names = ["breadth", "depth", "material", "vented"];
    let before = names.map(|name| expression(&mut part, name));
    let file = json!({"newFullDocumentName": "/plate.opd"});
    let _ = send(&mut part, METHOD_DOCUMENTS_SAVE_AS, file);
    let id = part.document().raw();
    let _ = send(
        &mut part,
        METHOD_DOCUMENTS_CLOSE,
        json!({"id": id, "force": true}),
    );
    let file = json!({"fullDocumentName": "/plate.opd"});
    let _ = send(&mut part, METHOD_DOCUMENTS_OPEN, file);
    assert_eq!(names.map(|name| expression(&mut part, name)), before);
    assert_eq!(before[1], "breadth / 2");
    let units = |part: &mut TestPart, name: &str| {
        send(part, METHOD_PARAMETERS_GET_DETAIL, json!({"name": name}))["units"].clone()
    };
    assert_eq!(units(&mut part, "material"), "text");
    assert_eq!(units(&mut part, "vented"), "boolean");
}
