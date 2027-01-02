// SPDX-License-Identifier: GPL-2.0-only
//! The trim and the offsets of Edit Curve through its panel (#4405).
use super::is_shown;
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::{
        PartFeatureKind as Kind,
        spec::InitialPanelValues,
        test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
    },
    surfacing::NurbsCurve3D,
    vec3,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

type Field = (&'static str, PanelValue);

fn newest(part: &Fixture) -> String {
    let id = part.doc.features().features().last().unwrap().id().0;
    format!("feature:{id}")
}

pub(super) fn curve(part: &mut Fixture, points: [&str; 4]) -> PanelValue {
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    selected([newest(part).as_str()])
}

/// A line of 4 cm along X, and a line that crosses it at 1 cm.
fn crossed() -> (Fixture, [Field; 3]) {
    let mut part = fixture();
    let line = curve(&mut part, ["0,0,0", "1,0,0", "3,0,0", "4,0,0"]);
    let cutter = curve(&mut part, ["1,-1,0", "1,0,0", "1,1,0", "1,2,0"]);
    let picks = [
        ("curve", line),
        ("operation", chosen("Trim")),
        ("cutter", cutter),
    ];
    (part, picks)
}

fn with(picks: &[Field], more: &[Field]) -> Vec<Field> {
    [picks, more].concat()
}

fn made(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.last() {
        PartFeatureDefinition::Surfacing(made) => made,
        other => panic!("{other:?}"),
    }
}

fn ends(part: &Fixture) -> [[f64; 3]; 2] {
    let SurfacingOperation::Curve3D { curve, .. } = made(part).operation() else {
        panic!("expected a curve");
    };
    let (start, end) = NurbsCurve3D::domain(curve);
    [curve.eval(start), curve.eval(end)]
}

fn assert_ends(part: &Fixture, wanted: [[f64; 3]; 2]) {
    let read = ends(part);
    let is_same = |i: usize| vec3::dist(read[i], wanted[i]) < 1e-6;
    assert!(is_same(0) && is_same(1), "{read:?}, expected {wanted:?}");
}

#[test]
fn a_trim_keeps_the_start_and_the_original() {
    let (mut part, picks) = crossed();
    part.panel(Kind::EditCurve, &picks);
    assert_ends(&part, [[0.0; 3], [1.0, 0.0, 0.0]]);
    assert_eq!(part.body_count(), 3);
    assert_eq!(part.shown("operation"), chosen("Trim"));
    assert_eq!(part.shown("keepOriginals"), ON);
}

#[test]
fn a_trim_of_the_start_can_replace_the_original() {
    let (mut part, picks) = crossed();
    let more = [("keep", chosen("End")), ("keepOriginals", OFF)];
    part.panel(Kind::EditCurve, &with(&picks, &more));
    assert_ends(&part, [[1.0, 0.0, 0.0], [4.0, 0.0, 0.0]]);
    assert_eq!(part.body_count(), 2, "the cutter and the kept part");
    assert_eq!(part.shown("keep"), chosen("End"));
}

#[test]
fn a_cutter_beside_the_curve_is_refused() {
    let (mut part, mut picks) = crossed();
    let beside = curve(&mut part, ["9,-1,0", "9,0,0", "9,1,0", "9,2,0"]);
    picks[2] = ("cutter", beside);
    part.assert_panel_refused(Kind::EditCurve, &picks, "does not cross");
}

#[test]
fn an_offset_on_a_flat_surface_is_beside_the_curve() {
    let mut part = fixture();
    let row = |y: f64| [[0.0, y, 0.0], [5.0, y, 0.0], [9.0, y, 0.0]];
    let args = json!({ "uCurves": [row(-3.0), row(0.0), row(3.0)] });
    part.add("networkSurface", args);
    let surface = selected([newest(&part).as_str()]);
    let line = curve(&mut part, ["1,0,0", "2,0,0", "3,0,0", "4,0,0"]);
    let offset = [
        ("curve", line),
        ("operation", chosen("Offset on Surface")),
        ("surfaces", surface),
        ("distance", typed("5 mm")),
    ];
    part.panel(Kind::EditCurve, &offset);
    let [start, end] = ends(&part);
    assert!((start[1].abs() - 0.5).abs() < 1e-6, "{start:?}");
    assert!(
        (end[1] - start[1]).abs() < 1e-6 && (end[0] - 4.0).abs() < 1e-6,
        "{end:?}"
    );
    assert_eq!(part.shown("operation"), chosen("Offset on Surface"));
}

/// The projection of a wave onto an arch, thus a curve with several spans.
#[test]
fn an_offset_of_a_projected_curve_converges() {
    let mut part = fixture();
    let row = |y: f64| [[0.0, y, 0.0], [3.0, y, 3.0], [6.0, y, 3.0], [9.0, y, 0.0]];
    let args = json!({ "uCurves": [row(0.0), row(3.0), row(6.0), row(9.0)] });
    part.add("networkSurface", args);
    let surface = selected([newest(&part).as_str()]);
    let above = curve(&mut part, ["1.5,1,5", "3,3,5", "2,6,5", "3.5,8,5"]);
    let project = [
        ("curve", above),
        ("operation", chosen("Project")),
        ("surfaces", surface.clone()),
        ("plane", selected(["origin/plane/xy"])),
    ];
    part.panel(Kind::EditCurve, &project);
    let projected = selected([newest(&part).as_str()]);
    let offset = [
        ("curve", projected),
        ("operation", chosen("Offset on Surface")),
        ("surfaces", surface),
        ("distance", typed("5 mm")),
    ];
    part.panel(Kind::EditCurve, &offset);
    let SurfacingOperation::Curve3D { curve, .. } = made(&part).operation() else {
        panic!("expected a curve");
    };
    assert!(
        curve.control_points.len() <= 65,
        "{}",
        curve.control_points.len()
    );
}

/// An arch in the XY plane, and a wave over it in the XZ plane that is `beside` cm away along X.
fn plan_and_elevation(beside: i32) -> (Fixture, [Field; 3]) {
    let mut part = fixture();
    let plan = curve(&mut part, ["0,0,0", "1,2,0", "3,2,0", "4,0,0"]);
    let row = [(0, 0), (1, 3), (3, 1), (4, 2)].map(|(x, z)| format!("{},0,{z}", x + beside));
    let elevation = curve(&mut part, row.each_ref().map(String::as_str));
    let picks = [
        ("curve", plan),
        ("operation", chosen("Combine")),
        ("second", elevation),
    ];
    (part, picks)
}

#[test]
fn a_plan_and_an_elevation_give_one_curve() {
    let (mut part, picks) = plan_and_elevation(0);
    part.panel(Kind::EditCurve, &picks);
    assert_ends(&part, [[0.0; 3], [4.0, 0.0, 2.0]]);
    assert_eq!(part.shown("operation"), chosen("Combine"));
    assert_eq!(part.shown("automaticDirection"), ON);
}

#[test]
fn the_directions_of_a_combined_curve_stay() {
    let (mut part, picks) = plan_and_elevation(0);
    let more = [
        ("automaticDirection", OFF),
        ("direction1", chosen("Z")),
        ("direction2", chosen("Y")),
    ];
    part.panel(Kind::EditCurve, &with(&picks, &more));
    for (field, value) in more.clone() {
        assert_eq!(part.shown(field), value, "{field}");
    }
    let same = with(
        &picks,
        &[
            more[0].clone(),
            more[1].clone(),
            ("direction2", chosen("Z")),
        ],
    );
    part.assert_panel_refused(Kind::EditCurve, &same, "not parallel");
}

#[test]
fn views_beside_each_other_make_no_curve() {
    let (mut part, picks) = plan_and_elevation(20);
    part.assert_panel_refused(Kind::EditCurve, &picks, "projections do not overlap");
}

#[test]
fn a_tangent_line_touches_two_circles() {
    let mut part = fixture();
    let mut circle = |x: f64| {
        let args = json!({ "shape": "circle", "points": [[x, 0.0, 0.0]], "radius": "2 cm" });
        part.add("keypointCurve", args);
        selected([newest(&part).as_str()])
    };
    let picks = [
        ("curve", circle(0.0)),
        ("operation", chosen("Line Tangent")),
        ("second", circle(10.0)),
        ("solution", typed("3")),
    ];
    part.panel(Kind::EditCurve, &picks);
    let [start, end] = ends(&part);
    let is_outer = (start[1].abs() - 2.0).abs() < 1e-9 && (end[0] - start[0] - 10.0).abs() < 1e-9;
    assert!(is_outer, "{start:?} to {end:?}");
    assert_eq!(part.shown("solution"), typed("3"));
}

#[test]
fn the_panel_shows_only_the_fields_of_the_operation() {
    let of = |tool: &str| InitialPanelValues::from([("operation".to_owned(), chosen(tool))]);
    assert!(is_shown("cutter", &of("Trim")) && !is_shown("distance", &of("Trim")));
    assert!(is_shown("cutLoops", &of("Offset")) && !is_shown("cutter", &of("Offset")));
    assert!(
        is_shown("curve", &of("Reverse")) && !is_shown("smoothing", &InitialPanelValues::new())
    );
}

#[test]
fn a_rebuild_has_its_own_panel_and_can_replace_its_curve() {
    let mut part = fixture();
    let line = curve(&mut part, ["0,0,0", "1,2,0", "3,-2,0", "4,0,0"]);
    let picks = [
        ("curve", line),
        ("rebuildType", chosen("Uniform Knots")),
        ("changeDegree", ON),
        ("degree", typed("4")),
        ("changeCvs", ON),
        ("cvs", typed("6")),
    ];
    part.panel(Kind::RebuildCurve, &picks);
    assert_eq!(part.body_count(), 2, "the original stays");
    assert_eq!(part.shown("degree"), typed("4"));
    assert_eq!(part.shown("cvs"), typed("6"));
    assert_eq!(part.shown("keepOriginals"), ON);
    part.panel(Kind::RebuildCurve, &with(&picks, &[("keepOriginals", OFF)]));
    assert_eq!(part.shown("keepOriginals"), OFF);
}
