// SPDX-License-Identifier: GPL-2.0-only
//! Non-p Scale and Rotational Scale through their panels (#4405).
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    vec3,
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use serde_json::json;

/// The two corners of each body, in the sequence of the features.
fn boxes(part: &mut Fixture) -> Vec<[[f64; 3]; 2]> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let bodies = evaluated.evaluation().ordered_body_slots();
    let corners = bodies.map(|(_, body)| {
        let [x, y, z, a, b, c] = body.bounding_box(scope, guid).unwrap();
        [[x, y, z], [a, b, c]]
    });
    corners.collect()
}

fn assert_boxes(part: &mut Fixture, expected: &[[[f64; 3]; 2]]) {
    let found = boxes(part);
    let pairs = found.iter().flatten().zip(expected.iter().flatten());
    let gap = pairs.map(|(a, b)| vec3::dist(*a, *b)).fold(0.0, f64::max);
    assert!(
        found.len() == expected.len() && gap < 1e-6, // tol:display bounding boxes have a margin
        "{found:?} != {expected:?}"
    );
}

/// A surface cube with a side of 1 cm.
fn cube() -> (Fixture, String) {
    let mut part = fixture();
    let size = json!({ "shape": "cube", "width": "1 cm", "depth": "1 cm", "height": "1 cm" });
    let made = part.add("surfacePrimitive", size);
    let object = format!("body:{}", made["id"]);
    (part, object)
}

#[test]
fn a_cube_gets_another_size_along_each_axis_in_its_place() {
    let (mut part, object) = cube();
    let [low, high] = boxes(&mut part)[0];
    let values = [
        ("objects", selected([object.as_str()])),
        ("scaleX", typed("2")),
        ("scaleZ", typed("0.5")),
    ];
    part.panel(Kind::AxisScale, &values);
    let sized = |at: [f64; 3]| [at[0] * 2.0, at[1], at[2] * 0.5];
    assert_boxes(&mut part, &[[sized(low), sized(high)]]);
    assert_eq!(part.shown("scaleX"), typed("2"));
    assert_eq!(part.shown("scaleY"), typed("1"));
}

#[test]
fn a_pivot_keeps_its_place() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    let values = [
        ("objects", selected([patch.as_str()])),
        ("pivot", selected(["fixed:6,6,0"])),
        ("scaleX", typed("0.5")),
    ];
    part.panel(Kind::AxisScale, &values);
    assert_boxes(&mut part, &[[[3.0, 0.0, 0.0], [6.0, 6.0, 0.0]]]);
    assert_eq!(part.shown("pivot"), selected(["fixed:6,6,0"]));
}

/// The part of a name that does not tell the feature.
fn payload(key: &str) -> Vec<u8> {
    let bytes = crate::kernel::body_queries::decode_hex_key(key).unwrap();
    let name = crate::identity::ReferenceEnvelope::decode(&bytes).unwrap();
    name.payload.to_vec()
}

/// A tool that used an edge before the scale finds the same edge after it.
#[test]
fn a_negative_scale_makes_the_image_and_keeps_the_names_of_the_edges() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    let far = part.edge([6.0, 3.0, 0.0]);
    let values = [
        ("objects", selected([patch.as_str()])),
        ("scaleX", typed("-1")),
    ];
    part.panel(Kind::AxisScale, &values);
    assert_boxes(&mut part, &[[[-6.0, 0.0, 0.0], [0.0, 6.0, 0.0]]]);
    let image = part.edge([-6.0, 3.0, 0.0]);
    assert_eq!(payload(&far), payload(&image));
}

#[test]
fn a_rotational_scale_turns_and_grows_in_its_plane_only() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 2.0);
    let values = [
        ("objects", selected([patch.as_str()])),
        ("factor", typed("1.5")),
        ("angle", typed("90 deg")),
    ];
    part.panel(Kind::RotationalScale, &values);
    assert_boxes(&mut part, &[[[-9.0, 0.0, 2.0], [0.0, 9.0, 2.0]]]);
    assert_eq!(part.shown("factor"), typed("1.5"));
    assert_eq!(part.shown("angle"), typed("90 deg"));
    assert_eq!(part.shown("plane"), chosen("XY"));
}

/// A tool for curves reads the changed curve.
#[test]
fn a_curve_gets_another_size_and_a_later_tool_follows_it() {
    let mut part = fixture();
    let points = [
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [2.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
    ];
    let made = part.add("cvCurve", json!({ "points": points }));
    let curve = json!({ "featureId": made["id"] });
    let args = json!({ "source": curve, "factor": "2" });
    let scaled = part.add("rotationalScale", args);
    assert_eq!(part.body_count(), 1);
    let width = boxes(&mut part)[0][1][0];
    assert!((width - 6.0).abs() < 1e-5, "{width}"); // tol:display
    let curve = json!({ "featureId": scaled["id"] });
    part.add(
        "editCurve",
        json!({ "curve": curve, "operation": "rebuild", "degree": 3, "spans": 1 }),
    );
    let width = boxes(&mut part)[0][1][0];
    assert!((width - 6.0).abs() < 1e-2, "{width}"); // tol:display
}

/// The factor of a copy is a power, thus each copy grows by the same factor.
#[test]
fn divisions_make_copies_between_the_start_and_the_end() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    let values = [
        ("objects", selected([patch.as_str()])),
        ("inputType", chosen("Number Of Divisions")),
        ("divisions", typed("2")),
        ("factor", typed("4")),
    ];
    part.try_panel(Kind::RotationalScale, &values).unwrap();
    let mut sizes: Vec<f64> = boxes(&mut part).iter().map(|it| it[1][0].round()).collect();
    sizes.sort_by(f64::total_cmp);
    assert_eq!(sizes, [12.0, 24.0]);
}

#[test]
fn an_edit_starts_from_the_source_again() {
    let (mut part, object) = cube();
    let before = boxes(&mut part);
    let values = [
        ("objects", selected([object.as_str()])),
        ("scaleX", typed("3")),
    ];
    part.panel(Kind::AxisScale, &values);
    let id = part.doc.features().features().last().unwrap().id();
    let change = json!({ "id": id.0, "args": { "scale": ["1", "1", "1"] } });
    part.request(METHOD_FEATURES_EDIT, &change).unwrap();
    assert_boxes(&mut part, &before);
}

#[test]
fn a_scale_of_zero_and_a_wrong_number_of_divisions_are_refused() {
    let (mut part, object) = cube();
    let object = ("objects", selected([object.as_str()]));
    for field in ["scaleX", "scaleY", "scaleZ"] {
        let values = [object.clone(), (field, typed("0"))];
        part.try_panel(Kind::AxisScale, &values).unwrap_err();
    }
    let values = [
        object,
        ("inputType", chosen("Number Of Divisions")),
        ("divisions", typed("1")),
    ];
    part.try_panel(Kind::RotationalScale, &values).unwrap_err();
    assert_eq!(part.body_count(), 1);
}

/// The line goes to the far side of the cube, from the pivot at a corner.
#[test]
fn the_size_is_a_line_from_the_pivot_to_the_far_side() {
    let (mut part, object) = cube();
    let [low, high] = boxes(&mut part)[0];
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let pivot = format!("fixed:{},{},{}", low[0], low[1], low[2]);
    let values = [
        ("objects", selected([object.as_str()])),
        ("pivot", selected([pivot.as_str()])),
        ("factor", typed("1.5")),
    ];
    let values = values.map(|(id, value)| (id.to_owned(), value));
    let values = values.into_iter().collect();
    let lines = evaluated.distance_handles(&part.doc, "Surface.RotationalScale", &values);
    let [line] = lines.try_into().expect("one line");
    assert_eq!((line.field, line.direction), ("factor", [1.0, 0.0, 0.0]));
    assert!(vec3::dist(line.base, low) < 1e-6, "{line:?}"); // tol:display
    let side = high[0] - low[0];
    assert!((line.length - 1.5 * side).abs() < 1e-6, "{line:?}"); // tol:display
    assert!((line.length * line.ratio - 1.5).abs() < 1e-9, "{line:?}"); // tol:metric
    assert_eq!(line.word(), "Scale ");
}

/// The end of the line goes to the place to which the end of the object goes, in each plane.
#[test]
fn the_line_turns_as_the_object_does() {
    for (plane, far) in [("XY", [2, 0, 0]), ("XZ", [2, 0, 0]), ("YZ", [0, 2, 0])] {
        let mut part = fixture();
        let made = json!({ "shape": "line", "points": [[0, 0, 0], far] });
        let made = part.add("keypointCurve", made);
        let object = format!("body:{}", made["id"]);
        let values = [
            ("objects", selected([object.as_str()])),
            ("factor", typed("1.5")),
            ("angle", typed("90 deg")),
            ("plane", chosen(plane)),
        ];
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        let shown = values.clone().map(|(id, value)| (id.to_owned(), value));
        let shown = shown.into_iter().collect();
        let line = evaluated.distance_handles(&part.doc, "Surface.RotationalScale", &shown);
        let end = vec3::scale(line[0].direction, line[0].length);
        part.panel(Kind::RotationalScale, &values);
        let corners = [end.map(|at| at.min(0.0)), end.map(|at| at.max(0.0))];
        assert_boxes(&mut part, &[corners]);
    }
}

/// A plane that is turned about Z by 90 degrees has its X axis along the Y axis of the part.
#[test]
fn a_construction_plane_gives_the_axes_of_the_scale() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    let plane = json!({
        "kind": "fixed-frame", "origin": [1, 1, 0], "xaxis": [0, 1, 0], "yaxis": [-1, 0, 0],
    });
    part.request("workPlanes.create", &plane).unwrap();
    let plane = part.doc.features().features().last().unwrap().id().0;
    let plane = format!("plane/{plane}");
    let values = [
        ("objects", selected([patch.as_str()])),
        ("scaleX", typed("2")),
        ("axisPlane", selected([plane.as_str()])),
    ];
    part.panel(Kind::AxisScale, &values);
    assert_boxes(&mut part, &[[[0.0, 0.0, 0.0], [6.0, 12.0, 0.0]]]);
    assert_eq!(part.shown("axisPlane"), selected([plane.as_str()]));
    assert_eq!(part.shown("scaleX"), typed("2"));
}

#[test]
fn a_scale_along_an_absent_plane_is_refused() {
    let (mut part, object) = cube();
    let values = [
        ("objects", selected([object.as_str()])),
        ("axisPlane", selected(["plane/99"])),
    ];
    let refused = part.try_panel(Kind::AxisScale, &values).unwrap_err();
    assert!(refused.to_string().contains("plane/99"), "{refused}");
}

/// Move Bodies replaces the surface or the curve, and a scale then reads the moved one.
#[test]
fn a_moved_surface_and_a_moved_curve_get_another_size() {
    for is_curve in [false, true] {
        let mut part = fixture();
        if is_curve {
            part.add(
                "cvCurve",
                json!({ "points": [[0, 0, 0], [2, 3, 0], [4, 3, 0], [6, 0, 0]] }),
            );
        } else {
            part.add_surface(0.0, 0.0);
        }
        let step = json!({ "type": "freeDrag", "x": "1 cm", "y": "0 cm", "z": "0 cm" });
        let moved = part.add("moveBody", json!({ "bodyIndex": 0, "operations": [step] }));
        let [low, high] = boxes(&mut part)[0];
        let object = format!("body:{}", moved["id"]);
        let values = [
            ("objects", selected([object.as_str()])),
            ("scaleX", typed("2")),
        ];
        part.panel(Kind::AxisScale, &values);
        // The pivot moved with the object to X = 1.
        let sized = |at: [f64; 3]| [1.0 + (at[0] - 1.0) * 2.0, at[1], at[2]];
        assert_boxes(&mut part, &[[sized(low), sized(high)]]);
    }
}
