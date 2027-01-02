// SPDX-License-Identifier: GPL-2.0-only
//! Each check of Check Model with a good and a bad object (#4405).
use super::{
    LocatorOptions,
    model_check::{ModelCheck, ModelDefect},
    tests::Model,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::UnitsOfMeasure;
use serde_json::{Value, json};

type Field = (String, PanelValue);

/// A flat surface between two corners. With `is_back` its first direction is the other one.
fn flat([low, high]: [[f64; 2]; 2], is_back: bool) -> Value {
    let row = |y: f64| {
        let mut ends = vec![[low[0], y, 0.0], [high[0], y, 0.0]];
        if is_back {
            ends.reverse();
        }
        ends
    };
    json!({ "uCurves": [row(low[1]), row(high[1])] })
}

fn curve(points: &[[f64; 3]], degree: u32) -> Value {
    json!({ "points": points, "degree": degree })
}

fn switch(field: &str, is_on: bool) -> Field {
    (field.into(), PanelValue::Toggle(is_on))
}

fn choice(field: &str, chosen: &str) -> Field {
    (field.into(), PanelValue::Choice(chosen.into()))
}

fn defects(model: &mut Model, fields: &[Field]) -> Vec<ModelDefect> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    evaluated.model_defects(&model.doc, fields, &[]).unwrap()
}

/// The problems of a model with these features.
fn problems(features: &[(&str, Value)], fields: &[Field]) -> Vec<String> {
    let (kind, args) = &features[0];
    let mut model = Model::with(kind, args);
    for (kind, args) in &features[1..] {
        model.add(kind, args);
    }
    let found = defects(&mut model, fields).into_iter();
    found.map(|it| it.problem).collect()
}

fn surfaces(all: &[Value], fields: &[Field]) -> Vec<String> {
    let all: Vec<_> = all
        .iter()
        .map(|it| ("networkSurface", it.clone()))
        .collect();
    problems(&all, fields)
}

fn curves(all: &[Value], fields: &[Field]) -> Vec<String> {
    let all: Vec<_> = all.iter().map(|it| ("cvCurve", it.clone())).collect();
    let fields = [&[choice("checkedKinds", "Curves")], fields].concat();
    problems(&all, &fields)
}

const UNIT: [[f64; 2]; 2] = [[0.0, 0.0], [5.0, 5.0]];

#[test]
fn a_copy_has_the_same_points_in_each_direction() {
    for is_back in [false, true] {
        let found = surfaces(&[flat(UNIT, false), flat(UNIT, is_back)], &[]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("Copy of "), "{found:?}");
    }
    let other = flat([[0.0, 0.0], [5.0, 5.0005]], false);
    let pair = [flat(UNIT, false), other];
    assert!(surfaces(&pair, &[]).is_empty());
    let within = choice("duplicateGeometry", "Duplicates Within Tolerance");
    assert!(surfaces(&pair, &[within])[0].starts_with("Duplicate of "));
    let off = choice("duplicateGeometry", "Off");
    assert!(surfaces(&[flat(UNIT, false), flat(UNIT, false)], &[off]).is_empty());
}

#[test]
fn a_tiny_span_has_its_length() {
    let fields = [
        switch("checkTinySpans", true),
        switch("checkShortEdges", false),
    ];
    let narrow = flat([[0.0, 0.0], [0.004, 5.0]], false);
    assert_eq!(surfaces(&[narrow], &fields), ["Tiny Span 0.04 mm"]);
    assert!(surfaces(&[flat(UNIT, false)], &fields).is_empty());
    let line = |length: f64| curve(&[[0.0; 3], [length, 0.0, 0.0]], 1);
    assert_eq!(curves(&[line(0.004)], &fields), ["Tiny Span 0.04 mm"]);
    assert!(curves(&[line(4.0)], &fields).is_empty());
}

/// The smallest radius of this trough is half² / depth.
#[test]
fn a_small_radius_is_found_on_surfaces_and_curves() {
    let fields = [switch("checkSmallRadius", true)];
    let trough = |depth: f64| {
        let row = |y: f64| [[-0.05, y, 0.0], [0.0, y, -depth], [0.05, y, 0.0]];
        json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
    };
    let found = surfaces(&[trough(0.5)], &fields);
    assert!(found[0].starts_with("Small Radius 0.05"), "{found:?}");
    assert!(surfaces(&[trough(0.01)], &fields).is_empty());
    let bend = |depth: f64| curve(&[[-0.05, 0.0, 0.0], [0.0, depth, 0.0], [0.05, 0.0, 0.0]], 2);
    let found = curves(&[bend(0.5)], &fields);
    assert!(found[0].starts_with("Small Radius 0.05"), "{found:?}");
    assert!(curves(&[bend(0.01)], &fields).is_empty());
}

#[test]
fn the_tip_of_a_cone_is_a_degenerate_edge() {
    let fields = [
        switch("checkDegenerate", true),
        switch("checkShortEdges", false),
    ];
    let cone = json!({
        "shape": "cone", "radius": "20 mm", "secondRadius": "0 mm", "height": "30 mm"
    });
    let found = problems(&[("surfacePrimitive", cone)], &fields);
    assert!(
        found.contains(&"Degenerate Edge 0 mm".to_owned()),
        "{found:?}"
    );
    assert!(surfaces(&[flat(UNIT, false)], &fields).is_empty());
}

#[test]
fn neighbours_with_opposite_normals_are_not_consistent() {
    let normals = [
        switch("checkVisualNormals", true),
        switch("checkGeometricNormals", true),
    ];
    let fields = [&normals[..], &[switch("checkShortEdges", false)]].concat();
    let pair = |is_back| [flat(UNIT, false), flat([[5.0, 0.0], [10.0, 5.0]], is_back)];
    assert!(surfaces(&pair(false), &fields).is_empty());
    assert_eq!(
        surfaces(&pair(true), &fields),
        ["Visual Normal", "Geometric Normal"]
    );
    assert!(
        surfaces(&pair(true), &normals).is_empty(),
        "the short edges come first"
    );
}

#[test]
fn a_gap_to_a_neighbour_uses_the_position_tolerance() {
    let fields = [switch("checkBoundary", true)];
    let pair = |gap: f64| {
        [
            flat(UNIT, false),
            flat([[5.0 + gap, 0.0], [10.0, 5.0]], false),
        ]
    };
    assert_eq!(surfaces(&pair(0.005), &fields), ["Boundary Gap 0.05 mm"]);
    assert!(surfaces(&pair(0.0005), &fields).is_empty());
    let own = (
        "checkGap".to_owned(),
        PanelValue::Expression("0.1 mm".into()),
    );
    let waiting = [fields[0].clone(), own.clone()];
    assert_eq!(
        surfaces(&pair(0.005), &waiting).len(),
        1,
        "the custom tolerances are off"
    );
    let custom = [fields[0].clone(), own, switch("customTolerances", true)];
    assert!(surfaces(&pair(0.005), &custom).is_empty());
    let line = |start: f64| curve(&[[start, 0.0, 0.0], [start + 3.0, 0.0, 0.0]], 1);
    assert_eq!(
        curves(&[line(0.0), line(3.005)], &fields),
        ["Boundary Gap 0.05 mm"]
    );
    assert!(curves(&[line(0.0), line(3.0)], &fields).is_empty());
}

#[test]
fn a_curve_that_leaves_its_plane_is_not_planar() {
    let fields = [switch("checkPlanar", true)];
    let twisted = |height: f64| {
        let points = [
            [0.0; 3],
            [1.0, 2.0, 0.0],
            [3.0, 2.0, height],
            [4.0, 0.0, 0.0],
        ];
        curve(&points, 3)
    };
    let found = curves(&[twisted(1.0)], &fields);
    assert!(found[0].starts_with("Not Planar "), "{found:?}");
    assert!(curves(&[twisted(0.0)], &fields).is_empty());
}

/// A curve of degree 1 turns at its knot. A curve of degree 2 is tangent there, but its curvature
/// jumps.
#[test]
fn a_knot_has_a_break_of_the_tangent_or_of_the_curvature() {
    let knots = switch("checkMultipleKnots", false);
    let corner = curve(&[[0.0; 3], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0]], 1);
    let found = curves(&[corner], std::slice::from_ref(&knots));
    assert_eq!(found, ["Internal Tangent Discontinuity 90 deg"]);
    let bends = curve(
        &[[0.0; 3], [1.0, 0.0, 0.0], [2.0, 3.0, 0.0], [6.0, 3.0, 0.0]],
        2,
    );
    let found = curves(std::slice::from_ref(&bends), std::slice::from_ref(&knots));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("Internal Curvature Discontinuity"));
    let loose = (
        "checkCurvature".to_owned(),
        PanelValue::Expression("1".into()),
    );
    let fields = [knots, loose, switch("customTolerances", true)];
    let found = curves(&[bends], &fields);
    assert!(found.len() <= 1, "{found:?}");
}

/// The kernel makes no surface with a wide gap, thus the bad case starts at the measured gaps.
#[test]
fn a_trimmed_border_is_on_its_surface() {
    let fields = [switch("checkTrimBoundary", true)];
    assert!(surfaces(&[flat(UNIT, false)], &fields).is_empty());
    let (options, units) = (LocatorOptions::default(), UnitsOfMeasure::default());
    let check = ModelCheck::new(&options, &units);
    let found = check.wide_trim_gaps([Some((0.02, [1.0; 3])), Some((0.03, [2.0; 3]))]);
    let texts: Vec<_> = found.iter().map(|it| it.problem.as_str()).collect();
    assert_eq!(
        texts,
        ["Trim Boundary Gap 0.2 mm", "Open Trim Boundary 0.3 mm"]
    );
    assert!(
        check
            .wide_trim_gaps([Some((0.005, [1.0; 3])), None])
            .is_empty()
    );
}

/// A surface that a trim divided has two faces with all its points in one body.
#[test]
fn two_parts_of_one_surface_are_trim_regions() {
    let mut model = Model::with("networkSurface", &flat(UNIT, false));
    model.add("networkSurface", &flat(UNIT, false));
    let fields = [
        switch("checkTrimRegions", true),
        choice("duplicateGeometry", "Off"),
    ];
    assert!(defects(&mut model, &fields).is_empty(), "two bodies");
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let units = UnitsOfMeasure::default();
    let options = LocatorOptions::shown(&fields, &units);
    let objects = evaluated.checked_objects(&model.doc, &options, &[]);
    let mut objects = objects.unwrap();
    objects[1].body = objects[0].body;
    let found = ModelCheck::new(&options, &units).pair_defects(&objects);
    let found: Vec<_> = found.unwrap().into_iter().map(|it| it.problem).collect();
    assert_eq!(found, ["Trim Regions 2"]);
}

#[test]
fn the_list_of_kinds_chooses_surfaces_or_curves() {
    let mut model = Model::with("networkSurface", &flat([[0.0, 0.0], [0.005, 5.0]], false));
    model.add("cvCurve", &curve(&[[0.0; 3], [0.002, 0.0, 0.0]], 1));
    let count = |model: &mut Model, kinds: &str| {
        let found = defects(model, &[choice("checkedKinds", kinds)]);
        let on_curve = found
            .iter()
            .filter(|it| it.surface.starts_with("edge:"))
            .count();
        [found.len(), on_curve]
    };
    assert_eq!(count(&mut model, "Surfaces"), [2, 0]);
    assert_eq!(count(&mut model, "Curves"), [1, 1]);
    assert_eq!(count(&mut model, "Both"), [3, 1]);
}

#[test]
fn the_full_report_also_has_the_good_objects() {
    let all = [
        flat([[0.0, 0.0], [0.005, 5.0]], false),
        flat([[7.0, 0.0], [9.0, 5.0]], false),
    ];
    assert_eq!(surfaces(&all, &[]).len(), 2);
    let found = surfaces(&all, &[choice("report", "All")]);
    assert_eq!((found.len(), found[2].as_str()), (3, "OK"));
}

#[test]
fn a_picked_body_is_active_with_all_its_surfaces() {
    let mut model = Model::with("networkSurface", &flat([[0.0, 0.0], [0.005, 5.0]], false));
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let key = body.body_reference_key(evaluated.scope(), evaluated.document_guid());
    let body = format!(
        "body:{}",
        crate::kernel::body_queries::hex_key(key.unwrap())
    );
    let active = [choice("checkedObjects", "Active")];
    let found = evaluated.model_defects(&model.doc, &active, &[body]);
    assert_eq!(found.unwrap().len(), 2);
}

#[test]
fn the_normal_checks_and_the_tolerances_wait_for_their_switches() {
    let model = Model::with("networkSurface", &flat(UNIT, false));
    let waiting = |fields: &[Field]| {
        let panel = model.doc.model_check_panel("Inspect.CheckModel", fields);
        panel.disabled_fields.into_iter().collect::<Vec<_>>()
    };
    let normals = ["checkGeometricNormals", "checkVisualNormals"];
    let tolerances = ["checkAngle", "checkCurvature", "checkGap"];
    let custom = switch("customTolerances", true);
    assert_eq!(waiting(&[custom]), normals);
    assert_eq!(waiting(&[switch("checkShortEdges", false)]), tolerances);
}
