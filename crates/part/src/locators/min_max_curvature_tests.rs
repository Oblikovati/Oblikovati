// SPDX-License-Identifier: GPL-2.0-only
use super::{
    LocatorAnchor,
    tests::{DOWN, Model, flat_surface},
};
use crate::kernel::body_queries::{
    collect_unique_shapes,
    curvature_range::{CurvatureType, curvature_range, curvature_ranges},
    locator_geometry::edge_curvature,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const CURVATURE: &str = "Inspect.MinMaxCurvature";

fn choice(field: &str, value: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Choice(value.into()))
}

fn sphere(radius: &str) -> Value {
    json!({ "shape": "sphere", "radius": radius })
}

/// A surface that is straight along Y, with a bend near x = 5.
fn bent() -> Value {
    let profile = [[0.0, 0.0], [4.0, 0.0], [5.0, 0.0], [5.0, 1.0], [5.0, 5.0]];
    let row = |y: f64| profile.map(|[x, z]| [x, y, z]);
    json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
}

fn check(model: &mut Model, options: &[(String, PanelValue)]) -> Vec<String> {
    model
        .doc
        .add_locator(CURVATURE, &[], options, DOWN)
        .unwrap();
    let shown = model.shown();
    assert_eq!(shown.problem, None);
    shown.labels.into_iter().map(|label| label.1).collect()
}

#[test]
fn a_sphere_has_one_constant_curvature() {
    let mut model = Model::with("surfacePrimitive", &sphere("10 mm"));
    let texts = check(&mut model, &[]);
    // The normal points outward, thus the surface curves away from it, as `compute_surface_curvature`
    // also tells.
    assert_eq!(texts, ["constant: -0.1/mm"]);
}

#[test]
fn the_largest_curvature_is_at_the_bend() {
    let mut model = Model::with("networkSurface", &bent());
    let texts = check(&mut model, &[]);
    assert_eq!(texts.len(), 2);
    let [x, _, z] = model.shown().labels[1].3;
    assert!((4.0..5.5).contains(&x) && z.abs() < 0.5, "[{x}, {z}]");
}

#[test]
fn a_flat_surface_is_constant_and_the_gaussian_curvature_of_a_bend_also() {
    let mut model = Model::with("networkSurface", &flat_surface());
    assert_eq!(check(&mut model, &[]), ["constant: 0/mm"]);
    let mut model = Model::with("networkSurface", &bent());
    let gaussian = [choice("curvature", "Gaussian")];
    assert_eq!(check(&mut model, &gaussian), ["constant: 0/mm^2"]);
}

/// The profile of the surface has the same curvature as the surface, because it is straight along Y.
#[test]
fn the_limits_are_not_less_than_the_samples() {
    let mut model = Model::with("networkSurface", &bent());
    model.doc.add_locator(CURVATURE, &[], &[], DOWN).unwrap();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let anchors = evaluated.with_visible_surfaces(&model.doc, &model.doc.extras.locators[0]);
    let LocatorAnchor::Face(key) = &anchors.unwrap().anchors[0] else {
        panic!("expected a face");
    };
    let face = evaluated.locator_face(key).unwrap();
    let found = curvature_range(std::slice::from_ref(&face), CurvatureType::PrincipalMax).unwrap();
    let side = edge_curvature_along(&face);
    let error = (found.most.value.abs().max(found.least.value.abs()) - side).abs();
    assert!(error <= 1e-3 * side, "{found:?}, sampled {side}");
}

/// The searches of two kinds know the distances of each other, and that does not change a result.
#[test]
fn the_ranges_of_two_kinds_are_the_ones_of_each_kind() {
    let mut model = Model::with("networkSurface", &bent());
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    model.doc.add_locator(CURVATURE, &[], &[], DOWN).unwrap();
    let anchors = evaluated.with_visible_surfaces(&model.doc, &model.doc.extras.locators[0]);
    let LocatorAnchor::Face(key) = &anchors.unwrap().anchors[0] else {
        panic!("expected a face");
    };
    let faces = [evaluated.locator_face(key).unwrap()];
    let kinds = [CurvatureType::PrincipalMin, CurvatureType::PrincipalMax];
    let alone = kinds.map(|kind| curvature_range(&faces, kind).unwrap());
    assert_eq!(curvature_ranges(&faces, kinds).unwrap(), alone);
}

/// The largest curvature of the profile, which is the border y = 0, at 20,000 even places.
fn edge_curvature_along(face: &Shape) -> f64 {
    let edges = collect_unique_shapes(face, ShapeEnum::Edge, ShapeEnum::Shape).unwrap();
    let largest = |edge: &Shape| {
        let parts = (0..=20_000).map(|step| f64::from(step) / 20_000.0);
        parts
            .map(|part| edge_curvature(edge, part).unwrap())
            .fold(0.0, f64::max)
    };
    edges.iter().map(largest).fold(0.0, f64::max)
}
