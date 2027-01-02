// SPDX-License-Identifier: GPL-2.0-only
//! Work planes, axes, and points that follow the geometry of the part (#4425).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, fixture, identity_in, selected, typed},
};
use crate::{feature::FeatureId, tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3};
use oblikovati_api::wire::{
    METHOD_FEATURES_EDIT, METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST,
    METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_REDEFINE, METHOD_WORK_POINTS_CREATE,
};
use serde_json::json;

const XY: &str = "origin/plane/xy";
const YZ: &str = "origin/plane/yz";
const X: &str = "origin/axis/x";
const Y: &str = "origin/axis/y";
const Z: &str = "origin/axis/z";
const UP: [f64; 3] = [0.0, 0.0, 1.0];
/// What a click on this corner of the box gives.
const CORNER: &str = "2,1,2";

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    vec3::norm(vec3::sub(a, b)) < GEOMETRIC_COINCIDENCE_TOL
}

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

/// The box with a fillet of 2.5 mm on its vertical edge at (2, 1).
fn round_part() -> (Fixture, String) {
    let mut part = box_part();
    let edge = part.edge([2.0, 1.0, 1.0]);
    let values = [("edges", selected([&edge])), ("radius", typed("2.5 mm"))];
    part.panel(Kind::Fillet, &values);
    let diagonal = 0.5f64.sqrt();
    let middle = 0.75 + 0.25 * diagonal;
    let face = part.face([1.0 + middle, middle, 1.0], [diagonal, diagonal, 0.0]);
    (part, face)
}

impl Fixture {
    fn newest(&self) -> FeatureId {
        self.doc.features().features().last().unwrap().id()
    }

    fn assert_axis(&mut self, through: [f64; 3], direction: [f64; 3]) {
        let id = self.newest();
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let line = part.datum_axis(id).unwrap();
        let offset = vec3::cross(vec3::sub(through, line.origin()), line.direction());
        assert!(near(offset, [0.0; 3]), "{line:?}");
        assert!(
            near(vec3::cross(line.direction(), direction), [0.0; 3]),
            "{line:?}"
        );
    }

    fn assert_point(&mut self, id: FeatureId, at: [f64; 3]) {
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let point = part.datum_point(id).unwrap();
        assert!(near(point, at), "{point:?}");
    }

    fn assert_linked_plane(&mut self, normal: [f64; 3], offset: f64) {
        let id = self.newest();
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        let plane = part.datum_plane(id).unwrap();
        assert!(
            near(vec3::cross(plane.normal(), normal), [0.0; 3]),
            "{plane:?}"
        );
        let distance = vec3::dot(plane.recipe().origin, normal) - offset;
        assert!(distance.abs() < GEOMETRIC_COINCIDENCE_TOL, "{plane:?}");
    }

    /// Make the box 30 mm high.
    fn raise_box(&mut self) {
        let id = self.doc.features().features()[0].id();
        let higher = [("distance".to_owned(), typed("30 mm"))].into();
        let (doc, eval) = (&mut self.doc, &mut self.eval);
        assert!(PartFeatureSlice::edit_from_panel(doc, eval, id, &higher).unwrap());
    }
}

#[test]
fn an_axis_comes_from_planes_points_and_lines() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], UP);
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    part.panel(
        Kind::WorkAxisFromGeometry,
        &[("planes", selected([&top, &side]))],
    );
    part.assert_axis([2.0, 0.0, 2.0], [0.0, 1.0, 0.0]);
    let normal = [("planes", selected([XY])), ("point", selected([CORNER]))];
    part.panel(Kind::WorkAxisFromGeometry, &normal);
    part.assert_axis([2.0, 1.0, 0.0], UP);
    let parallel = [("axis", selected([X])), ("point", selected([CORNER]))];
    part.panel(Kind::WorkAxisFromGeometry, &parallel);
    part.assert_axis([0.0, 1.0, 2.0], [1.0, 0.0, 0.0]);
    let edge = part.edge([1.0, 0.5, 2.0]);
    part.panel(Kind::WorkAxisFromGeometry, &[("edge", selected([&edge]))]);
    part.assert_axis([1.0, 0.0, 2.0], [0.0, 1.0, 0.0]);
    let beside = [("edge", selected([&edge])), ("point", selected([CORNER]))];
    part.panel(Kind::WorkAxisFromGeometry, &beside);
    part.assert_axis([2.0, 0.0, 2.0], [0.0, 1.0, 0.0]);
    let by_entity = json!({
        "kind": oblikovati_api::types::WORK_AXIS_LINE_BY_ENTITY.0,
        "refs": [format!("edge:{edge}")],
    });
    let reply = PartFeatureSlice::dispatch_wire(
        &mut part.doc,
        &mut part.eval,
        METHOD_WORK_AXES_CREATE,
        &by_entity.to_string(),
    )
    .unwrap();
    assert!(reply.contains("\"healthy\":true"), "{reply}");
    part.assert_axis([1.0, 0.0, 2.0], [0.0, 1.0, 0.0]);
}

#[test]
fn a_round_face_and_a_round_edge_give_their_center_axis() {
    let (mut part, face) = round_part();
    part.panel(Kind::WorkAxisFromGeometry, &[("face", selected([&face]))]);
    part.assert_axis([1.75, 0.75, 0.0], UP);
    let diagonal = 0.25 * 0.5f64.sqrt();
    let arc = part.edge([1.75 + diagonal, 0.75 + diagonal, 2.0]);
    part.panel(Kind::WorkAxisFromGeometry, &[("edge", selected([&arc]))]);
    part.assert_axis([1.75, 0.75, 0.0], UP);
    let center = format!("edge:{arc}");
    part.panel(
        Kind::WorkPointAtReference,
        &[("reference", selected([&center]))],
    );
    let center = part.newest();
    part.assert_point(center, [1.75, 0.75, 2.0]);
}

#[test]
fn a_point_comes_from_an_intersection_or_a_vertex() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], UP);
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let front = part.face([1.5, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let intersections = [
        (vec![("axis", selected([X, Y]))], [0.0; 3]),
        (
            vec![("planes", selected([&top])), ("axis", selected([Z]))],
            [0.0, 0.0, 2.0],
        ),
        (
            vec![("planes", selected([&top, &side, &front]))],
            [2.0, 0.0, 2.0],
        ),
    ];
    for (values, at) in intersections {
        part.panel(Kind::WorkPointIntersection, &values);
        let point = part.newest();
        part.assert_point(point, at);
    }
    part.panel(
        Kind::WorkPointAtReference,
        &[("reference", selected([CORNER]))],
    );
    let corner = part.newest();
    part.assert_point(corner, [2.0, 1.0, 2.0]);
    part.raise_box();
    part.assert_point(corner, [2.0, 1.0, 3.0]);
}

#[test]
fn a_plane_is_between_two_planes_or_tangent_to_a_face() {
    let (mut part, face) = round_part();
    let side = part.face([1.0, 0.5, 1.0], [-1.0, 0.0, 0.0]);
    part.panel(
        Kind::WorkPlaneMidplane,
        &[("planes", selected([XY, &side]))],
    );
    part.assert_linked_plane([-0.5f64.sqrt(), 0.0, 0.5f64.sqrt()], -0.5f64.sqrt());
    part.panel(
        Kind::WorkPlaneTangent,
        &[("face", selected([&face])), ("planes", selected([YZ]))],
    );
    part.assert_linked_plane([1.0, 0.0, 0.0], 2.0);
}

#[test]
fn a_plane_goes_through_two_edges_or_is_normal_to_an_edge() {
    let (mut part, _) = round_part();
    let (front, back) = (part.edge([1.5, 0.0, 2.0]), part.edge([1.375, 1.0, 0.0]));
    part.panel(
        Kind::WorkPlaneTwoEdges,
        &[("edge", selected([&front, &back]))],
    );
    let normal = [0.0, 2.0, 1.0].map(|part: f64| part / 5.0f64.sqrt());
    part.assert_linked_plane(normal, 2.0 / 5.0f64.sqrt());
    let half = 0.5f64.sqrt();
    let middle = 0.75 + 0.25 * half;
    let round = part.edge([1.0 + middle, middle, 2.0]);
    let end = [
        ("edge", selected([&round])),
        ("point", selected(["2,0.75,2"])),
    ];
    part.panel(Kind::WorkPlaneNormalToEdge, &end);
    part.assert_linked_plane([0.0, 1.0, 0.0], 0.75);
    let axis = [("axis", selected([X])), ("point", selected(["2,0,2"]))];
    part.panel(Kind::WorkPlaneNormalToEdge, &axis);
    part.assert_linked_plane([1.0, 0.0, 0.0], 2.0);
}

#[test]
fn planes_from_edges_refuse_other_selections() {
    let mut part = box_part();
    let (low, side) = (part.edge([1.5, 0.0, 0.0]), part.edge([2.0, 1.0, 1.0]));
    let two = [("edge", selected([&low, &side]))];
    part.assert_panel_refused(Kind::WorkPlaneTwoEdges, &two, "coplanar");
    let one = [("edge", selected([&low]))];
    part.assert_panel_refused(Kind::WorkPlaneTwoEdges, &one, "two straight edges");
    let (mut part, _) = round_part();
    let middle = 0.75 + 0.25 * 0.5f64.sqrt();
    let round = part.edge([1.0 + middle, middle, 2.0]);
    let far = [("edge", selected([&round])), ("point", selected(["1,0,0"]))];
    part.assert_panel_refused(Kind::WorkPlaneNormalToEdge, &far, "a point on the edge");
}

/// The panel refused each point that was not on the edge (#4432).
#[test]
fn a_plane_is_normal_to_a_straight_edge_through_a_point_at_any_place() {
    let mut part = box_part();
    let low = part.edge([1.5, 0.0, 0.0]);
    for (kind, points) in [
        (Kind::WorkPlaneNormalToEdge, "point"),
        (Kind::WorkPlaneFromGeometry, "points"),
    ] {
        let values = [("edge", selected([&low])), (points, selected([CORNER]))];
        part.panel(kind, &values);
        part.assert_linked_plane([1.0, 0.0, 0.0], 2.0);
        let id = part.newest();
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        let origin = evaluated.datum_plane(id).unwrap().recipe().origin;
        assert!(near(origin, [2.0, 1.0, 2.0]), "{origin:?}");
    }
}

#[test]
fn a_midplane_follows_the_height_of_the_box() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], UP);
    part.panel(Kind::WorkPlaneMidplane, &[("planes", selected([XY, &top]))]);
    part.assert_linked_plane(UP, 1.0);
    part.raise_box();
    part.assert_linked_plane(UP, 1.5);
}

#[test]
fn a_selection_that_gives_no_datum_is_refused() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], UP);
    let refused = [
        (
            Kind::WorkAxisFromGeometry,
            vec![("planes", selected([XY, &top]))],
            "parallel",
        ),
        (
            Kind::WorkAxisFromGeometry,
            vec![("face", selected([&top]))],
            "a cylinder",
        ),
        (
            Kind::WorkAxisFromGeometry,
            vec![("planes", selected([XY]))],
            "two planes",
        ),
        (
            Kind::WorkPointIntersection,
            vec![("axis", selected([X]))],
            "two axes",
        ),
        (
            Kind::WorkPointIntersection,
            vec![("axis", selected([&top]))],
            "work axes",
        ),
        (
            Kind::WorkPointAtReference,
            vec![("reference", selected(["9,9,9"]))],
            "a vertex",
        ),
        (
            Kind::WorkPlaneMidplane,
            vec![("face", selected([&top]))],
            "a torus",
        ),
        (
            Kind::WorkPlaneTangent,
            vec![("face", selected([&top]))],
            "one round face",
        ),
    ];
    for (kind, values, reason) in refused {
        part.clone_of().assert_panel_refused(kind, &values, reason);
    }
}

#[test]
fn the_api_makes_lists_and_changes_a_linked_datum() {
    let mut part = fixture();
    let axis = json!({ "kind": "plane-intersection", "refs": [XY, YZ] });
    let axis = identity_in(&part.request(METHOD_WORK_AXES_CREATE, &axis).unwrap());
    part.assert_axis([0.0; 3], [0.0, 1.0, 0.0]);
    let list = part.request(METHOD_WORK_AXES_LIST, &json!({})).unwrap();
    let axes = list["axes"].as_array().unwrap();
    assert_eq!(axes.last().unwrap()["kind"], "plane-intersection");
    let change = json!({ "id": axis, "args": { "refs": [XY, "origin/plane/xz"] } });
    part.request(METHOD_FEATURES_EDIT, &change).unwrap();
    part.assert_axis([0.0; 3], [1.0, 0.0, 0.0]);
}

#[test]
fn a_midplane_gets_a_new_plane_and_a_wrong_reference_count_is_refused() {
    let mut part = fixture();
    let offset = json!({ "kind": "plane-offset", "refs": [XY], "offset": "20 mm" });
    let far = part.request(METHOD_WORK_PLANES_CREATE, &offset).unwrap()["ref"].clone();
    let half = json!({ "kind": "plane-offset", "refs": [XY], "offset": "40 mm" });
    let farther = part.request(METHOD_WORK_PLANES_CREATE, &half).unwrap()["ref"].clone();
    let between = json!({ "kind": "two-planes", "refs": [XY, far] });
    let index = part.request(METHOD_WORK_PLANES_CREATE, &between).unwrap()["index"].clone();
    let repick = json!({ "index": index, "repick": [{ "slot": 1, "ref": farther }] });
    let plane = part.request(METHOD_WORK_PLANES_REDEFINE, &repick).unwrap();
    assert_eq!(plane["plane"]["kind"], "two-planes", "{plane}");
    part.assert_linked_plane(UP, 2.0);
    let one = json!({ "kind": "two-planes", "refs": [XY] });
    assert!(part.request(METHOD_WORK_PLANES_CREATE, &one).is_err());
    let one = json!({ "kind": "three-planes", "refs": [XY] });
    assert!(part.request(METHOD_WORK_POINTS_CREATE, &one).is_err());
}
