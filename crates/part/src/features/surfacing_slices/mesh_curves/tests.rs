// SPDX-License-Identifier: GPL-2.0-only
//! Curves on meshes through the arguments and through the panel (#4405).
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind,
        surfacing_slices::surface_repair::add_mesh,
        test_args_fixture::{Fixture, OFF, chosen, fixture, selected},
    },
    surfacing::mesh::{joined_meshes, test_sheets::sheet},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// A half pipe along X, and a curve of degree 3 at 2 cm above its floor.
fn curve_over_mesh() -> (Fixture, [String; 2]) {
    let mut part = fixture();
    let pipe = sheet(20, |_, y| (36.0 - (y - 5.0).powi(2)).sqrt() - 6.0);
    let mesh = add_mesh(&mut part, &pipe);
    let curve = part.add("cvCurve", source(5.0));
    (part, [format!("feature:{}", curve["id"]), mesh])
}

fn source(x: f64) -> Value {
    let points = [1.0, 4.0, 6.0, 9.0].map(|y| [x, y, 2.0]);
    json!({ "points": points, "degree": 3 })
}

fn id_of(selection: &str) -> u64 {
    let (_, id) = selection.split_once(':').unwrap();
    id.parse().unwrap()
}

fn reference(selection: &str) -> Value {
    json!({ "featureId": id_of(selection) })
}

/// The points of each curve of the feature `id`, as it is after an evaluation.
fn curves(part: &mut Fixture, id: u64) -> Vec<Vec<[f64; 3]>> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let id = crate::feature::FeatureId(id);
    let PartFeatureDefinition::Surfacing(made) = part.doc.features().get(id).unwrap().definition()
    else {
        panic!("expected a surface feature");
    };
    let sources = crate::features::wire_surfacing_refs::live_snapshot(&part.doc, &evaluated, &[]);
    let SurfacingOperation::ProjectedCurves { curves, .. } =
        made.resolve_with_snapshot(&sources, Some(id)).unwrap()
    else {
        panic!("{made:?}");
    };
    assert!(curves.iter().all(|curve| curve.degree == 1));
    curves.into_iter().map(|it| it.control_points).collect()
}

fn newest(part: &mut Fixture) -> Vec<Vec<[f64; 3]>> {
    let id = part.doc.features().features().last().unwrap().id().0;
    curves(part, id)
}

fn assert_range(curves: &[Vec<[f64; 3]>], axis: usize, expected: [f64; 2]) {
    let places = curves.iter().flatten().map(|at| at[axis]);
    let low = places.clone().fold(f64::MAX, f64::min);
    let high = places.fold(f64::MIN, f64::max);
    let gaps = [low - expected[0], high - expected[1]];
    assert!(gaps.iter().all(|gap| gap.abs() < 1e-6), "{low} to {high}");
}

fn along(curve: &str, mesh: &str) -> Value {
    json!({ "operation": "projectAlong", "meshes": [reference(mesh)],
            "others": [reference(curve)], "direction": [0.5, 0, -1] })
}

#[test]
fn a_projection_along_a_vector_follows_its_curve_and_keeps_the_vector() {
    let (mut part, [curve, mesh]) = curve_over_mesh();
    let made = part.add("meshCurves", along(&curve, &mesh))["id"]
        .as_u64()
        .unwrap();
    // The floor is at z = 0 in the middle, 2 cm below the curve.
    assert_range(
        &curves(&mut part, made),
        0,
        [6.0, 5.5 + 0.5 * (6.0 - 20.0_f64.sqrt()) + 0.5],
    );
    part.assert_panel_shows_all_inputs();
    let lines = super::source_lines(&part.doc, crate::feature::FeatureId(made));
    assert_eq!(lines[0], "Direction: 0.500, 0.000, -1.000");
    assert!(
        lines[1].starts_with("Curve: ") && lines[2].starts_with("Mesh: "),
        "{lines:?}"
    );
    let edit = json!({ "id": id_of(&curve), "args": source(2.0) });
    part.request("features.edit", &edit).unwrap();
    assert_range(
        &curves(&mut part, made),
        0,
        [3.0, 3.0 + 0.5 * (6.0 - 20.0_f64.sqrt())],
    );
}

#[test]
fn a_projection_without_a_link_stays_when_its_curve_moves() {
    let (mut part, [curve, mesh]) = curve_over_mesh();
    let mut args = along(&curve, &mesh);
    args["linked"] = json!(false);
    args["direction"] = json!([0, 0, 1]);
    let made = part.add("meshCurves", args)["id"].as_u64().unwrap();
    let edit = json!({ "id": id_of(&curve), "args": source(2.0) });
    part.request("features.edit", &edit).unwrap();
    assert_range(&curves(&mut part, made), 0, [5.0, 5.0]);
}

#[test]
fn a_normal_projection_goes_to_the_nearest_places() {
    let (mut part, [curve, mesh]) = curve_over_mesh();
    let args = json!({ "operation": "projectNormal", "meshes": [reference(&mesh)],
                       "others": [reference(&curve)] });
    part.add("meshCurves", args.clone());
    let found = newest(&mut part);
    assert_eq!(found.len(), 1);
    // The axis of the pipe is at y = 5 and z = -6, thus the end goes to the axis.
    let scale = 6.0 / (4.0_f64.powi(2) + 8.0_f64.powi(2)).sqrt();
    let places = found[0].iter().map(|at| at[1]);
    let low = places.fold(f64::MAX, f64::min);
    assert!((low - (5.0 - 4.0 * scale)).abs() < 0.1, "{low}");
    part.assert_panel_shows_all_inputs();
    part.assert_refused("meshCurves", &args, "direction", json!([0, 0, 1]));
    part.assert_refused("meshCurves", &args, "others", json!([]));
}

#[test]
fn a_miss_makes_no_feature() {
    let (mut part, [_, mesh]) = curve_over_mesh();
    let far = part.add("cvCurve", source(40.0));
    let args = json!({ "operation": "projectAlong", "meshes": [reference(&mesh)],
                       "others": [{ "featureId": far["id"] }], "direction": [0, 0, 1] });
    let cause = part.try_add("meshCurves", args).unwrap_err();
    assert!(cause.contains("No projection"), "{cause}");
}

#[test]
fn the_borders_and_the_crossings_are_one_feature_each() {
    let mut part = fixture();
    let flat = sheet(4, |_, _| 0.0);
    let mut far = flat.clone();
    far.vertices.iter_mut().for_each(|at| at[0] += 20.0);
    let two = add_mesh(&mut part, &joined_meshes(&[flat, far]));
    let borders = |numbers: Value| {
        json!({ "operation": "borders", "meshes": [reference(&two)], "borders": numbers,
                "linked": true })
    };
    part.add("meshCurves", borders(Value::Null));
    assert_eq!(newest(&mut part).len(), 2);
    part.add("meshCurves", borders(json!([1])));
    assert_range(&newest(&mut part), 0, [20.0, 30.0]);
    part.assert_panel_shows_all_inputs();
    part.assert_refused("meshCurves", &borders(Value::Null), "borders", json!([2]));

    let slope = add_mesh(&mut part, &sheet(4, |x, _| x - 3.0));
    let crossed = json!({ "operation": "intersect", "meshes": [reference(&two)],
                          "others": [reference(&slope)], "linked": true });
    part.add("meshCurves", crossed.clone());
    assert_range(&newest(&mut part), 0, [3.0, 3.0]);
    part.assert_panel_shows_all_inputs();
    part.assert_refused("meshCurves", &crossed, "others", json!([reference(&two)]));
}

fn panel_values<'a>(
    curve: &str,
    mesh: &str,
    more: &[(&'a str, PanelValue)],
) -> Vec<(&'a str, PanelValue)> {
    let picks = [("curves", selected([curve])), ("meshes", selected([mesh]))];
    picks.into_iter().chain(more.iter().cloned()).collect()
}

#[test]
fn the_panel_projects_along_the_view_or_from_the_eye() {
    let (mut part, [curve, mesh]) = curve_over_mesh();
    let view = |text: &str| [("viewDirection", PanelValue::Text(text.into()))];
    part.assert_panel_refused(
        Kind::MeshCurves,
        &panel_values(&curve, &mesh, &[]),
        "a view",
    );
    part.panel(
        Kind::MeshCurves,
        &panel_values(&curve, &mesh, &view("0,0,7")),
    );
    assert_range(&newest(&mut part), 1, [1.0, 9.0]);
    // The rays from y = 5 and z = 8 make a wider curve.
    part.panel(
        Kind::MeshCurves,
        &panel_values(&curve, &mesh, &view("eye 5,5,8")),
    );
    let found = newest(&mut part);
    let low = found[0].iter().map(|at| at[1]).fold(f64::MAX, f64::min);
    assert!(low < 0.01, "{low}");
}

#[test]
fn the_panel_takes_an_axis_and_the_normals() {
    let (mut part, [curve, mesh]) = curve_over_mesh();
    let axis = [
        ("vectorOptions", chosen("Picked")),
        ("vector", selected(["origin/axis/z"])),
    ];
    part.panel(Kind::MeshCurves, &panel_values(&curve, &mesh, &axis));
    assert_range(&newest(&mut part), 1, [1.0, 9.0]);
    let normal = [("operation", chosen("Project Normal")), ("linked", OFF)];
    part.try_panel(Kind::MeshCurves, &panel_values(&curve, &mesh, &normal))
        .unwrap();
    assert_eq!(newest(&mut part).len(), 1);
}
