// SPDX-License-Identifier: GPL-2.0-only
//! The rail, square, revolve, primitive, curve-edit, keypoint, untrim, and mesh panels (#4395).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    surfacing::NurbsCurve3D,
    tolerances::COARSE_SOLVER_TOL,
    vec3,
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

/// A sketch with lines between the given points; gives the selector of each line.
fn lines<const N: usize>(part: &mut Fixture, name: &str, ends: [[[f64; 2]; 2]; N]) -> [String; N] {
    let mut sketch = Sketch2D::default();
    for (first, ends) in (100..).step_by(3).zip(ends) {
        for (offset, at) in (1..).zip(ends) {
            let point = SketchEntityId(first + offset);
            sketch.add_point(point, at).unwrap();
        }
        let points = [first + 1, first + 2].map(SketchEntityId);
        sketch.add_line(SketchEntityId(first), points).unwrap();
    }
    let sketch = part.doc.add_sketch(name, SketchPlane::xy(), sketch);
    let sketch = sketch.unwrap().0;
    std::array::from_fn(|number| format!("sketch:{sketch}/entity/{}", 100 + 3 * number))
}

fn surfacing(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.last() {
        PartFeatureDefinition::Surfacing(surface) => surface,
        other => panic!("{other:?}"),
    }
}

fn curve(part: &Fixture) -> &NurbsCurve3D {
    match surfacing(part).operation() {
        SurfacingOperation::Curve3D { curve, .. } => curve,
        other => panic!("{other:?}"),
    }
}

fn ends(part: &Fixture) -> [[f64; 3]; 2] {
    let (start, end) = curve(part).domain();
    [start, end].map(|at| curve(part).eval(at))
}

fn assert_at(found: [f64; 3], expected: [f64; 3]) {
    let distance = vec3::dist(found, expected);
    assert!(distance < COARSE_SOLVER_TOL, "{found:?} != {expected:?}");
}

/// The points of the surface at the four corners of its parameters.
fn corners(part: &Fixture) -> [[f64; 3]; 4] {
    let patch = surfacing(part).operation().build_patch().unwrap();
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    [(u0, v0), (u1, v0), (u0, v1), (u1, v1)].map(|(u, v)| patch.eval(u, v))
}

fn assert_corner(part: &Fixture, point: [f64; 3]) {
    let corners = corners(part);
    let is_at = |corner: &[f64; 3]| vec3::dist(*corner, point) < COARSE_SOLVER_TOL;
    assert!(corners.iter().any(is_at), "{point:?} in {corners:?}");
}

const FRAME: [[[f64; 2]; 2]; 4] = [
    [[0.0, 0.0], [6.0, 0.0]],
    [[0.0, 4.0], [6.0, 4.0]],
    [[0.0, 0.0], [0.0, 4.0]],
    [[6.0, 0.0], [6.0, 4.0]],
];

#[test]
fn a_rail_surface_moves_the_profile_along_one_or_two_rails() {
    let mut part = fixture();
    let [first, second, profile, _] = lines(&mut part, "Frame", FRAME);
    let mut values = vec![
        ("profile", selected([&profile])),
        ("rail1", selected([&first])),
    ];
    part.panel(Kind::RailSurface, &values);
    assert_corner(&part, [6.0, 4.0, 0.0]);
    values.push(("rail2", selected([&second])));
    part.panel(Kind::RailSurface, &values);
    assert_eq!(surfacing(&part).input_refs().sketch_curve_refs.len(), 3);
    assert_corner(&part, [6.0, 4.0, 0.0]);
    part.assert_panel_refused(Kind::RailSurface, &values[..1], "rail1");
}

#[test]
fn a_square_surface_fills_the_frame_of_four_curves() {
    let mut part = fixture();
    let sides = lines(&mut part, "Frame", FRAME);
    let ids = ["c0", "c1", "d0", "d1"];
    let mut values: Vec<_> = ids
        .into_iter()
        .zip(&sides)
        .map(|(id, side)| (id, selected([side])))
        .collect();
    values.push(("crown", typed("5 mm")));
    part.panel(Kind::SquareSurface, &values);
    let SurfacingOperation::Square { crown, .. } = surfacing(&part).operation() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(*crown, 0.5);
    for corner in [
        [0.0, 0.0, 0.0],
        [6.0, 0.0, 0.0],
        [0.0, 4.0, 0.0],
        [6.0, 4.0, 0.0],
    ] {
        assert_corner(&part, corner);
    }
}

#[test]
fn a_revolved_surface_turns_the_profile_about_the_axis() {
    let mut part = fixture();
    let [profile] = lines(&mut part, "Profile", [[[3.0, 0.0], [3.0, 4.0]]]);
    let values = [
        ("profile", selected([&profile])),
        ("axis", selected(["origin/axis/y"])),
        ("angle", typed("90 deg")),
    ];
    part.panel(Kind::RevolvedSurface, &values);
    assert_corner(&part, [3.0, 4.0, 0.0]);
    assert_corner(&part, [0.0, 4.0, -3.0]);
    part.assert_panel_refused(Kind::RevolvedSurface, &values[..1], "axis");
}

#[test]
fn a_mixture_of_references_and_explicit_curves_is_refused() {
    let mut part = fixture();
    let line =
        json!({ "degree": 1, "controlPoints": [[0, 0, 0], [0, 4, 0]], "knots": [0, 0, 1, 1] });
    let rail =
        json!({ "degree": 1, "controlPoints": [[0, 0, 0], [6, 0, 0]], "knots": [0, 0, 1, 1] });
    part.add("rail", json!({ "profile": line, "rail1": rail }));
    assert_corner(&part, [6.0, 4.0, 0.0]);
    lines(&mut part, "Rail", [[[0.0, 0.0], [6.0, 0.0]]]);
    let sketch = part.doc.sketches().sketches().last().unwrap().id().0;
    let reference = json!({ "sketchIndex": part.position(sketch), "entityId": 0 });
    let base = json!({ "profile": line });
    let mut mixed = base;
    mixed["rail1"] = reference;
    let error = part.try_add("rail", mixed).unwrap_err();
    assert!(error.contains("all curves as references"), "{error}");
}

#[test]
fn a_primitive_has_its_position_axis_and_sizes() {
    let mut part = fixture();
    let plane = [
        ("shape", chosen("Plane")),
        ("position", selected(["1,2,3"])),
        ("width", typed("4 cm")),
        ("depth", typed("20 mm")),
        ("history", ON),
    ];
    part.panel(Kind::SurfacePrimitive, &plane);
    for corner in [
        [-1.0, 1.0, 3.0],
        [3.0, 1.0, 3.0],
        [-1.0, 3.0, 3.0],
        [3.0, 3.0, 3.0],
    ] {
        assert_corner(&part, corner);
    }
    let cylinder = [
        ("shape", chosen("Cylinder")),
        ("axis", selected(["origin/axis/x"])),
        ("radius", typed("1 cm")),
        ("height", typed("5 cm")),
        ("capped", ON),
        ("history", ON),
    ];
    part.panel(Kind::SurfacePrimitive, &cylinder);
    let body = surfacing(&part).operation().build_body_model().unwrap();
    assert_eq!(body.faces.len(), 3);
    let is_top = |vertex: &[f64]| (vertex[0] - 5.0).abs() < COARSE_SOLVER_TOL;
    assert!(body.vertices.iter().any(|vertex| is_top(&vertex.position)));
}

#[test]
fn each_primitive_shape_shows_its_inputs_again() {
    let mut part = fixture();
    let half_turn = || ("sweep", typed("180 deg"));
    for shape in ["Cube", "Sphere", "Cone", "Torus"] {
        let mut values = vec![
            ("shape", chosen(shape)),
            ("position", selected(["1,1,1"])),
            ("history", ON),
        ];
        if shape != "Cube" {
            values.push(half_turn());
        }
        part.panel(Kind::SurfacePrimitive, &values);
    }
    let thick = [
        ("shape", chosen("Torus")),
        ("majorRadius", typed("4 mm")),
        ("minorRadius", typed("5 mm")),
    ];
    part.assert_panel_refused(
        Kind::SurfacePrimitive,
        &thick,
        "minor radius must be smaller",
    );
    let base = json!({ "shape": "sphere", "radius": "4 mm" });
    part.assert_refused("surfacePrimitive", &base, "height", json!("5 mm"));
}

#[test]
fn a_curve_is_reversed_offset_and_rounded() {
    let mut part = fixture();
    let [along, across] = lines(
        &mut part,
        "Corner",
        [[[0.0, 0.0], [6.0, 0.0]], [[0.0, 0.0], [0.0, 4.0]]],
    );
    let base = ("curve", selected([&along]));
    part.panel(Kind::EditCurve, std::slice::from_ref(&base));
    assert_at(ends(&part)[0], [6.0, 0.0, 0.0]);
    let mut offset = vec![
        base.clone(),
        ("operation", chosen("Offset")),
        ("distance", typed("10 mm")),
    ];
    part.assert_panel_refused(Kind::EditCurve, &offset, "plane");
    offset.push(("plane", selected(["origin/plane/xy"])));
    part.panel(Kind::EditCurve, &offset);
    assert_at(ends(&part)[0], [0.0, 1.0, 0.0]);
    let fillet = [
        base,
        ("second", selected([&across])),
        ("radius", typed("1 cm")),
    ];
    part.panel(Kind::CurveFillet, &fillet);
    let middle = 1.0 - 0.5_f64.sqrt();
    let (start, end) = curve(&part).domain();
    assert_at(
        curve(&part).eval(0.5 * (start + end)),
        [middle, middle, 0.0],
    );
}

#[test]
fn an_edited_curve_follows_its_source() {
    let mut part = fixture();
    let points = |end: f64| json!([[0, 0, 0], [end, 0, 0]]);
    part.add(
        "keypointCurve",
        json!({ "shape": "line", "points": points(6.0) }),
    );
    let source = part.doc.features().features().last().unwrap().id().0;
    let args = json!({
        "curve": { "featureId": source },
        "operation": "offset",
        "plane": "origin/plane/xy",
        "distance": "1 cm",
    });
    part.add("editCurve", args);
    assert_at(ends(&part)[1], [6.0, 1.0, 0.0]);
    let follows = surfacing(&part).clone();
    let mut request = oblikovati_api::wire::EditFeatureArgs {
        id: source,
        ..Default::default()
    };
    request.args = oblikovati_api::json::JsonValue(Some(json!({ "points": points(9.0) })));
    let request = serde_json::to_string(&request).unwrap();
    let method = oblikovati_api::wire::METHOD_FEATURES_EDIT;
    PartFeatureSlice::dispatch_wire(&mut part.doc, &mut part.eval, method, &request).unwrap();
    let snapshot = part.doc.to_eval_snapshot();
    let made = follows.resolve_with_snapshot(&snapshot, None).unwrap();
    let SurfacingOperation::Curve3D { curve, .. } = made else {
        panic!("{made:?}");
    };
    assert_at(curve.eval(curve.domain().1), [9.0, 1.0, 0.0]);
}

/// The panel of the last feature has a measured distance, or no row for it.
fn assert_shows_deviation(part: &Fixture, expected: bool) {
    let id = part.doc.features().features().last().unwrap().id();
    let (_, shown) = super::panel_edit::shown_values(&part.doc, id).unwrap();
    let is_shown = super::shown_fields::is_shown("Surface.EditCurve", "achievedDeviation", &shown);
    assert_eq!(is_shown, expected, "{shown:?}");
}

#[test]
fn a_reversed_curve_shows_no_deviation() {
    let mut part = fixture();
    part.panel(
        Kind::CvCurve,
        &[("points", selected(["0,0,0", "1,2,1", "3,-1,2", "5,0,0"]))],
    );
    let source = part.doc.features().features().last().unwrap().id().0;
    let args = json!({ "curve": { "featureId": source }, "operation": "reverse" });
    part.add("editCurve", args);
    assert_shows_deviation(&part, false);
}

#[test]
fn a_curve_is_rebuilt_and_faired() {
    let mut part = fixture();
    let points = ["0,0,0", "1,2,1", "3,-1,2", "5,0,0"];
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    let source = format!(
        "feature:{}",
        part.doc.features().features().last().unwrap().id().0
    );
    let base = ("curve", selected([&source]));
    let before = part.clone_of();
    let rebuild = [
        base.clone(),
        ("rebuildType", chosen("Uniform Knots")),
        ("changeCvs", ON),
        ("cvs", typed("9")),
    ];
    part.panel(Kind::RebuildCurve, &rebuild);
    assert_eq!(curve(&part).control_points.len(), 9);
    assert_shows_deviation(&part, true);
    part = before.clone_of();
    let fair = [base, ("operation", chosen("Fair")), ("lockEnds", OFF)];
    part.panel(Kind::EditCurve, &fair);
    assert_at(ends(&part)[1], [5.0, 0.0, 0.0]);
}

#[test]
fn a_projected_curve_stays_on_the_surface() {
    let mut part = fixture();
    let sphere = [("shape", chosen("Sphere")), ("radius", typed("5 cm"))];
    part.panel(Kind::SurfacePrimitive, &sphere);
    let surface = part.doc.features().features().last().unwrap().id().0;
    let surface = format!("feature:{surface}");
    let points = ("points", selected(["1,1,8", "2,3,8"]));
    part.panel(Kind::KeypointCurve, &[points]);
    let source = format!(
        "feature:{}",
        part.doc.features().features().last().unwrap().id().0
    );
    let project = [
        ("curve", selected([&source])),
        ("operation", chosen("Project")),
        ("surfaces", selected([&surface])),
        ("plane", selected(["origin/plane/xy"])),
    ];
    part.panel(Kind::EditCurve, &project);
    let (start, end) = curve(&part).domain();
    for step in 0..=10 {
        let point = curve(&part).eval(start + 0.1 * f64::from(step) * (end - start));
        assert!((vec3::norm(point) - 5.0).abs() < 1e-3, "{point:?}");
    }
    assert_at(ends(&part)[0], [1.0, 1.0, 23.0_f64.sqrt()]);
}

#[test]
fn a_keypoint_curve_is_a_line_an_arc_or_a_circle() {
    let mut part = fixture();
    let arc = [
        ("shape", chosen("Arc")),
        ("points", selected(["2,0,0", "0,2,0", "-2,0,0"])),
    ];
    part.panel(Kind::KeypointCurve, &arc);
    assert_at(ends(&part)[1], [-2.0, 0.0, 0.0]);
    let circle = [
        ("shape", chosen("Circle")),
        ("points", selected(["1,0,0"])),
        ("axis", selected(["origin/axis/x"])),
        ("radius", typed("30 mm")),
    ];
    part.panel(Kind::KeypointCurve, &circle);
    let start = ends(&part)[0];
    assert!((vec3::dist(start, [1.0, 0.0, 0.0]) - 3.0).abs() < COARSE_SOLVER_TOL);
    assert!((start[0] - 1.0).abs() < COARSE_SOLVER_TOL);
    part.assert_panel_refused(Kind::KeypointCurve, &arc[1..], "points");
}

#[test]
fn an_untrim_restores_the_full_surface() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    part.assert_panel_refused(
        Kind::UntrimSurface,
        &[("surfaces", selected([&surface]))],
        "trimmed",
    );
    let line = lines(&mut part, "Cut", [[[3.0, 0.0], [3.0, 6.0]]]);
    let trim = [
        ("surfaces", selected([&surface])),
        ("tool", selected([&line[0]])),
    ];
    part.panel(Kind::Trim, &trim);
    let trimmed = format!(
        "feature:{}",
        part.doc.features().features().last().unwrap().id().0
    );
    part.panel(Kind::UntrimSurface, &[("surfaces", selected([&trimmed]))]);
    let body = surfacing(&part).operation().build_body_model().unwrap();
    assert!(body.faces[0].loops.is_empty());
}

#[test]
fn a_surface_becomes_a_mesh_that_the_mesh_tools_change() {
    let mut part = fixture();
    let sphere = [("shape", chosen("Sphere")), ("radius", typed("5 cm"))];
    part.panel(Kind::SurfacePrimitive, &sphere);
    let newest = |part: &Fixture| {
        let id = part.doc.features().features().last().unwrap().id().0;
        ("surfaces", selected([&format!("feature:{id}")]))
    };
    let values = [newest(&part)];
    part.panel(Kind::EditMesh, &values);
    let faces = |part: &Fixture| {
        let surface = surfacing(part);
        let made = surface.operation();
        let made = made.build_body_model_with_options(&surface.eval_options());
        made.unwrap().faces.len()
    };
    let full = faces(&part);
    assert!(full > 60, "{full}");
    let reduce = [
        newest(&part),
        ("operation", chosen("Reduce")),
        ("triangles", typed("20")),
    ];
    part.panel(Kind::EditMesh, &reduce);
    let reduced = faces(&part);
    assert!((4..=20).contains(&reduced), "{reduced}");
    let offset = |part: &Fixture, output: &str| {
        let distance = ("distance", typed("0.1 mm"));
        let operation = ("operation", chosen("Offset"));
        [
            newest(part),
            operation,
            distance,
            ("output", chosen(output)),
        ]
    };
    let again = offset(&part, "Offset");
    part.panel(Kind::EditMesh, &again);
    assert_eq!(
        faces(&part),
        reduced,
        "the second edit uses the edited mesh"
    );
    let closed = offset(&part, "Solid");
    part.panel(Kind::EditMesh, &closed);
    assert!(
        faces(&part) >= 2 * reduced,
        "two sides, and a wall at a border"
    );
    let smooth: [(&str, PanelValue); 3] = [
        newest(&part),
        ("operation", chosen("Smooth")),
        ("strength", typed("2")),
    ];
    part.assert_panel_refused(Kind::EditMesh, &smooth, "strength");
}
