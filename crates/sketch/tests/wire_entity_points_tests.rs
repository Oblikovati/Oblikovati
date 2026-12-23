// SPDX-License-Identifier: GPL-2.0-only
#![allow(unused_crate_dependencies)]
//! Regression tests for explicit-point curve creation through `sketch.addAssociativeEntity`.

mod wire_harness;

use oblikovati_api::wire::*;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use wire_harness::{Harness, add_empty_test_sketch, call_raw_err, seed_arc_entity};

/// Regression for the ignored `set_curve_construction` result in `add_line_entity`
/// (PR #4374 review): a construction line must come back flagged, and the shared
/// `add_curve_points` path must give arcs their own center/start/end points.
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

/// The wire's length literals go through the foundation unit registry: a millimetre
/// radius lands in centimetres and an angular suffix is refused with the literal.
#[test]
fn circle_radius_literal_uses_registry_units_and_refuses_angles() {
    let mut h = Harness::new();
    let sk = add_empty_test_sketch(&mut h, "UnitsSk", SketchPlane::xy());
    let circle = |radius: &str| AddSketchEntityArgs {
        sketch_index: sk,
        kind: "circle".into(),
        points: Some(vec![Some(vec![0.0, 0.0])]),
        radius: radius.into(),
        ..Default::default()
    };
    let _: AddSketchEntityResult = h.call(METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY, &circle("15 mm"));
    let radius = sketch_geometry(&h, sk).circles()[0].radius;
    // tol:spatial exact decimal conversion; the bound only absorbs one rounding step.
    assert!((radius - 1.5).abs() < 1e-12, "got radius {radius}");
    let err = call_raw_err(
        &mut h,
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
        &circle("30 deg"),
    );
    assert!(err.contains("\"30 deg\""), "got {err:?}");
}

/// Bare wire angle literals use the document's preferred angle unit (deg by default,
/// rad when configured) and reject non-finite or non-angular literals.
#[test]
fn wire_angle_literals_use_document_units_and_reject_non_finite() {
    let mut h = Harness::new();
    let sk = add_empty_test_sketch(&mut h, "AngleSk", SketchPlane::xy());
    let _: serde_json::Value = h.call(
        METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
        &CreateBlockDefinitionArgs {
            name: "Blk".into(),
            ..Default::default()
        },
    );
    let _: AddSketchBlockResult = h.call(METHOD_SKETCH_ADD_BLOCK_INSTANCE, &block_args(sk, "90"));
    h.units
        .set_preferred(oblikovati_foundation::Dimension::Angle, "rad")
        .unwrap();
    let _: AddSketchBlockResult = h.call(METHOD_SKETCH_ADD_BLOCK_INSTANCE, &block_args(sk, "1.5"));
    assert_block_rotations(&h, &[std::f64::consts::FRAC_PI_2, 1.5]);
}

fn assert_block_rotations(h: &Harness, expected: &[f64]) {
    let placed = h.sketches.sketches().last().expect("sketch");
    let rots: Vec<f64> = placed
        .block_instances()
        .iter()
        .map(|b| b.rotation())
        .collect();
    assert_eq!(rots.len(), expected.len());
    // tol:spatial exact unit conversion; the bound only absorbs one rounding step.
    for (got, want) in rots.iter().zip(expected) {
        assert!((got - want).abs() < 1e-12, "got {got}, expected {want}");
    }
}

#[test]
fn wire_angle_literals_reject_non_finite_and_length_units() {
    let mut h = Harness::new();
    let sk = add_empty_test_sketch(&mut h, "BadAngleSk", SketchPlane::xy());
    for bad in ["NaN", "inf", "-inf", "5 mm"] {
        let err = call_raw_err(
            &mut h,
            METHOD_SKETCH_ADD_BLOCK_INSTANCE,
            &block_args(sk, bad),
        );
        assert!(err.contains(bad), "error {err:?} should quote {bad:?}");
    }
}

fn block_args(sketch_index: i64, rotation_angle: &str) -> AddSketchBlockArgs {
    AddSketchBlockArgs {
        sketch_index,
        definition: "Blk".into(),
        position: Some(vec![0.0, 0.0]),
        rotation_angle: rotation_angle.into(),
        scale: 1.0,
    }
}
