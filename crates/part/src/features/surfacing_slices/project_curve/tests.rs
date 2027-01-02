// SPDX-License-Identifier: GPL-2.0-only
//! Project through its panel and its `features.add` arguments (#4405).
use super::{KIND_PROJECT_CURVE, disabled, is_shown};
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
    },
    surfacing::NurbsCurve3D,
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

type Pick = (&'static str, PanelValue);

/// The box of the fixture, and a line above and beside it.
fn over_box() -> (Fixture, [Pick; 2]) {
    let mut part = fixture();
    part.add_box();
    let faces = part.edges();
    let top = faces.iter().map(|(_, at)| at[2]).fold(f64::MIN, f64::max);
    let edges: Vec<_> = faces.iter().filter(|(_, at)| at[2] == top).collect();
    let middle =
        |axis: usize| edges.iter().map(|(_, at)| at[axis]).sum::<f64>() / edges.len() as f64;
    let center = [middle(0), middle(1), top];
    let face = part.face(center, [0.0, 0.0, 1.0]);
    let at = |x: f64| format!("{},{},{}", center[0] + x, center[1], top + 2.0);
    let points = [at(-0.2), at(-0.1), at(0.1), at(0.2)];
    part.panel(
        Kind::CvCurve,
        &[("points", selected(points.each_ref().map(String::as_str)))],
    );
    let id = part.doc.features().features().last().unwrap().id().0;
    let curve = ("curve", selected([&format!("feature:{id}")]));
    (part, [curve, ("surface", selected([&face]))])
}

fn with(picks: &[Pick; 2], more: &[Pick]) -> Vec<Pick> {
    picks.iter().chain(more).cloned().collect()
}

fn made(part: &Fixture) -> (Vec<NurbsCurve3D>, bool) {
    match part.last() {
        PartFeatureDefinition::Surfacing(made) => match made.operation() {
            SurfacingOperation::ProjectedCurves {
                curves, on_surface, ..
            } => (curves.clone(), *on_surface),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// The curve of a sketch is a source too, and the panel shows it again (#4405).
#[test]
fn a_sketch_line_goes_onto_the_face() {
    let (mut part, [_, surface]) = over_box();
    let mut sketch = Sketch2D::default();
    for (id, at) in [(21, [1.3, 0.5]), (22, [1.7, 0.5])] {
        sketch.add_point(SketchEntityId(id), at).unwrap();
    }
    let ends = [SketchEntityId(21), SketchEntityId(22)];
    sketch.add_line(SketchEntityId(23), ends).unwrap();
    let plane = SketchPlane::xy();
    let id = part.doc.add_sketch("Source", plane, sketch).unwrap();
    let curve = selected([&format!("sketch:{}/entity/23", id.0)]);
    let picks = [("curve", curve.clone()), surface];
    part.panel(
        Kind::ProjectCurve,
        &with(&picks, &[("vectorOptions", chosen("Z"))]),
    );
    assert!(!made(&part).0.is_empty());
    assert_eq!(part.shown("curve"), curve);
}

#[test]
fn a_projection_along_z_makes_a_curve_on_the_face() {
    let (mut part, picks) = over_box();
    let bodies = part.body_count();
    part.panel(
        Kind::ProjectCurve,
        &with(&picks, &[("vectorOptions", chosen("Z"))]),
    );
    let (curves, on_surface) = made(&part);
    assert_eq!((curves.len(), on_surface), (1, true));
    let height = curves[0].eval(curves[0].domain().0)[2];
    assert!(
        curves[0]
            .control_points
            .iter()
            .all(|at| (at[2] - height).abs() < 1e-7)
    );
    assert_eq!(part.body_count(), bodies + 1);
    assert_eq!(part.shown("create"), chosen("Curves On Surfaces"));
    part.assert_panel_shows_all_inputs();
}

/// The browser names this curve "Curve on Surface", thus it has the same report as a drawn curve.
#[test]
fn a_projected_curve_reports_its_surface_and_the_trim_that_uses_it() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    part.panel(
        Kind::CvCurve,
        &[("points", selected(["3,-1,2", "3,1,2", "3,5,2", "3,7,2"]))],
    );
    let line = part.doc.features().features().last().unwrap().id().0;
    let picks = |output: &str| {
        let curve = ("curve", selected([&format!("feature:{line}")]));
        let along = ("vectorOptions", chosen("Z"));
        vec![
            curve,
            ("surface", selected([&surface])),
            along,
            ("create", chosen(output)),
        ]
    };
    let free = part.clone_of().panel(Kind::ProjectCurve, &picks("Curves"));
    assert!(state(&free).is_null(), "{free}");
    let made = part.panel(Kind::ProjectCurve, &picks("Curves On Surfaces"));
    assert_eq!(state(&made)["usedByTrim"], false, "{made}");
    assert!(state(&made)["maxDistance"].as_f64().unwrap() < 1e-5);
    let face = part.face([1.0, 3.0, 0.0], [0.0, 0.0, 1.0]);
    let args = json!({ "toolRef": part.edge([3.0, 3.0, 0.0]), "trimMode": "keepInside",
        "targetFaceKey": face.trim_start_matches("face:") });
    part.try_add("trim", args).unwrap();
    let report = part
        .request("features.get", &json!({ "id": made["id"] }))
        .unwrap();
    assert_eq!(state(&report["feature"])["usedByTrim"], true, "{report}");
    assert!(state(&report["feature"])["maxDistance"].as_f64().unwrap() < 1e-5);
}

fn state(reply: &Value) -> &Value {
    &reply["outputs"]["surfaceReport"]["curveOnSurface"]
}

#[test]
fn a_projection_beside_the_target_is_refused() {
    let (mut part, picks) = over_box();
    let along_x = with(&picks, &[("vectorOptions", chosen("X"))]);
    part.assert_panel_refused(Kind::ProjectCurve, &along_x, "missed all surfaces");
}

#[test]
fn a_picked_axis_stays_for_a_principal_direction_and_goes_for_the_view() {
    let (mut part, picks) = over_box();
    let axis = ("vector", selected(["origin/axis/z"]));
    let before = part.clone_of();
    let option = |choice| ("vectorOptions", chosen(choice));
    part.assert_panel_refused(
        Kind::ProjectCurve,
        &with(&picks, &[option("Picked")]),
        "vector",
    );
    for choice in ["Picked", "Z"] {
        part = before.clone_of();
        part.panel(
            Kind::ProjectCurve,
            &with(&picks, &[option(choice), axis.clone()]),
        );
        assert_eq!(part.shown("vector"), axis.1);
        assert_eq!(part.shown("vectorOptions"), chosen(choice));
    }
    part = before;
    let view = ("viewDirection", PanelValue::Text("0,0,2".into()));
    part.panel(
        Kind::ProjectCurve,
        &with(&picks, &[option("View"), axis, view.clone()]),
    );
    assert_eq!(part.shown("vector"), selected([]));
    assert_eq!(part.shown("viewDirection"), view.1);
}

/// The lines with the vector in the panel of the newest feature, after the line of the target.
fn told_vector(part: &mut Fixture) -> Vec<String> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let mut lines = PartFeatureSlice::result_lines(&part.doc, &evaluated, None);
    let target = lines.remove(0);
    let features = part.doc.features().features();
    let is_body = |name: &str| target == format!("Target: body {name}");
    assert!(features.iter().any(|it| is_body(it.name())), "{target}");
    lines
}

#[test]
fn the_panel_tells_the_vector_object_and_the_direction() {
    let (before, picks) = over_box();
    let axis = ("vector", selected(["origin/axis/z"]));
    let down = ("viewDirection", PanelValue::Text("0,0,2".into()));
    let told = [
        (
            "Picked",
            vec!["Vector: Z Axis", "Direction: 0.000, 0.000, 1.000"],
        ),
        ("Z", vec!["Direction: 0.000, 0.000, 1.000"]),
        ("View", vec!["Direction: 0.000, 0.000, -1.000"]),
        ("Normal", vec![]),
    ];
    for (option, lines) in told {
        let mut part = before.clone_of();
        let more = [
            ("vectorOptions", chosen(option)),
            axis.clone(),
            down.clone(),
        ];
        part.panel(Kind::ProjectCurve, &with(&picks, &more));
        assert_eq!(told_vector(&mut part), lines, "{option}");
    }
}

#[test]
fn limits_and_the_kind_of_the_result_stay_with_the_feature() {
    let (mut part, picks) = over_box();
    let options = [
        ("create", chosen("Curves")),
        ("vectorOptions", chosen("Z")),
        ("limitProjection", ON),
        ("positiveDistance", typed("17.5 mm")),
        ("negativeDistance", typed("28.5 mm")),
    ];
    part.panel(Kind::ProjectCurve, &with(&picks, &options));
    assert!(!made(&part).1);
    assert_eq!(part.shown("create"), chosen("Curves"));
    assert_eq!(part.shown("limitProjection"), ON);
    assert_eq!(part.shown("positiveDistance"), typed("17.5 mm"));
    let (mut part, picks) = over_box();
    let mut near = options;
    near[4] = ("negativeDistance", typed("5 mm"));
    part.assert_panel_refused(
        Kind::ProjectCurve,
        &with(&picks, &near),
        "missed all surfaces",
    );
}

#[test]
fn a_normal_projection_has_no_vector_and_no_limit() {
    let (mut part, picks) = over_box();
    part.panel(
        Kind::ProjectCurve,
        &with(&picks, &[("vectorOptions", chosen("Normal"))]),
    );
    assert!(part.doc.ends_with_projection());
    assert_eq!(part.shown("vector"), selected([]));
    assert_eq!(part.shown("limitProjection"), OFF);
    let of = |choice| [("vectorOptions".into(), chosen(choice))].into();
    let all = [
        "refreshVector",
        "retainVector",
        "createVector",
        "limitProjection",
        "positiveDistance",
        "negativeDistance",
    ];
    assert_eq!(disabled(&of("Normal")), all);
    assert_eq!(disabled(&Default::default()), &all[4..]);
    assert!(is_shown("vector", &of("Picked")) && !is_shown("vector", &of("X")));
}

#[test]
fn an_unknown_argument_is_refused() {
    let (mut part, _) = over_box();
    let base = json!({ "curve": { "featureId": 1 }, "surface": "1", "vectorOptions": "z" });
    part.assert_refused(KIND_PROJECT_CURVE, &base, "vectorOptions", json!("side"));
    part.assert_refused(KIND_PROJECT_CURVE, &base, "limitProjection", json!("no"));
    part.assert_refused(KIND_PROJECT_CURVE, &base, "create", json!("mesh"));
}
