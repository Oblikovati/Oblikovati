// SPDX-License-Identifier: GPL-2.0-only
//! A feature at the end of a long history computes only itself (#4432).
use super::test_args_fixture::{Fixture, fixture};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

const CUTS: usize = 50;

fn add_hole(part: &mut Fixture, hole: usize) {
    let [column, row] = [hole % 7, hole / 7].map(|at| 1.1 + 0.12 * at as f64);
    let first = 100 + 2 * hole as u64;
    let [center, border] = [first, first + 1].map(SketchEntityId);
    let mut circle = Sketch2D::default();
    circle.add_point(center, [column, row - 1.0]).unwrap();
    circle.add_circle(border, center, 0.025).unwrap();
    let name = format!("Hole{hole}");
    part.doc
        .add_sketch(&name, SketchPlane::xy(), circle)
        .unwrap();
    let cut = json!({ "sketchIndex": hole + 1, "distance": "20 mm", "operation": "cut" });
    part.add("extrude", cut);
}

#[test]
fn a_cut_at_the_end_of_a_long_history_computes_one_feature() {
    let mut part = fixture();
    part.add_box();
    for hole in 0..CUTS {
        let before = part.eval.total_feature_evaluations();
        add_hole(&mut part, hole);
        let computed = part.eval.total_feature_evaluations() - before;
        assert_eq!(computed, 1, "features that cut {hole} computed");
    }
    let hole = std::f64::consts::PI * 0.025 * 0.025 * 2.0;
    part.assert_volume(2.0 - CUTS as f64 * hole);
}

/// The deleted feature takes its parameters with it, and no other feature reads them.
#[test]
fn deleting_the_last_feature_computes_no_earlier_one() {
    let mut part = fixture();
    part.add_box();
    (0..3).for_each(|hole| add_hole(&mut part, hole));
    let before = part.eval.total_feature_evaluations();
    let last = part.doc.features().features().last().unwrap().id();
    part.doc.delete_feature(last).unwrap();
    part.volume();
    assert_eq!(part.eval.total_feature_evaluations(), before);
}
