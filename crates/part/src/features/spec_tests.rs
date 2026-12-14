// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Part slice specification invariants (`ADR-0048`).

use super::*;

#[test]
#[should_panic(expected = "Part slice default chord obeys ADR-0048")]
fn build_bindings_panics_on_invalid_unmodified_default_chord() {
    let mut spec = crate::features::extrude::SPEC;
    spec.meta.default_chord = Some("E");
    let _ = build_bindings(&spec);
}
