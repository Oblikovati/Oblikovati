// SPDX-License-Identifier: GPL-2.0-only
//! The dress-up kinds use the edges, the faces, and the sizes that the caller gives (#4308).
use super::test_args_fixture::{Fixture, fixture};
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

/// The three rounds have 3 different radii, and one more face closes the corner.
#[test]
fn edge_sets_of_a_fillet_can_have_a_common_corner() {
    let mut part = box_part();
    let sets = [
        ([1.0, 0.0, 1.0], "0.3 mm"),
        ([1.5, 0.0, 2.0], "0.5 mm"),
        ([1.0, 0.5, 2.0], "0.8 mm"),
    ]
    .map(|(at, radius)| json!({ "edgeRefs": [part.edge(at)], "radius": radius }));
    part.add("fillet", json!({ "edgeSets": sets }));
    let removed = 2.0 - part.volume();
    let rounds = CORNER * (2.0 * 0.0009 + 0.0025 + 0.0064);
    assert!(
        (removed - rounds).abs() < 0.05 * rounds,
        "{removed} {rounds}"
    );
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
        ("crossSection", json!("bezier")),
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
fn a_fillet_builds_conic_and_g2_sections_and_refuses_bad_rho() {
    let volume_for = |extra: serde_json::Value| {
        let mut part = box_part();
        let mut args = json!({ "edgesGeom": [vertical(1.0, 0.0)], "radius": "2 mm" });
        for (k, v) in extra.as_object().unwrap() {
            args[k] = v.clone();
        }
        part.add("fillet", args);
        part.volume()
    };
    let arc = volume_for(json!({ "crossSection": "arc" }));
    let conic_low = volume_for(json!({ "crossSection": "conic", "rho": 0.25 }));
    let conic_high = volume_for(json!({ "crossSection": "conic", "rho": 0.75 }));
    let g2 = volume_for(json!({ "crossSection": "g2" }));
    assert!(conic_low < conic_high, "low={conic_low} high={conic_high}");
    assert!((g2 - arc).abs() > 1e-4, "g2={g2} arc={arc}");
    let mut part = box_part();
    let bad = json!({
        "edgesGeom": [vertical(1.0, 0.0)], "radius": "2 mm",
        "crossSection": "conic", "rho": 1.0,
    });
    assert!(part.try_add("fillet", bad).unwrap_err().contains("rho"));
}

#[test]
fn a_fillet_corner_setback_applies_to_three_edges_meeting_at_a_corner() {
    use crate::feature::{
        fillet::FilletDefinition,
        fillet_options::{FilletCornerSetback, FilletMode, FilletOptions},
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    };
    let mut part = box_part();
    let eval = part.eval.evaluate(&mut part.doc).unwrap();
    let body = eval.evaluation().ordered_bodies().next().unwrap();
    let (scope, guid) = (eval.scope(), eval.document_guid());
    let body_key = body.body_reference_key(scope, guid).unwrap().to_vec();
    let corner = body
        .subentity_reference_keys(scope, guid)
        .unwrap()
        .into_iter()
        .find(|k| {
            body.resolve_topology_point(scope, guid, k).is_ok_and(|p| {
                (p[0] - 1.0).abs() < 1e-4 && p[1].abs() < 1e-4 && (p[2] - 2.0).abs() < 1e-4
            })
        })
        .expect("corner vertex at (1, 0, 2)");
    let edges: Vec<Vec<u8>> = [[1.0, 0.0, 1.0], [1.5, 0.0, 2.0], [1.0, 0.5, 2.0]]
        .into_iter()
        .map(|pt| super::wire_helpers::dto::decode_wire_ref(&part.edge(pt), "edge").unwrap())
        .collect();
    let options = FilletOptions {
        mode: FilletMode::CornerSetback,
        corner_setback: Some(FilletCornerSetback {
            vertex: corner,
            minimal: false,
            distances: vec![DatumLength::Constant(0.25)],
        }),
        ..FilletOptions::default()
    };
    let def =
        FilletDefinition::new_with_options(body_key, edges, DatumLength::Constant(0.1), options)
            .unwrap();
    part.doc
        .append_feature(
            "SetbackFillet",
            PartFeatureDefinition::Fillet(Box::new(def)),
        )
        .unwrap();
    assert!(part.volume() < 2.0 && part.volume() > 1.9);
}

#[test]
fn a_face_fillet_rounds_shared_edges_by_radius_and_by_chord_width() {
    let mut by_radius = box_part();
    let face_a = by_radius
        .face([1.0, 0.5, 1.0], [-1.0, 0.0, 0.0])
        .strip_prefix("face:")
        .unwrap()
        .to_owned();
    let face_b = by_radius
        .face([1.5, 0.0, 1.0], [0.0, -1.0, 0.0])
        .strip_prefix("face:")
        .unwrap()
        .to_owned();
    by_radius.add(
        "fillet",
        json!({
            "faceRefsA": [face_a],
            "faceRefsB": [face_b],
            "radius": "2 mm",
            "tangentPropagation": false,
        }),
    );
    let expected = 2.0 - 2.0 * (1.0 - std::f64::consts::FRAC_PI_4) * 0.04;
    by_radius.assert_volume(expected);

    let mut by_width = box_part();
    let fa = by_width
        .face([1.0, 0.5, 1.0], [-1.0, 0.0, 0.0])
        .strip_prefix("face:")
        .unwrap()
        .to_owned();
    let fb = by_width
        .face([1.5, 0.0, 1.0], [0.0, -1.0, 0.0])
        .strip_prefix("face:")
        .unwrap()
        .to_owned();
    let width_mm = 2.0 * std::f64::consts::SQRT_2;
    by_width.add(
        "fillet",
        json!({
            "faceRefsA": [fa],
            "faceRefsB": [fb],
            "width": format!("{width_mm} mm"),
            "tangentPropagation": false,
        }),
    );
    by_width.assert_volume(expected);
}

#[test]
fn a_fillet_wire_corner_setback_builds_from_vertex_and_distances() {
    let mut part = box_part();
    let eval = part.eval.evaluate(&mut part.doc).unwrap();
    let body = eval.evaluation().ordered_bodies().next().unwrap();
    let (scope, guid) = (eval.scope(), eval.document_guid());
    let corner = body
        .subentity_reference_keys(scope, guid)
        .unwrap()
        .into_iter()
        .find(|k| {
            body.resolve_topology_point(scope, guid, k).is_ok_and(|p| {
                (p[0] - 1.0).abs() < 1e-4 && p[1].abs() < 1e-4 && (p[2] - 2.0).abs() < 1e-4
            })
        })
        .expect("corner vertex at (1, 0, 2)");
    let vertex_hex = crate::kernel::body_queries::hex_key(&corner);
    let edges: Vec<String> = [[1.0, 0.0, 1.0], [1.5, 0.0, 2.0], [1.0, 0.5, 2.0]]
        .into_iter()
        .map(|pt| part.edge(pt))
        .collect();
    part.add(
        "fillet",
        json!({
            "edgeRefs": edges,
            "radius": "1 mm",
            "tangentPropagation": false,
            "cornerSetback": {
                "vertexRef": vertex_hex,
                "minimal": false,
                "distances": ["2.5 mm"],
            },
        }),
    );
    assert!(part.volume() < 2.0 && part.volume() > 1.9);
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

/// Four turns of 90 deg about the middle of the box give each vertical edge the blend (#4425).
#[test]
fn a_circular_pattern_repeats_a_blend_on_the_other_edges() {
    let removed = [
        ("chamfer", "distance", 0.01),
        (
            "fillet",
            "radius",
            2.0 * (1.0 - std::f64::consts::FRAC_PI_4) * 0.01,
        ),
    ];
    for (kind, size, each) in removed {
        let mut part = box_part();
        let edges = json!([vertical(1.0, 0.0)]);
        let blend = part.add(kind, json!({ "edgesGeom": edges, size: "1 mm" }));
        let sources = json!([blend["name"]]);
        let args = json!({ "sourceFeatures": sources, "count": 4, "axisPoint": [1.5, 0.5, 0.0] });
        part.add("patternCircular", args);
        part.assert_volume(2.0 - 4.0 * each);
    }
}

#[test]
fn a_pattern_of_a_blend_refuses_a_place_without_an_edge_and_an_unequal_bevel() {
    let reason = |bevel: Value, pattern: &str, place: Value| {
        let mut part = box_part();
        let mut args = bevel;
        args["edgesGeom"] = json!([vertical(1.0, 0.0)]);
        let blend = part.add("chamfer", args);
        let mut args = place;
        args["sourceFeatures"] = json!([blend["name"]]);
        let reply = part.try_add(pattern, args).unwrap();
        assert_eq!(reply["healthy"], false, "{reply}");
        reply["reason"].as_str().unwrap().to_owned()
    };
    let equal = json!({ "distance": "1 mm" });
    let away = reason(equal, "patternCircular", json!({ "count": 4 }));
    assert!(away.contains("occurrence 2: found 0 edges"), "{away}");
    let unequal = json!({ "distance": "1 mm", "distance2": "2 mm", "chamferType": "twoDistances" });
    let turn = json!({ "count": 4, "axisPoint": [1.5, 0.5, 0.0] });
    let grid = json!({ "countX": 2, "stepX": [0.5, 0.0, 0.0] });
    for (pattern, place) in [("patternCircular", turn), ("patternRectangular", grid)] {
        let error = reason(unequal.clone(), pattern, place);
        assert!(error.contains("expected EqualDistance"), "{error}");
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

#[test]
fn direct_edit_supports_non_uniform_scale_and_rotate_coordinate_mode() {
    let mut part = box_part();
    let base = json!({ "operation": "scale", "scale": 2.0, "scaleMode": "non-uniform", "scaleX": 1.0, "scaleY": 2.0, "scaleZ": 2.0 });
    let added = part.add("directEdit", base);
    assert_eq!(added["name"], "Direct Edit1");
    part.assert_volume(8.0);
    let rot = json!({
        "operation": "rotate",
        "axisPoint": [0.0, 0.0, 0.0],
        "axisDir": [0.0, 0.0, 1.0],
        "angle": "45 deg",
        "coordinate": "local"
    });
    part.add("directEdit", rot);
    part.assert_volume(8.0);
}
