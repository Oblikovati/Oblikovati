// SPDX-License-Identifier: GPL-2.0-only
//! An assembly file keeps the state that the wire requests make (#4380).
use crate::wire_fixture::{WireAssembly, at};
use oblikovati_api::wire::*;
use oblikovati_assembly::AssemblyCodec;
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

fn reopened(assembly: &WireAssembly) -> WireAssembly {
    let package = AssemblyCodec::encode(&assembly.document).unwrap();
    let document = AssemblyCodec::decode(DocumentId::new(1).unwrap(), &package).unwrap();
    WireAssembly {
        document,
        sources: assembly.sources.clone(),
    }
}

fn lists(assembly: &mut WireAssembly) -> Vec<Value> {
    let methods = [
        METHOD_ASSEMBLY_CONSTRAINTS_LIST,
        METHOD_ASSEMBLY_JOINTS_LIST,
        METHOD_ASSEMBLY_PATTERN_LIST,
        METHOD_ASSEMBLY_FEATURES_LIST,
        METHOD_ASSEMBLY_OPTIONS_GET,
    ];
    methods
        .map(|method| assembly.call(method, json!({})))
        .to_vec()
}

#[test]
fn a_reopened_assembly_has_the_same_relationships_patterns_and_features() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3], [4.0, 0.0, 0.0], [8.0, 0.0, 0.0]]);
    let on = |id: u64, entity: &str| json!({"occurrence": id, "entity": entity});
    let flush = json!({"a": on(1, "YZ Plane"), "b": on(2, "YZ Plane"), "offset": 4});
    let _: Value = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, flush);
    let ball = json!({"a": on(2, "Center Point"), "b": on(3, "Center Point"), "gap": 0});
    let _: Value = assembly.call(METHOD_ASSEMBLY_JOINTS_ADD_BALL, ball);
    let pattern = json!({
        "seed": 1, "kind": "rectangular", "direction1": [0, 1, 0], "spacing1": 5, "count1": 2,
        "count2": 1,
    });
    let _: Value = assembly.call(METHOD_ASSEMBLY_PATTERN_CREATE, pattern);
    let cut = json!({"toolMin": [0, 0, 0], "toolMax": [1, 1, 1], "operation": "cut"});
    let _: Value = assembly.call(METHOD_ASSEMBLY_FEATURES_ADD, cut);
    let child = json!({"occurrence": 3, "child": "Pin:1", "transform": at(1.0, 2.0, 3.0)});
    let _: Value = assembly.call(METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD, child);

    let mut opened = reopened(&assembly);
    assert_eq!(lists(&mut opened), lists(&mut assembly));
    let again = |assembly: &WireAssembly| AssemblyCodec::encode(&assembly.document).unwrap();
    assert!(
        again(&opened) == again(&assembly),
        "a second save changes nothing"
    );
    let flush = json!({"a": on(1, "XY Plane"), "b": on(2, "XY Plane"), "offset": 0});
    let next: ConstraintResult = opened.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, flush);
    assert_eq!(
        next.constraint.id, 2,
        "a new relationship has a new identity"
    );
}
