// SPDX-License-Identifier: GPL-2.0-only
//! Curve Planarize through its panel and its `features.add` arguments (#4405).
use super::{KIND_PLANARIZE, disabled};
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, OFF, chosen, fixture, selected},
    },
    surfacing::NurbsCurve3D,
    tolerances::STRICT_GEOMETRIC_TOL,
    vec3,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

const START: [f64; 3] = [0.0, 0.0, 0.0];
const END: [f64; 3] = [5.0, 0.0, 2.0];

/// A part with one curve that is not flat, and the selection of the curve.
fn with_curve(points: [&str; 4]) -> (Fixture, (&'static str, PanelValue)) {
    let mut part = fixture();
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    let id = part.doc.features().features().last().unwrap().id().0;
    (part, ("curve", selected([&format!("feature:{id}")])))
}

fn bent() -> (Fixture, (&'static str, PanelValue)) {
    with_curve(["0,0,0", "1,2,1", "3,-1,2", "5,0,2"])
}

fn curve(part: &Fixture) -> NurbsCurve3D {
    match part.last() {
        PartFeatureDefinition::Surfacing(made) => match made.operation() {
            SurfacingOperation::Curve3D { curve, .. } => curve.clone(),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// The largest distance of a control point from the plane through three of them.
fn assert_flat(curve: &NurbsCurve3D) {
    let points = &curve.control_points;
    let sides = [1, 2].map(|at| vec3::sub(points[at], points[0]));
    let normal = vec3::normalize(vec3::cross(sides[0], sides[1]), 1e-9).unwrap();
    for point in points {
        let height = vec3::dot(vec3::sub(*point, points[0]), normal).abs();
        assert!(height < STRICT_GEOMETRIC_TOL, "{height} cm at {point:?}");
    }
}

fn end_gap(flat: &NurbsCurve3D) -> f64 {
    let ends = [flat.domain().0, flat.domain().1].map(|at| flat.eval(at));
    vec3::dist(ends[0], START).max(vec3::dist(ends[1], END))
}

#[test]
fn locked_ends_keep_their_places_and_free_ends_do_not() {
    let (mut part, source) = bent();
    let before = part.clone_of();
    part.panel(Kind::PlanarizeCurve, std::slice::from_ref(&source));
    assert_flat(&curve(&part));
    assert!(end_gap(&curve(&part)) < STRICT_GEOMETRIC_TOL);
    part = before;
    part.panel(Kind::PlanarizeCurve, &[source, ("lockEnds", OFF)]);
    assert_flat(&curve(&part));
    assert!(end_gap(&curve(&part)) > 0.01);
}

#[test]
fn a_principal_plane_and_a_view_give_the_normal() {
    let (mut part, source) = bent();
    let axis = ("projection", chosen("Axis"));
    let yz = ("principalPlane", chosen("YZ"));
    let before = part.clone_of();
    part.panel(Kind::PlanarizeCurve, &[source.clone(), axis, yz]);
    let same_x = |points: &[[f64; 3]]| points.iter().all(|p| (p[0] - points[0][0]).abs() < 1e-12);
    assert!(same_x(&curve(&part).control_points));
    assert_eq!(part.shown("principalPlane"), chosen("YZ"));
    part = before;
    let view = ("projection", chosen("View"));
    let along_x = ("viewDirection", PanelValue::Text("2,0,0".into()));
    part.panel(Kind::PlanarizeCurve, &[source, view, along_x]);
    assert!(same_x(&curve(&part).control_points));
    assert_eq!(part.shown("projection"), chosen("View"));
}

#[test]
fn a_work_plane_gives_the_place_of_the_flat_curve() {
    let (mut part, source) = bent();
    let plane = ("plane", selected(["origin/plane/xy"]));
    let given = ("projection", chosen("User Defined Plane"));
    part.assert_panel_refused(
        Kind::PlanarizeCurve,
        &[source.clone(), given.clone()],
        "plane",
    );
    part.panel(Kind::PlanarizeCurve, &[source, given, plane]);
    assert!(curve(&part).control_points.iter().all(|p| p[2] == 0.0));
}

#[test]
fn the_source_stays_only_with_keep_originals() {
    let (mut part, source) = bent();
    let before = part.clone_of();
    part.panel(Kind::PlanarizeCurve, std::slice::from_ref(&source));
    assert_eq!(part.body_count(), 2);
    part = before;
    part.panel(Kind::PlanarizeCurve, &[source, ("keepOriginals", OFF)]);
    assert_eq!(part.body_count(), 1);
    assert_eq!(part.shown("keepOriginals"), OFF);
}

#[test]
fn a_curve_along_the_normal_would_collapse() {
    let (mut part, source) = with_curve(["1,2,0", "1,2,1", "1,2,2", "1,2,5"]);
    let axis = ("projection", chosen("Axis"));
    part.assert_panel_refused(
        Kind::PlanarizeCurve,
        &[source, axis],
        "curve would collapse",
    );
}

#[test]
fn an_argument_of_another_projection_is_refused() {
    let (mut part, _) = bent();
    let id = part.doc.features().features().last().unwrap().id().0;
    let base =
        json!({ "curve": { "featureId": id }, "projection": "axis", "principalPlane": "xy" });
    part.assert_refused(KIND_PLANARIZE, &base, "lockEnds", json!(true));
    part.assert_refused(KIND_PLANARIZE, &base, "projection", json!("side"));
    part.assert_refused(KIND_PLANARIZE, &base, "keepOriginals", json!("no"));
}

#[test]
fn fields_without_effect_are_disabled() {
    let of = |projection| disabled(&[("projection".into(), chosen(projection))].into());
    assert_eq!(disabled(&Default::default()), ["principalPlane"]);
    assert_eq!(of("Axis"), ["lockEnds"]);
    assert_eq!(of("View"), ["principalPlane", "lockEnds"]);
}
