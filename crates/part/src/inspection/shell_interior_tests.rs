// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the space inside the shells.
use crate::locators::tests::{Model, flat_surface};
use serde_json::{Value, json};
use std::f64::consts::PI;

fn sphere() -> Value {
    json!({ "shape": "sphere", "radius": "10 mm" })
}

fn interior(model: &mut Model) -> Option<(f64, [f64; 3])> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    evaluated.shell_interior().unwrap()
}

#[test]
fn a_closed_surface_encloses_its_inside() {
    let mut model = Model::with("surfacePrimitive", &sphere());
    let (volume, centroid) = interior(&mut model).expect("a closed sphere");
    assert!((volume - 4.0 / 3.0 * PI).abs() < 1e-3, "{volume}");
    let is_center = centroid.iter().all(|at| at.abs() < 1e-6);
    assert!(is_center, "{centroid:?}");
}

#[test]
fn an_open_surface_encloses_nothing_also_beside_a_closed_one() {
    let mut model = Model::with("networkSurface", &flat_surface());
    assert_eq!(interior(&mut model), None);
    model.add("surfacePrimitive", &sphere());
    assert_eq!(interior(&mut model), None);
}
