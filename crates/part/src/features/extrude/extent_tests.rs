// SPDX-License-Identifier: GPL-2.0-only
//! Each extent of an extrusion has its effect, or a named refusal (#4228, #4308).
//! The profile is a square of 1 cm; the first box goes from z = 0 to z = 2 cm.
use crate::features::test_args_fixture::{Fixture, fixture};
use serde_json::{Value, json};

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

fn extrude(changes: Value) -> Value {
    let mut args =
        json!({ "sketchIndex": 0, "profileIndex": 0, "distance": "", "operation": "new" });
    for (key, value) in changes.as_object().unwrap() {
        args[key] = value.clone();
    }
    args
}

/// The volume that one extrusion makes in an empty part.
fn alone(changes: Value) -> f64 {
    let mut part = fixture();
    part.add("extrude", extrude(changes));
    part.volume()
}

/// The volume of the box after one more extrusion.
fn on_box(changes: Value) -> f64 {
    let mut part = box_part();
    part.add("extrude", extrude(changes));
    part.volume()
}

fn assert_near(volume: f64, expected: f64) {
    assert!((volume - expected).abs() < 1e-6, "{volume} != {expected}");
}

fn top() -> Value {
    json!({ "centroid": [1.5, 0.5, 2.0], "normal": [0.0, 0.0, 1.0] })
}

#[test]
fn a_distance_goes_to_one_side_or_to_two_sides() {
    assert_near(alone(json!({ "distance": "10 mm" })), 1.0);
    let two = json!({ "distance": "10 mm", "secondDistance": "5 mm" });
    assert_near(alone(two), 1.5);
    let second = json!({ "distance": "10 mm", "extent2": "distance", "distance2": "5 mm" });
    assert_near(alone(second), 1.5);
    for changes in [
        json!({ "distance": "10 mm", "extent": "mid-plane" }),
        json!({ "distance": "10 mm", "direction": "symmetric" }),
    ] {
        // One half is in the box, so a join adds only the other half.
        let mut args = changes;
        args["operation"] = json!("join");
        assert_near(on_box(args), 2.5);
    }
}

#[test]
fn a_face_ends_or_starts_the_extrusion() {
    let to = json!({ "extent": "to-face", "toFaceGeom": top() });
    assert_near(on_box(to), 4.0);
    let from = json!({ "extent": "distance-from-face", "toFaceGeom": top(), "distance": "10 mm", "operation": "join" });
    assert_near(on_box(from), 3.0);
    let between = json!({
        "extent": "from-to", "fromFace": "origin/plane/xy", "toFaceGeom": top(), "operation": "cut"
    });
    let mut part = box_part();
    let reply = part.try_add("extrude", extrude(between)).unwrap();
    // The cut removes the complete box, so the feature reports it and is not healthy.
    assert_ne!(reply["healthy"], true, "{reply}");
    let offset = json!({ "extent": "offset-from-surface", "toFaceGeom": top(), "offset": "5 mm" });
    assert_near(on_box(offset), 3.5);
    let reversed = json!({
        "extent": "offset-from-surface", "toFaceGeom": top(), "offset": "5 mm", "reverseOffset": true
    });
    assert_near(on_box(reversed), 4.5);
}

#[test]
fn a_point_or_a_body_ends_the_extrusion() {
    let point = json!({ "extent": "to-vertex", "toVertexGeom": [9.0, 9.0, 0.5] });
    assert_near(alone(point), 0.5);
    let both = json!({
        "distance": "10 mm", "extent2": "to-vertex", "toVertexGeom2": [0.0, 0.0, -3.0]
    });
    assert_near(alone(both), 4.0);
    let mut part = box_part();
    let unknown = json!({ "extent": "to-body", "toBody": "No such body" });
    part.assert_refused(
        "extrude",
        &extrude(unknown),
        "toBody",
        json!("No such body"),
    );
}

#[test]
fn a_cut_through_all_uses_the_size_of_the_body() {
    let mut part = fixture();
    part.add("extrude", extrude(json!({ "distance": "20 mm" })));
    let cut = json!({ "extent": "through-all", "operation": "cut", "thinThickness": "1 mm", "thinDirection": "reverse" });
    part.add("extrude", extrude(cut));
    // The wall of 1 mm is inside the profile: 2 * (1 - 0.8 * 0.8) is removed.
    part.assert_volume(1.28);
    let no_body = json!({ "extent": "through-all" });
    let error = part.try_add("extrude", extrude(no_body)).unwrap_err();
    assert!(error.contains("a body gives the length"), "{error}");
}

#[test]
fn a_taper_changes_the_section_along_the_length() {
    let volume = alone(json!({ "distance": "10 mm", "taper": "5 deg" }));
    assert!((volume - 1.0).abs() > 0.05, "{volume}");
    let to = json!({ "extent": "to-face", "toFaceGeom": top(), "taper": "5 deg" });
    assert!((on_box(to) - 4.0).abs() > 0.05);
}

#[test]
fn an_argument_without_an_effect_is_refused() {
    let base = extrude(json!({ "distance": "10 mm" }));
    let cases = [
        ("distance", json!("")),
        ("distance", json!("0 mm")),
        ("distance", json!("-5 mm")),
        ("extent", json!("to-the-moon")),
        ("extent", json!("to-face")),
        ("extent2", json!("to-the-moon")),
        ("direction", json!("up")),
        ("operation", json!("weld")),
        ("toFace", json!("origin/plane/xy")),
        ("fromFaceGeom", top()),
        ("toVertexGeom", json!([1.0, 2.0, 3.0])),
        ("profileSeeds", json!([[1.5, 0.5]])),
        ("targetBodyGeom", json!([1.5, 0.5, 1.0])),
        ("targetBodies", json!(["Solid1"])),
        ("flipSideToCut", json!(true)),
        ("profileIndex", json!(-1)),
        ("profileIndex", json!(7)),
        ("profileIndices", json!([0, 0])),
        ("sketchIndex", json!(77)),
    ];
    let mut part = box_part();
    for (key, value) in cases {
        let mut args = base.clone();
        args[key] = value.clone();
        assert!(part.try_add("extrude", args).is_err(), "{key} {value}");
    }
    part.assert_volume(2.0);
}

#[test]
fn the_length_of_a_link_follows_the_parameter() {
    let mut part = fixture();
    part.doc.add_user_parameter("height", "30 mm").unwrap();
    part.add("extrude", extrude(json!({ "distance": "height" })));
    part.assert_volume(3.0);
}
