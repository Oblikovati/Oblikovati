// SPDX-License-Identifier: GPL-2.0-only
//! The selected items decide the construction of a work point (#4432).
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, fixture, selected},
};
use oblikovati_api::wire::METHOD_WORK_POINTS_LIST;
use serde_json::json;

const XY: &str = "origin/plane/xy";
const YZ: &str = "origin/plane/yz";
const XZ: &str = "origin/plane/xz";
const X: &str = "origin/axis/x";
const Z: &str = "origin/axis/z";

fn newest_place(part: &mut Fixture) -> [f64; 3] {
    let list = part.request(METHOD_WORK_POINTS_LIST, &json!({})).unwrap();
    let point = list["points"].as_array().unwrap().last().unwrap().clone();
    serde_json::from_value(point["position"].clone()).unwrap()
}

/// The box goes from (1, 0, 0) to (2, 1, 2) cm.
#[test]
fn each_selection_makes_the_point_of_its_own_command() {
    let mut part = fixture();
    part.add_box();
    let along_y = part.edge([2.0, 0.5, 2.0]);
    let along_x = part.edge([1.5, 1.0, 2.0]);
    let up = part.edge([2.0, 1.0, 1.0]);
    let (at, meet) = (Kind::WorkPointAtReference, Kind::WorkPointIntersection);
    let cases = [
        (
            vec![("reference", selected(["2,1,2"]))],
            at,
            [2.0, 1.0, 2.0],
        ),
        (vec![("edge", selected([&up]))], at, [2.0, 1.0, 1.0]),
        (vec![("planes", selected([XY, YZ, XZ]))], meet, [0.0; 3]),
        (vec![("axis", selected([X, Z]))], meet, [0.0; 3]),
        (
            vec![("planes", selected([XY])), ("axis", selected([Z]))],
            meet,
            [0.0; 3],
        ),
        (
            vec![("edge", selected([&along_x, &along_y]))],
            meet,
            [2.0, 1.0, 2.0],
        ),
    ];
    for (values, expected, place) in cases {
        part.panel(Kind::WorkPointFromGeometry, &values);
        assert_eq!(
            Kind::from_definition(part.last()),
            Some(expected),
            "{values:?}"
        );
        let found = newest_place(&mut part);
        let is_there = found.iter().zip(place).all(|(a, b)| (a - b).abs() < 1.0e-9); // tol:test
        assert!(is_there, "{values:?}: {found:?}, expected {place:?}");
    }
}

#[test]
fn a_selection_that_defines_no_point_is_refused() {
    let mut part = fixture();
    let both = [
        ("reference", selected(["origin/point/center"])),
        ("axis", selected([X])),
    ];
    part.assert_panel_refused(Kind::WorkPointFromGeometry, &both, "items that meet");
    let none = [("planes", selected([XY]))];
    part.assert_panel_refused(Kind::WorkPointFromGeometry, &none, "three planes");
}
