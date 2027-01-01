// SPDX-License-Identifier: GPL-2.0-only
//! The curve, sculpt, and deform panels use each of their fields (#4308).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, chosen, fixture, identity_in, selected, typed},
};
use crate::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition as Definition,
        surfacing_feature::{SurfacingDeformKind, SurfacingFeatureDefinition, SurfacingOperation},
    },
    surfacing::NurbsCurve3D,
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

fn surfacing(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.last() {
        Definition::Surfacing(surface) => surface,
        other => panic!("{other:?}"),
    }
}

fn curve(part: &Fixture) -> &NurbsCurve3D {
    match surfacing(part).operation() {
        SurfacingOperation::Curve3D { curve, .. } => curve,
        other => panic!("{other:?}"),
    }
}

fn is_near(a: [f64; 3], b: [f64; 3]) -> bool {
    crate::vec3::dist(a, b) < crate::tolerances::COARSE_SOLVER_TOL
}

const POINTS: [&str; 4] = ["0,0,0", "1,2,0", "3,2,1", "4,0,0"];

fn last_id(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

#[test]
fn a_control_vertex_curve_has_the_given_vertices_and_degree() {
    let mut part = fixture();
    let values = [("points", selected(POINTS)), ("degree", chosen("2"))];
    part.panel(Kind::CvCurve, &values);
    let made = curve(&part);
    assert_eq!((made.degree, made.control_points[1]), (2, [1.0, 2.0, 0.0]));
}

#[test]
fn an_edit_point_curve_goes_through_its_points_also_after_an_edit() {
    let mut part = fixture();
    let values = [
        ("points", selected(POINTS)),
        ("parametrization", chosen("Uniform")),
    ];
    part.panel(Kind::EditPointCurve, &values);
    assert!(is_near(curve(&part).eval(1.0 / 3.0), [1.0, 2.0, 0.0]));
    let id = last_id(&part);
    let points = selected(["0,0,0", "1,3,0", "3,2,1", "4,0,0"]);
    let values = [("points".to_owned(), points)].into_iter().collect();
    let edit = PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values);
    assert!(edit.unwrap());
    assert!(is_near(curve(&part).eval(1.0 / 3.0), [1.0, 3.0, 0.0]));
}

/// The request of a drag of a control vertex: all points, with one at its new place (#4432).
#[test]
fn an_edit_with_points_moves_the_vertices_of_a_curve() {
    for kind in [Kind::CvCurve, Kind::EditPointCurve] {
        let mut part = fixture();
        part.panel(
            kind,
            &[("points", selected(POINTS)), ("degree", chosen("2"))],
        );
        let moved = json!([[0, 0, 0], [1, 3, 0], [3, 2, 1], [5, 0, 0]]);
        part.edit_last(json!({ "args": { "points": moved } }))
            .unwrap();
        assert_eq!(curve(&part).degree, 2, "{kind:?}");
        assert_eq!(curve(&part).eval(1.0), [5.0, 0.0, 0.0], "{kind:?}");
        assert_eq!(
            part.shown("points"),
            selected(["0,0,0", "1,3,0", "3,2,1", "5,0,0"])
        );
        let short = part.edit_last(json!({ "args": { "points": [[0, 0, 0]] } }));
        assert!(short.unwrap_err().contains("at least 2 points"));
    }
}

/// The panel keeps the weights in a field that it does not show (#4405).
#[test]
fn an_edit_with_points_does_not_remove_the_weights_of_a_curve() {
    let mut part = fixture();
    let points = json!([[0, 0, 0], [1, 1, 0], [2, 0, 0]]);
    let weighted = json!({ "points": points, "degree": 2, "weights": [1.0, 3.0, 1.0] });
    part.add("cvCurve", weighted);
    let moved = json!({ "args": { "points": [[0, 0, 0], [1, 2, 0], [2, 0, 0]] } });
    part.edit_last(moved).unwrap();
    let made = curve(&part);
    assert_eq!(made.weights.as_deref(), Some([1.0, 3.0, 1.0].as_slice()));
    assert_eq!(made.control_points[1], [1.0, 2.0, 0.0]);
}

/// The knots belong to one parametrization, thus another choice makes new knots (#4405).
#[test]
fn another_parametrization_in_the_panel_replaces_the_own_knots() {
    let mut part = fixture();
    let own = json!({
        "points": [[0, 0, 0], [1, 2, 0], [4, 0, 0]], "degree": 3,
        "knots": [0, 0, 0, 0, 0.3, 1, 1, 1, 1]
    });
    part.add("editPointCurve", own);
    assert_eq!(curve(&part).knots[4], 0.3);
    let id = last_id(&part);
    for (choice, knot) in [("Chord", 0.3), ("Uniform", 0.5)] {
        let values = [("parametrization".to_owned(), chosen(choice))];
        let values = values.into_iter().collect();
        PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values).unwrap();
        assert_eq!(curve(&part).knots[4], knot, "{choice}");
    }
}

/// An edit of one argument keeps the place of the other end on its curve (#4405).
#[test]
fn a_blend_can_start_at_a_parameter_of_a_curve() {
    let mut part = fixture();
    for y in [0, 5] {
        let line = json!({ "points": [[0, y, 0], [8, y, 0]], "degree": 1 });
        part.add("cvCurve", line);
    }
    let ids: Vec<u64> = part
        .doc
        .features()
        .features()
        .iter()
        .map(|it| it.id().0)
        .collect();
    let [.., first, second] = ids.as_slice() else {
        panic!("{ids:?}");
    };
    let blend = json!({
        "curveA": { "featureId": first }, "curveB": { "featureId": second },
        "continuityA": "g1", "continuityB": "g1", "atA": "param", "tA": 0.25, "atB": "end"
    });
    part.add("blendCurve", blend);
    assert_eq!(part.shown("atA"), chosen("Parameter"));
    part.edit_last(json!({ "args": { "atB": "param", "tB": 0.75 } }))
        .unwrap();
    let ends = (curve(&part).eval(0.0), curve(&part).eval(1.0));
    assert!(is_near(ends.0, [2.0, 0.0, 0.0]), "{ends:?}");
    assert!(is_near(ends.1, [6.0, 5.0, 0.0]), "{ends:?}");
}

#[test]
fn a_curve_point_can_be_a_datum_point_but_not_a_word() {
    let mut part = fixture();
    let values = [("x", typed("10 mm")), ("z", typed("30 mm"))];
    let point = identity_in(&part.panel(Kind::WorkPointCoordinates, &values));
    let point = format!("point/{point}");
    let points = selected(["origin/point/center", &point]);
    part.panel(
        Kind::CvCurve,
        &[("points", points), ("degree", chosen("1"))],
    );
    assert_eq!(curve(&part).control_points[1], [1.0, 0.0, 3.0]);
    let wrong = [("points", selected(["0,0,0", "1,2"]))];
    part.assert_panel_refused(Kind::CvCurve, &wrong, "x,y,z in cm");
}

#[test]
fn a_blend_joins_the_selected_ends_of_two_sketch_curves() {
    let mut part = fixture();
    let mut lines = Sketch2D::default();
    for (id, at) in [
        (51, [0.0, 5.0]),
        (52, [2.0, 5.0]),
        (61, [4.0, 6.0]),
        (62, [6.0, 6.0]),
    ] {
        lines.add_point(SketchEntityId(id), at).unwrap();
    }
    for (id, ends) in [(53, [51, 52]), (63, [61, 62])] {
        lines
            .add_line(SketchEntityId(id), ends.map(SketchEntityId))
            .unwrap();
    }
    let sketch = part
        .doc
        .add_sketch("Lines", SketchPlane::xy(), lines)
        .unwrap()
        .0;
    let [first, second] = [53, 63].map(|line| format!("sketch:{sketch}/entity/{line}"));
    let values = [
        ("curves", selected([&first, &second])),
        ("continuityA", chosen("G1")),
        ("atA", chosen("Start")),
        ("atB", chosen("End")),
        ("scaleB", typed("1.5")),
        ("flipA", PanelValue::Toggle(true)),
    ];
    part.panel(Kind::BlendCurve, &values);
    let made = curve(&part);
    let ends = (made.eval(0.0), made.eval(1.0));
    assert!(is_near(ends.0, [0.0, 5.0, 0.0]), "{ends:?}");
    assert!(is_near(ends.1, [6.0, 6.0, 0.0]), "{ends:?}");
}

#[test]
fn a_sculpt_moves_the_selected_vertex() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("u", typed("2")),
        ("v", typed("0")),
        ("deltaU", typed("1 mm")),
        ("deltaN", typed("4 mm")),
    ];
    part.panel(Kind::CvSculpt, &values);
    let SurfacingOperation::CvSculpt { offsets, .. } = surfacing(&part).operation() else {
        panic!("{:?}", part.last());
    };
    let moved = &offsets[0];
    assert_eq!((moved.u_index, moved.v_index), (2, 0));
    assert!(is_near(moved.delta_uvn, [0.1, 0.0, 0.4]));
    let outside = [("surfaces", selected([&surface])), ("u", typed("-1"))];
    part.assert_panel_refused(Kind::CvSculpt, &outside, "0 or more");
}

/// The vertices of the test surface are 2 cm apart. The panel of the sculpt opens with its falloff,
/// and a new size moves the neighbours too (#4405).
#[test]
fn a_falloff_moves_the_neighbours_of_the_selected_vertex() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("u", typed("0")),
        ("v", typed("0")),
        ("deltaN", typed("10 mm")),
        ("falloff", chosen("Linear")),
        ("falloffRadius", typed("40 mm")),
    ];
    part.panel(Kind::CvSculpt, &values);
    assert_eq!(part.shown("falloff"), chosen("Linear"));
    let made = surfacing(&part).operation().build_patch().unwrap();
    let heights = made.cv_grid.iter().map(|row| row[0][2]);
    let expected = [1.0, 0.5, 0.0, 0.0];
    let is_same = heights
        .clone()
        .zip(expected)
        .all(|(z, at)| (z - at).abs() < 1e-9);
    assert!(is_same, "{:?}", heights.collect::<Vec<_>>());
    let no_area = [
        ("falloff", chosen("Bell")),
        ("falloffRadius", typed("0 mm")),
    ];
    let values = [&[("surfaces", selected([&surface]))], &no_area[..]].concat();
    part.assert_panel_refused(Kind::CvSculpt, &values, "positive finite radius");
}

fn plane_at(part: &mut Fixture, x: &str) -> u64 {
    let base = ("base_plane", selected(["origin/plane/yz"]));
    identity_in(&part.panel(Kind::WorkPlaneOffset, &[base, ("distance", typed(x))]))
}

/// The vertices are at 0, 2, 4, and 6 cm. The plane moves from 3 cm to 2 cm, thus the mirrored
/// vertex is then the one at 4 cm.
#[test]
fn a_symmetric_sculpt_follows_its_plane() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let (first, second) = (plane_at(&mut part, "3 cm"), plane_at(&mut part, "2 cm"));
    let values = [
        ("surfaces", selected([&surface])),
        ("u", typed("0")),
        ("v", typed("0")),
        ("deltaN", typed("10 mm")),
        ("symmetryPlane", selected([&format!("plane/{first}")])),
    ];
    part.panel(Kind::CvSculpt, &values);
    let moved = part.doc.features().get(FeatureId(second)).unwrap();
    let moved = moved.definition().clone();
    part.doc.replace_feature(FeatureId(first), moved).unwrap();
    let snapshot = part.doc.to_eval_snapshot();
    let own = part.doc.features().features().last().unwrap().id();
    let made = surfacing(&part).resolve_with_snapshot(&snapshot, Some(own));
    let made = made.unwrap().build_patch().unwrap();
    let heights: Vec<_> = made.cv_grid.iter().map(|row| row[0][2]).collect();
    assert!(
        is_near([heights[0], heights[2], heights[3]], [1.0, 1.0, 0.0]),
        "{heights:?}"
    );
}

#[test]
fn a_symmetric_sculpt_moves_and_weights_both_sides() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let plane = format!("plane/{}", plane_at(&mut part, "3 cm"));
    let values = [
        ("surfaces", selected([&surface])),
        ("u", typed("0")),
        ("v", typed("0")),
        ("deltaU", typed("1 mm")),
        ("deltaN", typed("10 mm")),
        ("symmetryPlane", selected([&plane])),
        ("weight", PanelValue::Text("2.5".into())),
    ];
    part.panel(Kind::CvSculpt, &values);
    assert_eq!(part.shown("symmetryPlane"), selected([&plane]));
    assert_eq!(part.shown("weight"), PanelValue::Text("2.5".into()));
    let made = surfacing(&part).operation().build_patch().unwrap();
    let ends = [made.cv_grid[0][0], made.cv_grid[3][0]];
    assert!(is_near(ends[0], [0.1, 0.0, 1.0]), "{ends:?}");
    assert!(is_near(ends[1], [5.9, 0.0, 1.0]), "{ends:?}");
    let weights = made.weights.unwrap();
    let ends = [weights[0][0], weights[1][0], weights[3][0]];
    assert_eq!(ends, [2.5, 1.0, 2.5]);
    let zero = [("weight", PanelValue::Text("0".into()))];
    let values = [&values[..5], &zero[..]].concat();
    part.assert_panel_refused(Kind::CvSculpt, &values, "more than zero");
}

#[test]
fn a_deform_uses_its_axis_origin_range_and_lattice() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let mut values = vec![
        ("surfaces", selected([&surface])),
        ("mode", chosen("Twist")),
        ("magnitude", typed("30")),
        ("axis", chosen("Y")),
        ("axisOrigin", selected(["3,0,0"])),
        ("rangeMax", typed("0.5")),
    ];
    part.panel(Kind::Deform, &values);
    let SurfacingOperation::DeformSurface {
        kind,
        magnitude,
        axis,
        axis_origin,
        range_max,
        ..
    } = surfacing(&part).operation()
    else {
        panic!("{:?}", part.last());
    };
    assert_eq!((*kind, *axis), (SurfacingDeformKind::Twist, 1));
    assert_eq!((*magnitude, *range_max), (30.0, 0.5));
    assert_eq!(*axis_origin, Some([3.0, 0.0, 0.0]));
    values[1] = ("mode", chosen("Lattice"));
    values.push(("latticeU", typed("4")));
    part.panel(Kind::Deform, &values);
    let SurfacingOperation::DeformSurface { lattice_counts, .. } = surfacing(&part).operation()
    else {
        panic!("{:?}", part.last());
    };
    assert_eq!(*lattice_counts, Some([4, 3, 2]));
}
