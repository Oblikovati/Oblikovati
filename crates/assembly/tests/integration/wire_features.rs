// SPDX-License-Identifier: GPL-2.0-only
//! Wire requests for the features of an assembly.
use crate::wire_fixture::WireAssembly;
use oblikovati_api::wire::*;
use oblikovati_sketch::{Sketch2D, SketchPlane};
use serde_json::{Value, json};
use std::f64::consts::PI;

/// Three components, of which the second is suppressed, and one sketch.
fn trio() -> WireAssembly {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3]; 3]);
    assembly
        .document
        .set_occurrence_suppressed(2, true)
        .unwrap();
    let sketch = (SketchPlane::xy(), Sketch2D::default());
    let added = assembly.document.add_sketch("Sketch1", sketch.0, sketch.1);
    let _ = added.unwrap();
    assembly
}

fn add(assembly: &mut WireAssembly, method: &str, request: Value) -> AssemblyFeatureInfo {
    let added: AssemblyFeatureResult = assembly.call(method, request);
    added.feature
}

fn values(feature: &AssemblyFeatureInfo) -> Vec<(&str, f64)> {
    let scalars = feature.scalars.as_deref().unwrap_or_default().iter();
    scalars.map(|s| (s.label.as_str(), s.value)).collect()
}

fn box_cut() -> Value {
    json!({"toolMin": [0, 0, 0], "toolMax": [2, 3, 4], "operation": "cut"})
}

fn profile(more: Value) -> Value {
    let mut request = json!({"sketchIndex": 0, "profileIndex": 0, "operation": "Join"});
    let fields = more.as_object().unwrap().clone();
    request.as_object_mut().unwrap().extend(fields);
    request
}

fn revolve(angle: f64) -> Value {
    profile(json!({"origin": [0, 0, 0], "axis": [0, 0, 1], "angle": angle}))
}

fn hole(depth: f64) -> Value {
    json!({"center": [0, 0, 0], "axis": [0, 0, -1], "diameter": 1, "depth": depth})
}

#[test]
fn a_feature_shows_its_sizes_and_the_active_components() {
    let mut assembly = trio();
    let path = json!({"path": [[0, 0, 0], [0, 0, 5]]});
    let cases = [
        (
            METHOD_ASSEMBLY_FEATURES_ADD,
            box_cut(),
            "BoxCut1",
            vec![("Width", 2.0), ("Depth", 3.0), ("Height", 4.0)],
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
            profile(json!({"distance": 6})),
            "Extrusion1",
            vec![("Distance", 6.0)],
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
            revolve(PI / 2.0),
            "Revolution1",
            vec![("Angle", 90.0)],
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
            profile(path),
            "Sweep1",
            vec![("Twist", 0.0)],
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
            hole(2.0),
            "Hole1",
            vec![("Diameter", 1.0), ("Depth", 2.0)],
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
            hole(3.0),
            "Hole2",
            vec![("Diameter", 1.0), ("Depth", 3.0)],
        ),
    ];
    for (method, request, name, sizes) in cases {
        let feature = add(&mut assembly, method, request);
        assert_eq!(feature.name, name);
        assert_eq!(values(&feature), sizes, "{name}");
        assert_eq!(feature.participants, Some(vec![1, 3]), "{name}");
    }
}

#[test]
fn an_edge_or_face_feature_changes_only_the_components_that_it_names() {
    let mut assembly = trio();
    let edges = json!([{"occurrence": 3, "edge": "e1"}, {"occurrence": 3, "edge": "e2"}]);
    let fillet = json!({"edges": edges, "radius": 0.2});
    let fillet = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_FILLET, fillet);
    assert_eq!(values(&fillet), [("Radius", 0.2)]);
    let chamfer = json!({"edges": edges, "distance": 0.1});
    let chamfer = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, chamfer);
    let faces = json!([{"occurrence": 3, "face": "f1"}]);
    let moved = json!({"faces": faces, "translation": [1, 0, -2]});
    let moved = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE, moved);
    assert_eq!(values(&moved), [("DX", 1.0), ("DY", 0.0), ("DZ", -2.0)]);
    for feature in [fillet, chamfer, moved] {
        assert_eq!(feature.participants, Some(vec![3]), "{}", feature.name);
    }
    let proxy = json!({"source": 1, "operation": ""});
    let proxy = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT, proxy);
    assert_eq!(proxy.participants, Some(vec![3]), "not the tool");
}

#[test]
fn a_feature_with_an_impossible_size_is_refused() {
    let mut assembly = trio();
    let mut flat = box_cut();
    flat["toolMax"] = json!([2, 0, 4]);
    let mut odd = box_cut();
    odd["operation"] = json!("weld");
    let mut hidden = profile(json!({"distance": 1}));
    hidden["sketchIndex"] = json!(-1);
    let cases = [
        (
            METHOD_ASSEMBLY_FEATURES_ADD,
            flat,
            "toolMax[1] > toolMin[1], got 0 <= 0",
        ),
        (METHOD_ASSEMBLY_FEATURES_ADD, odd, "\"weld\""),
        (METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, hidden, "got (-1, 0)"),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
            profile(json!({"distance": 0})),
            "positive finite distance, got 0",
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
            revolve(6.5),
            "(0, 2π], got 6.5",
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
            profile(json!({"path": [[0, 0, 0]]})),
            "at least 2 points, got 1",
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
            hole(-1.0),
            "positive finite depth, got -1",
        ),
    ];
    for (method, request, expected) in cases {
        let refused = assembly.refusal(method, request);
        assert!(refused.contains(expected), "{expected}: {refused}");
    }
    let listed: AssemblyFeaturesResult = assembly.call(METHOD_ASSEMBLY_FEATURES_LIST, json!({}));
    assert!(listed.features.unwrap().is_empty());
}

#[test]
fn a_feature_without_a_known_reference_is_refused() {
    let mut assembly = trio();
    let edge = |occurrence, edge: &str| json!({"radius": 1, "edges": [{"occurrence": occurrence, "edge": edge}]});
    let face =
        |face: &str| json!({"translation": [1, 0, 0], "faces": [{"occurrence": 1, "face": face}]});
    let no_face = json!({"translation": [1, 0, 0], "faces": []});
    let proxy = |source| json!({"source": source, "operation": "cut"});
    let cases = [
        (
            METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
            edge(1, " "),
            "edge identifier, got \" \"",
        ),
        (METHOD_ASSEMBLY_FEATURES_ADD_FILLET, edge(9, "e"), "9"),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
            json!({"radius": 1, "edges": []}),
            "got 0 edges",
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
            face(""),
            "face identifier, got \"\"",
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
            no_face,
            "got 0 faces",
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
            proxy(0),
            "non-zero source",
        ),
        (METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT, proxy(9), "9"),
    ];
    for (method, request, expected) in cases {
        let refused = assembly.refusal(method, request);
        assert!(refused.contains(expected), "{expected}: {refused}");
    }
}

fn edit(id: u64, scalars: &[(i64, &str)]) -> Value {
    let scalars: Vec<_> = scalars
        .iter()
        .map(|(index, value)| json!({"index": index, "value": value}))
        .collect();
    json!({"id": id, "scalars": scalars})
}

#[test]
fn an_edit_changes_all_its_sizes_or_none() {
    let mut assembly = trio();
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, box_cut()).id;
    let method = METHOD_ASSEMBLY_FEATURES_EDIT;
    let changed: AssemblyFeatureResult = assembly.call(method, edit(id, &[(0, "5"), (2, " 6.5 ")]));
    let sizes = [("Width", 5.0), ("Depth", 3.0), ("Height", 6.5)];
    assert_eq!(values(&changed.feature), sizes);
    for (request, expected) in [
        (
            edit(id, &[(0, "9"), (1, "0")]),
            "positive finite Depth, got 0",
        ),
        (
            edit(id, &[(0, "9"), (7, "1")]),
            "scalar index in 0..3, got 7",
        ),
        (edit(id, &[(0, "wide")]), "\"wide\""),
        (
            edit(id, &[(0, "30 deg")]),
            "such as \"5 mm\", got \"30 deg\"",
        ),
        (edit(44, &[(0, "1")]), "feature id, got 44"),
    ] {
        let refused = assembly.refusal(method, request);
        assert!(refused.contains(expected), "{refused}");
    }
    let listed: AssemblyFeaturesResult = assembly.call(METHOD_ASSEMBLY_FEATURES_LIST, json!({}));
    assert_eq!(values(&listed.features.unwrap()[0]), sizes);
}

#[test]
fn each_kind_of_feature_accepts_an_edit_of_its_sizes() {
    let mut assembly = trio();
    let edges = json!([{"occurrence": 1, "edge": "e"}]);
    let faces = json!([{"occurrence": 1, "face": "f"}]);
    let path = json!({"path": [[0, 0, 0], [0, 0, 5]]});
    let cases = [
        (
            METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
            profile(json!({"distance": 6})),
        ),
        (METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, revolve(PI)),
        (METHOD_ASSEMBLY_FEATURES_ADD_SWEEP, profile(path)),
        (METHOD_ASSEMBLY_FEATURES_ADD_HOLE, hole(2.0)),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
            json!({"radius": 1, "edges": edges}),
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
            json!({"distance": 1, "edges": edges}),
        ),
        (
            METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
            json!({"translation": [1, 0, 0], "faces": faces}),
        ),
    ];
    for (method, request) in cases {
        let id = add(&mut assembly, method, request).id;
        let changed: AssemblyFeatureResult =
            assembly.call(METHOD_ASSEMBLY_FEATURES_EDIT, edit(id, &[(0, "7.5")]));
        assert_eq!(values(&changed.feature)[0].1, 7.5, "{method}");
    }
    let proxy = json!({"source": 1, "operation": "cut"});
    let proxy = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT, proxy).id;
    let refused = assembly.refusal(METHOD_ASSEMBLY_FEATURES_EDIT, edit(proxy, &[(0, "1")]));
    assert!(refused.contains("editable scalars"), "{refused}");
}

#[test]
fn the_participants_of_a_feature_are_known_components() {
    let mut assembly = trio();
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, box_cut()).id;
    let participants = |id, list: &[u64]| json!({"id": id, "participants": list});
    let method = METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS;
    let changed: AssemblyFeatureResult = assembly.call(method, participants(id, &[3]));
    assert_eq!(changed.feature.participants, Some(vec![3]));
    for (request, expected) in [
        (participants(id, &[1, 9]), "9"),
        (participants(6, &[1]), "got 6"),
    ] {
        let refused = assembly.refusal(method, request);
        assert!(refused.contains(expected), "{refused}");
    }
    let paths = |id| json!({"id": id, "paths": [["Bolt:1", "Pin:1"]]});
    let method = METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS;
    let changed: AssemblyFeatureResult = assembly.call(method, paths(id));
    let stored = changed.feature.participant_paths.unwrap();
    assert_eq!(stored[0].as_ref().unwrap(), &["Bolt:1", "Pin:1"]);
    let refused = assembly.refusal(method, paths(6));
    assert!(refused.contains("got 6"), "{refused}");
}

#[test]
fn features_can_be_suppressed_and_rolled_back() {
    let mut assembly = trio();
    for _ in 0..3 {
        add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, box_cut());
    }
    let suppress = json!({"ids": [1, 3], "suppressed": true});
    let listed: AssemblyFeaturesResult =
        assembly.call(METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED, suppress);
    let flags: Vec<_> = listed
        .features
        .unwrap()
        .iter()
        .map(|f| f.suppressed)
        .collect();
    assert_eq!(flags, [true, false, true]);
    for (position, rolled_back) in [(1, true), (3, false)] {
        let request = json!({"position": position});
        let _: AssemblyFeaturesResult = assembly.call(METHOD_ASSEMBLY_SET_END_OF_FEATURES, request);
        let end: EndOfFeaturesResult =
            assembly.call(METHOD_ASSEMBLY_GET_END_OF_FEATURES, json!({}));
        assert_eq!((end.position, end.rolled_back), (position, rolled_back));
    }
    for position in [-1, 4] {
        let request = json!({"position": position});
        let refused = assembly.refusal(METHOD_ASSEMBLY_SET_END_OF_FEATURES, request);
        assert!(
            refused.contains(&format!("0..=3, got {position}")),
            "{refused}"
        );
    }
}

#[test]
fn an_edit_accepts_a_unit() {
    let mut assembly = trio();
    let cut = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, box_cut()).id;
    let turn = add(
        &mut assembly,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
        revolve(PI),
    );
    assert_eq!(values(&turn), [("Angle", 180.0)]);
    for (id, text, value) in [
        (cut, "5 mm", 0.5),
        (cut, "2 in", 5.08),
        (turn.id, "45 deg", 45.0),
    ] {
        let changed: AssemblyFeatureResult =
            assembly.call(METHOD_ASSEMBLY_FEATURES_EDIT, edit(id, &[(0, text)]));
        let scalar = &changed.feature.scalars.unwrap()[0];
        assert!(
            (scalar.value - value).abs() < 1e-12,
            "{text}: {}",
            scalar.value
        );
        assert_eq!(scalar.expression, text);
    }
    let too_far = assembly.refusal(METHOD_ASSEMBLY_FEATURES_EDIT, edit(turn.id, &[(0, "400")]));
    assert!(too_far.contains("(0, 360], got 400"), "{too_far}");
}

#[test]
fn a_corner_that_the_fillet_does_not_make_is_refused() {
    let mut assembly = trio();
    let edges = json!([{"occurrence": 1, "edge": "e"}]);
    let fillet = |corner| json!({"radius": 1, "edges": edges, "cornerType": corner});
    let method = METHOD_ASSEMBLY_FEATURES_ADD_FILLET;
    let _ = add(&mut assembly, method, fillet("miter"));
    let refused = assembly.refusal(method, fillet("setback"));
    assert!(refused.contains("got \"setback\""), "{refused}");
}
