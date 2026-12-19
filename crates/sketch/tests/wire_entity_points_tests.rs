// SPDX-License-Identifier: GPL-2.0-only
#![allow(unused_crate_dependencies)]
//! Regression tests for explicit-point curve creation through `sketch.addAssociativeEntity`.

mod wire_harness;

use oblikovati_api::wire::*;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use wire_harness::{Harness, add_empty_test_sketch, call_raw_err, seed_arc_entity};

/// Regression for the ignored `set_curve_construction` result in `add_line_entity`
/// (PR #4374 review): a construction line must come back flagged, and the shared
/// `add_free_points` path must give arcs their own center/start/end points.
#[test]
fn associative_line_and_arc_build_from_explicit_points() {
    let mut h = Harness::new();
    let sk = add_empty_test_sketch(&mut h, "PointsSk", SketchPlane::xy());
    let line: AddSketchEntityResult = h.call(
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![3.0, 4.0])]),
            construction: true,
            ..Default::default()
        },
    );
    let arc_id = seed_arc_entity(&mut h, sk);
    let geom = sketch_geometry(&h, sk);
    let line_id = SketchEntityId(line.entity_id);
    assert!(geom.is_explicit_construction(line_id).expect("line owned"));
    assert_eq!(geom.points().len(), 5, "2 line ends + arc center/start/end");
    assert!(geom.arcs().iter().any(|a| a.id.0 == arc_id));
}

#[test]
fn associative_arc_with_two_points_reports_the_point_count() {
    let mut h = Harness::new();
    let sk = add_empty_test_sketch(&mut h, "ShortArcSk", SketchPlane::xy());
    let err = call_raw_err(
        &mut h,
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk,
            kind: "arc".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![1.0, 0.0])]),
            ..Default::default()
        },
    );
    assert!(err.contains("points len 2"), "got {err:?}");
}

fn sketch_geometry(h: &Harness, sk: i64) -> &Sketch2D {
    h.sketches
        .sketches()
        .iter()
        .find(|p| p.id().0 as i64 == sk)
        .unwrap_or_else(|| panic!("sketch index {sk}: expected a placed sketch"))
        .geometry()
}
