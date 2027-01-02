// SPDX-License-Identifier: GPL-2.0-only
//! A surface offset with a distance for each corner (#4405).

use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        test_args_fixture::{Fixture, fixture, selected, typed},
    },
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use serde_json::{Value, json};

const MIDDLE: [f64; 3] = [3.0, 3.0, 0.0];
const UP: [f64; 3] = [0.0, 0.0, 1.0];

fn part_with_surface() -> (Fixture, String, String) {
    let mut part = fixture();
    let body = part.add_surface(0.0, 0.0);
    let face = part.face(MIDDLE, UP);
    (part, face.trim_start_matches("face:").to_owned(), body)
}

fn args(surface: &str, distances: &Value) -> Value {
    json!({ "surfaceKeys": [surface], "distance": "0 mm", "cornerDistances": distances })
}

/// The heights in mm of the result over the corners in the order of the contract, and the middle.
fn heights(part: &Fixture) -> [f64; 5] {
    let PartFeatureDefinition::Surfacing(surface) = part.last() else {
        panic!("{:?}", part.last());
    };
    let surface = surface.with_current_sizes(part.doc.parameters());
    let SurfacingOperation::SurfaceOffset { base_surface, .. } = surface.operation() else {
        panic!("{:?}", surface.operation());
    };
    let made = surface.operation().build_patch().expect("an offset");
    let ((u0, u1), (v0, v1)) = (base_surface.u_domain(), base_surface.v_domain());
    let middle = [0.5 * (u0 + u1), 0.5 * (v0 + v1)];
    let places = [[u0, v0], [u1, v0], [u1, v1], [u0, v1], middle];
    places.map(|[u, v]| (made.eval(u, v)[2].abs() * 1e7).round() / 1e6)
}

#[test]
fn each_corner_has_its_distance_and_the_middle_has_the_mean() {
    let (mut part, surface, _) = part_with_surface();
    let distances = json!(["1 mm", "2 mm", "3 mm", "4 mm"]);
    part.add("surfaceOffset", args(&surface, &distances));
    assert_eq!(heights(&part), [1.0, 2.0, 3.0, 4.0, 2.5]);
    part.assert_panel_shows_all_inputs();
}

#[test]
fn the_panel_gives_the_four_distances() {
    let (mut part, _, body) = part_with_surface();
    let values = [("surfaces", selected([&body])), ("corner2", typed("7 mm"))];
    part.panel(Kind::VariableSurfaceOffset, &values);
    assert_eq!(heights(&part), [5.0, 7.0, 5.0, 5.0, 5.5]);
}

#[test]
fn an_edit_changes_one_corner() {
    let (mut part, surface, _) = part_with_surface();
    let distances = json!(["1 mm", "1 mm", "1 mm", "1 mm"]);
    let made = part.add("surfaceOffset", args(&surface, &distances));
    let scalars = json!([{ "index": 2, "value": "0.5" }]);
    let edit = json!({ "id": made["id"], "scalars": scalars });
    part.request(METHOD_FEATURES_EDIT, &edit).expect("an edit");
    assert_eq!(heights(&part), [1.0, 1.0, 5.0, 1.0, 2.0]);
}

#[test]
fn wrong_distances_are_refused_with_their_reason() {
    let (mut part, surface, _) = part_with_surface();
    let good = json!(["1 mm", "2 mm", "3 mm", "4 mm"]);
    let mut with_mode = args(&surface, &good);
    with_mode["offsetMode"] = json!("original");
    let mut with_distance = args(&surface, &good);
    with_distance["distance"] = json!("5 mm");
    let zero = json!({ "surfaceKeys": [surface], "distance": "0 mm" });
    let cases = [
        (args(&surface, &json!(["1 mm"])), "four lengths"),
        (
            args(&surface, &json!(["0 mm", "0 mm", "0 mm", "0 mm"])),
            "non-zero",
        ),
        (
            args(&surface, &json!(["1001 mm", "0 mm", "0 mm", "0 mm"])),
            "1000 mm",
        ),
        (with_mode, "offsetMode"),
        (with_distance, "distance"),
        (zero, "Offset distance must be non-zero"),
    ];
    for (args, reason) in cases {
        let refusal = part.try_add("surfaceOffset", args).expect_err("a refusal");
        assert!(refusal.contains(reason), "{reason}: {refusal}");
    }
}

/// The panel does not take a trimmed surface, and a request with one fails.
#[test]
fn a_trimmed_surface_is_refused() {
    let (mut part, surface, body) = part_with_surface();
    let slice = PartFeatureSlice::new(Kind::VariableSurfaceOffset);
    let refusal = |part: &mut Fixture, item: &str| {
        slice.pick_refusal(&mut part.doc, &mut part.eval, "surfaces", item)
    };
    assert_eq!(refusal(&mut part, &body), None);
    let points = json!([[3.0, -1.0, 0.0], [3.0, 7.0, 0.0]]);
    part.add(
        "keypointCurve",
        json!({ "shape": "line", "points": points }),
    );
    let tool = part.edge(MIDDLE);
    let trim = json!({ "targetFaceKey": surface, "toolRef": tool, "trimMode": "divide" });
    part.add("trim", trim);
    let kept = part.face([1.5, 3.0, 0.0], UP);
    let wanted = "Trimmed surfaces are not supported";
    assert_eq!(refusal(&mut part, &kept).as_deref(), Some(wanted));
    let distances = json!(["1 mm", "2 mm", "3 mm", "4 mm"]);
    let request = args(kept.trim_start_matches("face:"), &distances);
    let refused = part.try_add("surfaceOffset", request).expect_err("a trim");
    assert!(refused.contains(wanted), "{refused}");
}

#[test]
fn a_corner_follows_the_parameter_in_its_field() {
    let (mut part, _, body) = part_with_surface();
    let values = [("surfaces", selected([&body])), ("corner3", typed("9 mm"))];
    part.panel(Kind::VariableSurfaceOffset, &values);
    assert_eq!(part.shown("corner3"), typed("9 mm"));
    assert_eq!(super::corner_field("cornerDistances/2"), Some("corner3"));
    assert_eq!(super::corner_field("cornerDistances/4"), None);
}
