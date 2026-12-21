// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for 2D sketch extra-wire routing diagnostics (PR #4374 review).

use super::sketch_extra::run_slice_dispatch;
use oblikovati_foundation::{DomainError, RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_sketch::{DocumentSketches, SketchWireSession};

#[test]
fn unsupported_sketch_wire_method_error_names_the_method() {
    let mut sketches = DocumentSketches::default();
    let mut alloc = RecipeIdAllocator::default();
    let guid = "4f424c4b-5654-4000-8000-000000000001"
        .parse()
        .expect("document guid");
    let mut session = SketchWireSession::default();
    let err = run_slice_dispatch(
        &mut sketches,
        &mut alloc,
        guid,
        UnitsOfMeasure::default(),
        &mut session,
        "sketch.noSuchMethod",
        b"{}",
    )
    .expect_err("unsupported method must fail");
    let DomainError::Validation { subject, expected } = err else {
        panic!("expected a validation error, got {err:?}");
    };
    assert_eq!(subject, "sketch.noSuchMethod");
    assert!(
        expected.contains("\"sketch.noSuchMethod\""),
        "got {expected:?}"
    );
}
