// SPDX-License-Identifier: GPL-2.0-only
//! The selected items decide the construction of a work plane (#4432).
use super::is_shown;
use crate::features::{
    PartFeatureKind as Kind,
    spec::panel_map,
    test_args_fixture::{chosen, fixture, selected, typed},
};

const XY: &str = "origin/plane/xy";
const XZ: &str = "origin/plane/xz";
const X: &str = "origin/axis/x";
const Y: &str = "origin/axis/y";
const CENTER: &str = "origin/point/center";

#[test]
fn each_selection_makes_the_plane_of_its_own_command() {
    let mut part = fixture();
    part.add_box();
    let edge = part.edge([2.0, 1.0, 1.0]);
    let cases = [
        (vec![("planes", selected([XY]))], Kind::WorkPlaneOffset),
        (
            vec![("planes", selected([XY, XZ]))],
            Kind::WorkPlaneMidplane,
        ),
        (
            vec![("planes", selected([XY])), ("axis", selected([X]))],
            Kind::WorkPlaneAtAngleAboutAxis,
        ),
        (
            vec![("planes", selected([XY])), ("points", selected(["2,1,2"]))],
            Kind::WorkPlaneParallelThroughPoint,
        ),
        (
            vec![("axis", selected([X, Y]))],
            Kind::WorkPlaneThroughTwoAxes,
        ),
        (
            vec![("axis", selected([X])), ("points", selected([CENTER]))],
            Kind::WorkPlaneNormalToAxis,
        ),
        (
            vec![("edge", selected([&edge])), ("points", selected(["2,1,2"]))],
            Kind::WorkPlaneNormalToEdge,
        ),
        (
            vec![("points", selected(["2,1,2", "1,1,2", "1,0,0"]))],
            Kind::WorkPlaneThroughThreePoints,
        ),
    ];
    for (values, expected) in cases {
        part.panel(Kind::WorkPlaneFromGeometry, &values);
        assert_eq!(
            Kind::from_definition(part.last()),
            Some(expected),
            "{values:?}"
        );
    }
}

#[test]
fn a_selection_that_defines_no_plane_is_refused() {
    let mut part = fixture();
    for values in [
        vec![],
        vec![("points", selected([CENTER]))],
        vec![("axis", selected([X]))],
        vec![("planes", selected([XY, XZ])), ("axis", selected([X]))],
    ] {
        part.assert_panel_refused(Kind::WorkPlaneFromGeometry, &values, "one or two planes");
    }
}

#[test]
fn the_panel_shows_a_size_only_for_the_items_that_use_it() {
    let shown = |values| {
        let fields = ["distance", "angle", "direction"];
        fields.map(|field| is_shown(field, &values))
    };
    assert_eq!(shown(panel_map([])), [false; 3]);
    let plane = ("planes", selected([XY]));
    assert_eq!(shown(panel_map([plane.clone()])), [true, false, true]);
    let line = ("axis", selected([X]));
    assert_eq!(shown(panel_map([plane, line])), [false, true, true]);
}

#[test]
fn the_direction_turns_the_offset_plane_around() {
    let mut part = fixture();
    let values = [
        ("planes", selected([XY])),
        ("distance", typed("4 mm")),
        ("direction", chosen("Flip")),
    ];
    part.panel(Kind::WorkPlaneFromGeometry, &values);
    assert_eq!(part.shown("distance"), typed("4 mm"));
    assert_eq!(part.shown("direction"), chosen("Flip"));
}

#[test]
fn three_points_on_one_line_make_no_plane() {
    let mut part = fixture();
    for x in [1.0, 2.0] {
        let args = serde_json::json!({ "kind": "position", "at": [x, 0.0, 0.0] });
        part.request("workPoints.create", &args).unwrap();
    }
    let ids = part.doc.features().features().iter().map(|it| it.id().0);
    let mut points: Vec<String> = ids.map(|id| format!("point/{id}")).collect();
    points.insert(0, "origin/point/center".into());
    let [a, b, c] = &points[..] else {
        panic!("expected three points, got {points:?}");
    };
    let points = [("points", selected([a, b, c]))];
    let kind = Kind::WorkPlaneThroughThreePoints;
    part.assert_panel_refused(kind, &points, "points are collinear");
}
