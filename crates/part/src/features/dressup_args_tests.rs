// SPDX-License-Identifier: GPL-2.0-only
//! The dress-up kinds use the edges, the faces, and the sizes that the caller gives (#4308).
use super::args_fixture::{Fixture, fixture};
use serde_json::{Value, json};

/// The part of a square corner that a fillet of radius 1 removes.
const CORNER: f64 = 1.0 - std::f64::consts::FRAC_PI_4;

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

/// The vertical edge of the box at (x, y).
fn vertical(x: f64, y: f64) -> Value {
    json!({ "midpoint": [x, y, 1.0], "direction": [0.0, 0.0, -1.0] })
}

fn top() -> Value {
    json!({ "centroid": [1.5, 0.5, 2.0], "normal": [0.0, 0.0, 1.0] })
}

/// The hexadecimal key of the vertical edge at (x, y).
fn vertical_key(part: &mut Fixture, x: f64, y: f64) -> String {
    let selector: oblikovati_api::wire::featureargs::GeomEdgeSel =
        serde_json::from_value(vertical(x, y)).unwrap();
    let source = super::selection::EdgeSource {
        refs: None,
        geometry: Some(&[selector]),
        args: &Value::Null,
    };
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let picked = super::selection::edge_selection(&evaluated, &source, "test").unwrap();
    crate::kernel::body_queries::hex_key(&picked.keys[0])
}

#[test]
fn a_fillet_finds_its_edges_by_geometry_or_by_face() {
    let mut part = box_part();
    let edges = json!([vertical(1.0, 0.0), vertical(2.0, 1.0)]);
    part.add("fillet", json!({ "edgesGeom": edges, "radius": "1 mm" }));
    part.assert_volume(2.0 - 2.0 * 2.0 * CORNER * 0.01);
    let mut part = box_part();
    part.add(
        "chamfer",
        json!({ "facesGeom": [top()], "distance": "1 mm" }),
    );
    // Four edges of 1 cm; at each corner two bevels share (0.1 cm)^3 / 3.
    part.assert_volume(2.0 - 4.0 * 0.005 + 4.0 * 0.001 / 3.0);
}

#[test]
fn each_edge_set_of_a_fillet_has_its_radius() {
    let mut part = box_part();
    let first = vertical_key(&mut part, 1.0, 0.0);
    let second = vertical_key(&mut part, 2.0, 1.0);
    let sets = json!([
        { "edgeRefs": [first], "radius": "1 mm" },
        { "edgeRefs": [second], "radius": "2 mm" },
    ]);
    part.add("fillet", json!({ "edgeSets": sets }));
    part.assert_volume(2.0 - 2.0 * CORNER * (0.01 + 0.04));
    let repeated = json!([
        { "edgeRefs": [first], "radius": "1 mm" },
        { "edgeRefs": [first], "radius": "2 mm" },
    ]);
    let mut part = box_part();
    part.assert_refused("fillet", &json!({}), "edgeSets", repeated);
}

#[test]
fn a_fillet_radius_can_change_along_one_edge() {
    let mut part = box_part();
    let edge = vertical_key(&mut part, 1.0, 0.0);
    let points = json!([{ "t": 0.5, "radius": "2 mm" }]);
    let set = json!({
        "edgeRefs": [edge], "startRadius": "1 mm", "endRadius": "1 mm", "radiusPoints": points
    });
    part.add("fillet", json!({ "edgeSets": [set] }));
    let removed = 2.0 - part.volume();
    let (least, most) = (2.0 * CORNER * 0.01, 2.0 * CORNER * 0.04);
    assert!(removed > 1.5 * least && removed < most, "{removed}");
    let mut part = box_part();
    let mut wrong = set;
    wrong["radiusPoints"][0]["t"] = json!(1.5);
    let error = part.try_add("fillet", json!({ "edgeSets": [wrong] }));
    assert!(error.unwrap_err().contains("radiusPoints[0] t 1.5"));
}

#[test]
fn a_fillet_refuses_what_it_cannot_make() {
    let mut part = box_part();
    let base = json!({ "edgesGeom": [vertical(1.0, 0.0)], "radius": "1 mm" });
    let cases = [
        ("crossSection", json!("g2")),
        ("crossSection", json!("conic")),
        ("cornerType", json!("round")),
        ("concaveStrategy", json!("inward")),
        ("rho", json!(0.4)),
        ("width", json!("4 mm")),
        ("faceRefsA", json!(["aa"])),
        ("radius", json!("0 mm")),
        ("radius", json!("")),
        ("tangentPropagation", json!("yes")),
        ("edgesGeom", json!([vertical(1.0, 0.5)])),
        (
            "edgesGeom",
            json!([{ "midpoint": [1.0, 0.0, 1.0], "direction": [0.0, 0.0, 0.0] }]),
        ),
    ];
    for (key, value) in cases {
        part.assert_refused("fillet", &base, key, value);
    }
    let error = part.try_add("fillet", json!({ "radius": "1 mm" }));
    assert!(error.unwrap_err().contains("edgeRefs"));
    part.assert_volume(2.0);
}

#[test]
fn a_chamfer_measures_the_first_distance_on_the_reference_face() {
    let left = json!({ "centroid": [1.0, 0.5, 1.0], "normal": [-1.0, 0.0, 0.0] });
    let mut part = box_part();
    part.add(
        "chamfer",
        json!({
            "edgesGeom": [vertical(1.0, 0.0)], "chamferType": "twoDistances",
            "distance": "1 mm", "distance2": "3 mm", "referenceFaceGeom": left,
        }),
    );
    part.assert_volume(2.0 - 2.0 * 0.5 * 0.1 * 0.3);
    // The bevel is 3 mm along the other wall, thus a point 2 mm along that wall is gone.
    let gone = part.try_add(
        "chamfer",
        json!({ "edgesGeom": [vertical(1.2, 0.0)], "distance": "1 mm" }),
    );
    assert!(gone.is_err());
    let kept = json!({ "edgesGeom": [vertical(1.3, 0.0)], "distance": "0.1 mm" });
    part.add("chamfer", kept);
}

#[test]
fn a_chamfer_can_use_an_angle_or_a_part_of_the_edge() {
    let mut part = box_part();
    let mut args = json!({
        "edgesGeom": [vertical(1.0, 0.0)], "chamferType": "distanceAndAngle",
        "distance": "1 mm", "angle": "45 deg",
    });
    part.add("chamfer", args.clone());
    part.assert_volume(2.0 - 2.0 * 0.005);
    args["chamferType"] = json!("distance");
    let mut part = box_part();
    part.assert_refused("chamfer", &args, "angle", json!("45 deg"));
    args["angle"] = json!("");
    args["partialStart"] = json!("5 mm");
    part.assert_refused("chamfer", &args, "partialStart", json!("5 mm"));
    part.assert_refused("chamfer", &args, "partialLength", json!("16 mm"));
    args["partialLength"] = json!("10 mm");
    part.add("chamfer", args);
    part.assert_volume(2.0 - 0.005);
}

#[test]
fn a_shell_keeps_the_side_and_the_wall_of_each_face() {
    let mut part = box_part();
    part.add(
        "shell",
        json!({ "facesGeom": [top()], "thickness": "1 mm" }),
    );
    part.assert_volume(2.0 - 0.8 * 0.8 * 1.9);
    let mut part = box_part();
    let base = json!({ "facesGeom": [top()], "thickness": "1 mm" });
    let mut outside = base.clone();
    outside["direction"] = json!("outside");
    part.add("shell", outside);
    assert!(part.volume() > 0.9, "the wall is outside the box");
    let mut part = box_part();
    part.assert_refused("shell", &base, "direction", json!("up"));
    part.assert_refused("shell", &base, "thickness", json!("-1 mm"));
    let wall = json!([{ "faceRef": "zz", "thickness": "2 mm" }]);
    part.assert_refused("shell", &base, "faceThicknesses", wall);
}

#[test]
fn a_body_moves_by_the_operations_in_their_sequence() {
    let mut part = box_part();
    let steps = json!([
        { "type": "rotateAboutLine", "point": [0.0, 0.0, 0.0], "dir": [0.0, 0.0, 1.0], "angle": "90 deg" },
        { "type": "freeDrag", "x": "50 mm" },
        { "type": "alongRay", "dir": [0.0, 0.0, 1.0], "dist": "10 mm" },
    ]);
    part.add("moveBody", json!({ "bodyIndex": 0, "operations": steps }));
    // (2, 0) turns to (0, 2) and moves to (5, 2); the middle of the edge is now at z = 2.
    let moved = json!({ "midpoint": [5.0, 2.0, 2.0], "direction": [0.0, 0.0, 1.0] });
    part.add("fillet", json!({ "edgesGeom": [moved], "radius": "1 mm" }));
    let base = json!({ "bodyIndex": 0 });
    let cases = [
        (
            "operations",
            json!([{ "type": "freeDrag", "angle": "9 deg" }]),
            "angle",
        ),
        ("operations", json!([{ "type": "jump" }]), "jump"),
        ("translation", json!([1.0, 2.0]), "translation"),
        ("bodyIndex", json!(7), "bodyIndex 7"),
    ];
    for (key, value, named) in cases {
        let mut args = base.clone();
        args[key] = value;
        let error = part.try_add("moveBody", args).unwrap_err();
        assert!(error.contains(named), "{error}");
    }
}

/// The pattern gave the body back without a change, and the feature stayed healthy (#4308).
#[test]
fn a_circular_pattern_of_a_blend_is_a_sick_feature() {
    for (kind, size) in [("chamfer", "distance"), ("fillet", "radius")] {
        let mut part = box_part();
        let edges = json!([vertical(1.0, 0.0)]);
        let blend = part.add(kind, json!({ "edgesGeom": edges, size: "1 mm" }));
        let args = json!({ "sourceFeatures": [blend["name"]], "count": 4 });
        let reply = part.try_add("patternCircular", args).unwrap();
        assert_eq!(reply["healthy"], false, "{kind}: {reply}");
        let reason = reply["reason"].as_str().unwrap();
        assert!(
            reason.contains("expected an extrusion or an emboss"),
            "{reason}"
        );
    }
}

#[test]
fn a_direct_edit_moves_one_face_and_keeps_the_others() {
    let mut part = box_part();
    let selector = serde_json::from_value(top()).unwrap();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let key = super::selection::face_at(&evaluated, &selector, "test").unwrap();
    let faces = [crate::kernel::body_queries::hex_key(&key)];
    let up = json!([0, 0, 1]);
    part.add(
        "directEdit",
        json!({ "operation": "move", "faceRefs": faces, "direction": up, "distance": "5 mm" }),
    );
    part.assert_volume(2.5);
}
