// SPDX-License-Identifier: GPL-2.0-only
//! Each contract constraint makes the relation that its name says (#4308).

use super::{SketchConstraintKind as Tool, SketchConstraintSlice};
use crate::sketch::{Sketch2D, SketchEntityId, relation_shape};
use crate::tests::shape_fixture::*;
use oblikovati_api::wire::AddConstraintArgs;
use oblikovati_command_core::PanelValue;
use serde_json::json;

fn request(kind: &str, entities: &[u64]) -> AddConstraintArgs {
    AddConstraintArgs {
        kind: kind.into(),
        entities: Some(entities.to_vec()),
        ..Default::default()
    }
}

fn add(sketch: &mut Sketch2D, request: &AddConstraintArgs) -> Result<(), String> {
    let done = SketchConstraintSlice::add_constraint(sketch, request, 90, &no_parameters(), &[]);
    done.map_err(|cause| cause.to_string())
}

/// The kind and the entities of the only relation of the sketch.
fn stored(sketch: &Sketch2D) -> (String, Vec<u64>) {
    let relations: Vec<_> = sketch.geometric_constraints().collect();
    assert_eq!(relations.len(), 1, "one new relation");
    let (kind, entities) = relation_shape(&relations[0].relation).expect("a contract kind");
    let entities = entities.into_iter().map(|id| id.0).collect();
    (kind.0.into_owned(), entities)
}

fn applied(kind: &str, entities: &[u64]) -> Sketch2D {
    let mut sketch = sketch_of_each_shape();
    add(&mut sketch, &request(kind, entities)).unwrap_or_else(|cause| panic!("{kind}: {cause}"));
    solved(&sketch, &no_parameters())
}

fn at(sketch: &Sketch2D, id: u64) -> [f64; 2] {
    sketch.point(SketchEntityId(id)).expect("point").position
}

fn along(sketch: &Sketch2D, line: u64) -> [f64; 2] {
    let ends = sketch.line(SketchEntityId(line)).expect("line").endpoints;
    let [a, b] = ends.map(|id| at(sketch, id.0));
    [b[0] - a[0], b[1] - a[1]]
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{actual}, expected {expected}"
    );
}

#[test]
fn every_kind_is_stored_with_its_entities_and_the_solver_makes_it_true() {
    let cases: [(&str, &[u64]); 23] = [
        ("fix", &[FREE_POINT]),
        ("fix", &[CIRCLE]),
        ("horizontal", &[FLAT_LINE]),
        ("vertical", &[STEEP_LINE]),
        ("horizontal", &[ELLIPSE]),
        ("vertical", &[ELLIPSE]),
        ("symmetry", &[FREE_POINT, 10, STEEP_LINE]),
        ("symmetry", &[CIRCLE, BIG_CIRCLE, STEEP_LINE]),
        ("smooth", &[SPLINE, SPLINE_LINE]),
        ("concentric", &[CIRCLE, ELLIPSE]),
        ("tangent", &[CIRCLE, BIG_CIRCLE]),
        ("tangent", &[FLAT_LINE, CIRCLE]),
        ("coincident", &[FREE_POINT, 5]),
        ("horizontalAlign", &[FREE_POINT, 5]),
        ("verticalAlign", &[FREE_POINT, 5]),
        ("midpoint", &[FREE_POINT, UPPER_LINE]),
        ("midpoint", &[FREE_POINT, ARC]),
        ("pointOnLine", &[FREE_POINT, UPPER_LINE]),
        ("pointOnCircle", &[FREE_POINT, ARC]),
        ("equalRadius", &[CIRCLE, BIG_CIRCLE]),
        ("parallel", &[ELLIPSE, OTHER_ELLIPSE]),
        ("perpendicular", &[ELLIPSE, FLAT_LINE]),
        ("collinear", &[FLAT_LINE, ELLIPSE]),
    ];
    for (kind, entities) in cases {
        let expected = (kind.to_owned(), entities.to_vec());
        assert_eq!(stored(&applied(kind, entities)), expected);
    }
}

#[test]
fn ground_holds_the_ends_of_the_line() {
    let (kind, points) = stored(&applied("ground", &[FLAT_LINE]));
    assert_eq!((kind.as_str(), points), ("ground", vec![1, 2]));
}

/// Smooth-11: a point that was fixed before does not refuse the Fix of its curve.
#[test]
fn ground_holds_the_points_that_are_still_free() {
    let mut sketch = sketch_of_each_shape();
    let mut add = |kind: &str, entity: u64, id: u64| {
        let request = request(kind, &[entity]);
        SketchConstraintSlice::add_constraint(&mut sketch, &request, id, &no_parameters(), &[])
            .map(drop)
    };
    add("fix", 1, 90).expect("the first end");
    add("ground", FLAT_LINE, 91).expect("the other end");
    // The document refuses this one, because it says again where the ends are.
    add("ground", FLAT_LINE, 92).expect("both ends");
    let held = |id: u64| {
        let mut rows = sketch.constraints().iter();
        let row = rows.find(|row| row.id.0 == id).expect("a relation");
        relation_shape(&row.relation).expect("a contract kind").1
    };
    assert_eq!(held(91), [SketchEntityId(2)]);
    assert_eq!(held(92), [SketchEntityId(1), SketchEntityId(2)]);
}

#[test]
fn line_relations_change_the_directions_and_the_lengths() {
    let cross = |[ax, ay]: [f64; 2], [bx, by]: [f64; 2]| ax * by - ay * bx;
    let parallel = applied("parallel", &[FLAT_LINE, UPPER_LINE]);
    near(
        cross(along(&parallel, FLAT_LINE), along(&parallel, UPPER_LINE)),
        0.0,
    );
    let square = applied("perpendicular", &[FLAT_LINE, STEEP_LINE]);
    let (a, b) = (along(&square, FLAT_LINE), along(&square, STEEP_LINE));
    near(a[0] * b[0] + a[1] * b[1], 0.0);
    let equal = applied("equalLength", &[FLAT_LINE, STEEP_LINE]);
    let length = |line| distance([0.0; 2], along(&equal, line));
    near(length(FLAT_LINE), length(STEEP_LINE));
    let joined = applied("collinear", &[FLAT_LINE, UPPER_LINE]);
    let gap = [0, 1].map(|axis| at(&joined, 4)[axis] - at(&joined, 1)[axis]);
    near(cross(along(&joined, FLAT_LINE), gap), 0.0);
    // The second line slides across itself only: its place along the first line stays.
    assert!(distance(at(&joined, 4), [0.0, 2.0]) < 2.1);
}

#[test]
fn a_new_tangency_moves_circles_and_keeps_their_radii() {
    let sketch = applied("tangent", &[CIRCLE, BIG_CIRCLE]);
    let radius = |id| sketch.circle(SketchEntityId(id)).expect("circle").radius;
    near(radius(CIRCLE), 1.0);
    near(radius(BIG_CIRCLE), 1.5);
    near(distance(at(&sketch, 10), at(&sketch, 12)), 2.5);
}

/// The curves met halfway before (concentric-06).
#[test]
fn concentric_moves_the_first_curve_to_the_center_of_the_second() {
    for (second, center) in [(BIG_CIRCLE, 12), (ELLIPSE, 18)] {
        let place = at(&sketch_of_each_shape(), center);
        let sketch = applied("concentric", &[CIRCLE, second]);
        near(distance(at(&sketch, center), place), 0.0);
        near(distance(at(&sketch, 10), place), 0.0);
        let circle = sketch.circle(SketchEntityId(CIRCLE)).expect("circle");
        near(circle.radius, 1.0);
    }
}

#[test]
fn a_concentric_arc_moves_as_one_piece() {
    let before = sketch_of_each_shape();
    let after = applied("concentric", &[ARC, CIRCLE]);
    near(distance(at(&after, 10), at(&before, 10)), 0.0);
    let center = before.arc(SketchEntityId(ARC)).expect("arc").center.0;
    for point in [14, 15, 16] {
        let reach = |sketch: &Sketch2D| {
            [0, 1].map(|axis| at(sketch, point)[axis] - at(sketch, center)[axis])
        };
        near(distance(reach(&after), reach(&before)), 0.0);
    }
}

#[test]
fn a_fixed_first_curve_lets_the_second_one_come_to_it() {
    let mut sketch = sketch_of_each_shape();
    add(&mut sketch, &request("fix", &[CIRCLE])).expect("fix");
    let more = request("concentric", &[CIRCLE, BIG_CIRCLE]);
    SketchConstraintSlice::add_constraint(&mut sketch, &more, 91, &no_parameters(), &[])
        .expect("concentric");
    let sketch = solved(&sketch, &no_parameters());
    near(distance(at(&sketch, 10), [12.0, 0.0]), 0.0);
    near(distance(at(&sketch, 12), [12.0, 0.0]), 0.0);
}

#[test]
fn an_ellipse_uses_the_axis_of_the_request() {
    let mut sketch = sketch_of_each_shape();
    let mut minor = request("horizontal", &[ELLIPSE]);
    minor.use_ellipse_major_axis = Some(Box::new(false));
    add(&mut sketch, &minor).expect("minor axis");
    let sketch = solved(&sketch, &no_parameters());
    let axis = sketch
        .ellipse(SketchEntityId(ELLIPSE))
        .expect("ellipse")
        .major_axis();
    near(axis[0], 0.0);
}

#[test]
fn a_kind_that_does_not_fit_the_shapes_is_refused_and_changes_nothing() {
    let cases: [(&str, &[u64]); 9] = [
        ("parallel", &[FREE_POINT, 5]),
        ("coincident", &[FREE_POINT, FLAT_LINE]),
        ("symmetry", &[FREE_POINT, 5, CIRCLE]),
        ("symmetry", &[FREE_POINT, CIRCLE, FLAT_LINE]),
        ("tangent", &[SPLINE, CIRCLE]),
        ("smooth", &[FLAT_LINE, UPPER_LINE]),
        ("equalLength", &[ELLIPSE, FLAT_LINE]),
        ("horizontal", &[CIRCLE]),
        ("fix", &[1, 2, 4, 5]),
    ];
    for (kind, entities) in cases {
        let mut sketch = sketch_of_each_shape();
        let reason = add(&mut sketch, &request(kind, entities)).expect_err(kind);
        assert!(
            reason.contains(kind) && reason.contains("relates entities"),
            "{reason}"
        );
        assert_eq!(sketch.geometric_constraints().count(), 0);
    }
    let unknown = add(&mut sketch_of_each_shape(), &request("fix", &[999])).expect_err("unknown");
    assert!(unknown.contains("999"), "{unknown}");
}

fn tool_request(tool: Tool, entities: &[u64]) -> Result<(String, serde_json::Value), String> {
    let ids = entities.iter().map(u64::to_string).collect();
    let values = [("entities".to_owned(), PanelValue::Selection(ids))].into();
    let slice = SketchConstraintSlice::new(tool);
    let sent = slice.contract_request(5, &values, &sketch_of_each_shape());
    let (method, body) = sent.map_err(|cause| cause.to_string())?;
    Ok((method.to_owned(), body))
}

#[test]
fn a_constraint_tool_selects_the_kind_from_the_shapes() {
    let cases: [(Tool, &[u64], &str, &[u64]); 18] = [
        (
            Tool::Coincident,
            &[CIRCLE, FREE_POINT],
            "pointOnCircle",
            &[FREE_POINT, CIRCLE],
        ),
        (
            Tool::Coincident,
            &[FLAT_LINE, FREE_POINT],
            "pointOnLine",
            &[FREE_POINT, FLAT_LINE],
        ),
        (
            Tool::Coincident,
            &[FREE_POINT, 5],
            "coincident",
            &[FREE_POINT, 5],
        ),
        (Tool::Equal, &[CIRCLE, ARC], "equalRadius", &[CIRCLE, ARC]),
        (
            Tool::Equal,
            &[FLAT_LINE, UPPER_LINE],
            "equalLength",
            &[FLAT_LINE, UPPER_LINE],
        ),
        (Tool::Fix, &[FLAT_LINE], "ground", &[FLAT_LINE]),
        (Tool::Fix, &[FREE_POINT], "fix", &[FREE_POINT]),
        (
            Tool::Collinear,
            &[FLAT_LINE, UPPER_LINE],
            "collinear",
            &[FLAT_LINE, UPPER_LINE],
        ),
        (
            Tool::Concentric,
            &[CIRCLE, ARC],
            "concentric",
            &[CIRCLE, ARC],
        ),
        (Tool::Horizontal, &[FLAT_LINE], "horizontal", &[FLAT_LINE]),
        (Tool::Vertical, &[STEEP_LINE], "vertical", &[STEEP_LINE]),
        (
            Tool::Parallel,
            &[FLAT_LINE, UPPER_LINE],
            "parallel",
            &[FLAT_LINE, UPPER_LINE],
        ),
        (
            Tool::Perpendicular,
            &[FLAT_LINE, STEEP_LINE],
            "perpendicular",
            &[FLAT_LINE, STEEP_LINE],
        ),
        (
            Tool::Tangent,
            &[FLAT_LINE, CIRCLE],
            "tangent",
            &[FLAT_LINE, CIRCLE],
        ),
        (
            Tool::Symmetric,
            &[FLAT_LINE, 5, STEEP_LINE],
            "symmetry",
            &[FLAT_LINE, 5, STEEP_LINE],
        ),
        (
            Tool::Smooth,
            &[SPLINE, SPLINE_LINE],
            "smooth",
            &[SPLINE, SPLINE_LINE],
        ),
        (Tool::Fix, &[CIRCLE], "fix", &[CIRCLE]),
        (Tool::Equal, &[], "equalLength", &[]),
    ];
    for (tool, picked, kind, sent) in cases {
        let (method, body) = tool_request(tool, picked).expect(kind);
        assert_eq!(method, "sketch.addConstraint");
        let expected = json!({"sketchIndex": 5, "kind": kind, "entities": sent});
        for key in ["sketchIndex", "kind", "entities"] {
            assert_eq!(body[key], expected[key], "{tool:?} {key}");
        }
    }
}

#[test]
fn a_tool_refuses_an_item_that_is_not_an_entity_number() {
    let values = [(
        "entities".to_owned(),
        PanelValue::Selection(vec!["edge".into()]),
    )]
    .into();
    let slice = SketchConstraintSlice::new(Tool::Fix);
    let refusal = slice.contract_request(1, &values, &sketch_of_each_shape());
    let reason = refusal.expect_err("no number").to_string();
    assert!(reason.contains("\"edge\""), "{reason}");
}

#[test]
fn coincident_free_point_to_fixed_circle_center_converges_without_stalling() {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let circle = SketchEntityId(2);
    let free = SketchEntityId(3);
    sketch.add_defining_point(center, [3.0, 4.0]).unwrap();
    sketch.add_circle(circle, center, 1.5).unwrap();
    sketch.add_point(free, [-2.0, 1.0]).unwrap();
    SketchConstraintSlice::add_constraint(
        &mut sketch,
        &request("fix", &[circle.0]),
        90,
        &no_parameters(),
        &[],
    )
    .expect("fix circle");
    SketchConstraintSlice::add_constraint(
        &mut sketch,
        &request("coincident", &[free.0, center.0]),
        91,
        &no_parameters(),
        &[],
    )
    .expect("coincident free point to fixed circle center");
    let solved = solved(&sketch, &no_parameters());
    near(at(&solved, free.0)[0], 3.0);
    near(at(&solved, free.0)[1], 4.0);
    near(at(&solved, center.0)[0], 3.0);
    near(at(&solved, center.0)[1], 4.0);
}

/// The same entities that the contract reports for a side of an offset loop make this side again.
#[test]
fn four_lines_make_an_equal_offset_and_other_shapes_do_not() {
    let lines = [FLAT_LINE, UPPER_LINE, UPPER_LINE, FLAT_LINE];
    let mut sketch = sketch_of_each_shape();
    add(&mut sketch, &request("offset", &lines)).unwrap();
    assert_eq!(stored(&sketch), ("offset".to_owned(), lines.to_vec()));
    let ids = lines.map(SketchEntityId);
    let direct = sketch.equal_offset_relation([ids[0], ids[1]], [ids[2], ids[3]]);
    assert_eq!(
        sketch.constraints().last().unwrap().relation,
        direct.unwrap()
    );
    let with_circle = request("offset", &[FLAT_LINE, UPPER_LINE, UPPER_LINE, CIRCLE]);
    assert!(add(&mut sketch_of_each_shape(), &with_circle).is_err());
}
