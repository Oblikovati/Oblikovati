// SPDX-License-Identifier: GPL-2.0-only
//! A circle and a line that crosses it make two regions, and each one can turn (#4432).
#[path = "full_width_slot_tests.rs"]
mod full_width_slot_tests;

use super::{PartFeatureKind, test_args_fixture::*};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use std::f64::consts::PI;

const RADIUS: f64 = 1.5;
const DIAMETER: u64 = 105;

/// A circle with its diameter, and the two half discs between them.
fn half_discs() -> (Fixture, String) {
    let mut part = fixture();
    let mut sketch = Sketch2D::default();
    let points = [[0.0, 0.0], [-RADIUS, 0.0], [RADIUS, 0.0]];
    for (id, at) in (101..).zip(points) {
        sketch.add_point(SketchEntityId(id), at).unwrap();
    }
    let [center, left, right] = [101, 102, 103].map(SketchEntityId);
    let circle = SketchEntityId(104);
    sketch.add_circle(circle, center, RADIUS).unwrap();
    let diameter = SketchEntityId(DIAMETER);
    sketch.add_line(diameter, [left, right]).unwrap();
    let added = part.doc.add_sketch("Half discs", SketchPlane::xy(), sketch);
    let sketch = format!("sketch:{}", added.unwrap().0);
    (part, sketch)
}

#[test]
fn each_half_disc_turns_into_the_same_sphere() {
    for index in [0, 1] {
        let (mut part, sketch) = half_discs();
        let values = [
            ("profile", selected([&format!("{sketch}/profile/{index}")])),
            ("axis", selected([&format!("{sketch}/entity/{DIAMETER}")])),
        ];
        part.panel(PartFeatureKind::Revolve, &values);
        part.assert_volume(4.0 / 3.0 * PI * RADIUS.powi(3));
    }
}
