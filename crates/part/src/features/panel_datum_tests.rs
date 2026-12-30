// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the work planes, axes, and points make real datums (#4308).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, chosen, fixture, identity_in, selected, typed},
};
use oblikovati_api::wire::{METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_REDEFINE};
use serde_json::{Value, json};

const XY: &str = "origin/plane/xy";
const X: &str = "origin/axis/x";
const Y: &str = "origin/axis/y";
const CENTER: &str = "origin/point/center";

impl Fixture {
    fn datum(&mut self, kind: Kind, values: &[(&str, oblikovati_command_core::PanelValue)]) -> u64 {
        identity_in(&self.panel(kind, values))
    }

    fn assert_plane(&mut self, normal: [f64; 3], offset: f64) {
        let id = self.doc.features().features().last().unwrap().id();
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let plane = part.datum_plane(id).unwrap();
        let dot = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let shown = (plane.normal(), plane.recipe().origin);
        assert!(
            (dot(plane.normal(), normal) - 1.0).abs() < 1e-9,
            "{shown:?}"
        );
        assert!(
            (dot(plane.recipe().origin, normal) - offset).abs() < 1e-9,
            "{shown:?}"
        );
    }

    fn call(&mut self, method: &str, body: Value) -> Result<Value, String> {
        let (doc, eval) = (&mut self.doc, &mut self.eval);
        let reply = PartFeatureSlice::dispatch_wire(doc, eval, method, &body.to_string());
        let reply = reply.map_err(|cause| cause.to_string())?;
        Ok(serde_json::from_str(&reply).unwrap())
    }

    /// A work point at (0, 0, 3) cm.
    fn high_point(&mut self) -> String {
        let id = self.datum(Kind::WorkPointCoordinates, &[("z", typed("30 mm"))]);
        format!("point/{id}")
    }
}

#[test]
fn an_offset_plane_goes_to_the_two_sides_of_a_plane_or_a_face() {
    let mut part = fixture();
    let mut values = vec![("base_plane", selected([XY])), ("distance", typed("5 mm"))];
    part.datum(Kind::WorkPlaneOffset, &values);
    part.assert_plane([0.0, 0.0, 1.0], 0.5);
    values.push(("direction", chosen("Flip")));
    part.datum(Kind::WorkPlaneOffset, &values);
    part.assert_plane([0.0, 0.0, 1.0], -0.5);
    part.add_box();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    part.datum(Kind::WorkPlaneOffset, &[("base_plane", selected([&top]))]);
    part.assert_plane([0.0, 0.0, 1.0], 3.0);
}

#[test]
fn an_angle_plane_turns_in_the_two_directions() {
    let mut part = fixture();
    let refs = [("axis", selected([X])), ("base_plane", selected([XY]))];
    let half = 0.5f64.sqrt();
    let [axis, base] = refs;
    let mut values = vec![axis, base];
    part.datum(Kind::WorkPlaneAtAngleAboutAxis, &values);
    part.assert_plane([0.0, -1.0, 0.0], 0.0);
    values.push(("angle", typed("45 deg")));
    part.datum(Kind::WorkPlaneAtAngleAboutAxis, &values);
    part.assert_plane([0.0, -half, half], 0.0);
    values.push(("direction", chosen("Clockwise")));
    part.datum(Kind::WorkPlaneAtAngleAboutAxis, &values);
    part.assert_plane([0.0, half, half], 0.0);
}

#[test]
fn a_plane_goes_through_the_selected_points_and_axes() {
    let mut part = fixture();
    let high = part.high_point();
    let base = [("base_plane", selected([XY])), ("point", selected([&high]))];
    part.datum(Kind::WorkPlaneParallelThroughPoint, &base);
    part.assert_plane([0.0, 0.0, 1.0], 3.0);
    let line = [("axis", selected([X])), ("point", selected([&high]))];
    part.datum(Kind::WorkPlaneNormalToAxis, &line);
    part.assert_plane([1.0, 0.0, 0.0], 0.0);
    part.datum(Kind::WorkPlaneLineThroughPoint, &line);
    part.datum(Kind::WorkPlaneThroughTwoAxes, &[("axes", selected([X, Y]))]);
    part.assert_plane([0.0, 0.0, 1.0], 0.0);
    let flipped = [("axes", selected([X, Y])), ("normal", chosen("Flip"))];
    part.datum(Kind::WorkPlaneThroughTwoAxes, &flipped);
    part.assert_plane([0.0, 0.0, -1.0], 0.0);
}

#[test]
fn three_points_make_a_plane_and_two_points_make_an_axis() {
    let mut part = fixture();
    let high = part.high_point();
    let side = part.datum(Kind::WorkPointCoordinates, &[("x", typed("1 cm"))]);
    let side = format!("point/{side}");
    let points = ("points", selected([CENTER, &side, &high]));
    part.datum(
        Kind::WorkPlaneThroughThreePoints,
        std::slice::from_ref(&points),
    );
    part.assert_plane([0.0, -1.0, 0.0], 0.0);
    part.datum(
        Kind::WorkPlaneThroughThreePoints,
        &[points, ("normal", chosen("Flip"))],
    );
    part.assert_plane([0.0, 1.0, 0.0], 0.0);
    let ends = ("points", selected([CENTER, &high]));
    part.datum(
        Kind::WorkAxisThroughPoints,
        &[ends, ("direction", chosen("Flip"))],
    );
    let id = part.doc.features().features().last().unwrap().id();
    let axis = part.eval.evaluate(&mut part.doc).unwrap().datum_axis(id);
    assert_eq!(axis.unwrap().direction(), [0.0, 0.0, -1.0]);
    let reference = [("reference", selected([&high]))];
    part.datum(Kind::WorkPointAtReference, &reference);
}

#[test]
fn a_work_axis_has_a_named_or_a_custom_direction() {
    let mut part = fixture();
    let mut direction = |values: &[(&str, _)]| {
        let id = part.datum(Kind::WorkAxisLine, values);
        let id = crate::feature::FeatureId(id);
        let line = part.eval.evaluate(&mut part.doc).unwrap().datum_axis(id);
        line.unwrap().direction()
    };
    assert_eq!(direction(&[]), [0.0, 0.0, 1.0]);
    assert_eq!(
        direction(&[("axis_direction", chosen("Y"))]),
        [0.0, 1.0, 0.0]
    );
    let custom = [
        ("axis_direction", chosen("Custom")),
        ("direction_x", typed("3")),
        ("direction_z", typed("4")),
    ];
    assert_eq!(direction(&custom), [0.6, 0.0, 0.8]);
}

#[test]
fn a_datum_panel_refuses_a_selection_that_it_cannot_use() {
    let mut part = fixture();
    part.assert_panel_refused(Kind::WorkPlaneOffset, &[], "one selected item");
    let two = [("points", selected([CENTER, CENTER]))];
    part.assert_panel_refused(Kind::WorkPlaneThroughThreePoints, &two, "3 point refs");
    let same = [("points", selected([CENTER, CENTER]))];
    part.assert_panel_refused(Kind::WorkAxisThroughPoints, &same, "");
}

#[test]
fn a_plane_request_with_an_unusable_value_is_refused() {
    let mut part = fixture();
    let base = json!({ "kind": "plane-offset", "refs": [XY], "offset": "5 mm" });
    for (key, value) in [
        ("offset", json!("")),
        ("offset", json!("five")),
        ("refs", json!([])),
        ("construction", json!(true)),
        ("quadrant", json!([1.0, 0.0, 0.0])),
    ] {
        let mut request = base.clone();
        request[key] = value;
        let made = part.call(METHOD_WORK_PLANES_CREATE, request);
        assert!(made.is_err(), "{key}: {made:?}");
    }
    assert!(part.doc.features().features().is_empty());
}

#[test]
fn a_redefined_plane_gets_a_new_number_and_a_new_reference() {
    let mut part = fixture();
    let base = json!({ "kind": "plane-offset", "refs": [XY], "offset": "5 mm" });
    let index = part.call(METHOD_WORK_PLANES_CREATE, base).unwrap()["index"].clone();
    let mut redefine = |change: Value| {
        let mut request = change;
        request["index"] = index.clone();
        part.call(METHOD_WORK_PLANES_REDEFINE, request)
    };
    let slot = json!([{ "slot": 0, "ref": "origin/plane/yz" }]);
    let number = json!([{ "index": 0, "value": "20 mm" }]);
    redefine(json!({ "repick": slot, "scalars": number })).unwrap();
    for refused in [
        json!({ "repick": [{ "slot": 1, "ref": XY }] }),
        json!({ "scalars": [{ "index": 1, "value": "1" }] }),
        json!({ "size": [[0.0, 0.0, 0.0]] }),
    ] {
        assert!(redefine(refused.clone()).is_err(), "{refused}");
    }
    part.assert_plane([1.0, 0.0, 0.0], 2.0);
}
