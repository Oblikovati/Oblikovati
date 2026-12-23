// SPDX-License-Identifier: GPL-2.0-only
#![allow(unused_crate_dependencies)]
//! Units of the angle literals of the sketch wire methods.

mod wire_harness;

use oblikovati_api::wire::*;
use oblikovati_sketch::SketchPlane;
use wire_harness::{Harness, add_empty_test_sketch, call_raw_err};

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
