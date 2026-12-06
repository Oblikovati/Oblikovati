// SPDX-License-Identifier: GPL-2.0-only
#[allow(dead_code)]
#[path = "../../../test-utilities/rust/selected_sketch_prism.rs"]
mod fixtures;
use fixtures::*;

#[allow(dead_code)]
fn assert_analytic_scalar(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < expected * 1e-9,
        "analytic scalar mismatch (expected {expected})"
    );
}

#[allow(dead_code)]
fn assert_source_roles(report: &oblikovati_martensite::PrismProbeReport) {
    for key in 101..=104 {
        assert!(
            report
                .faces
                .iter()
                .any(|face| face.role == oblikovati_martensite::PrismFaceRole::ProfileEdge(key))
        );
    }
}

#[path = "sketch_prism/stored.rs"]
mod stored;
#[path = "sketch_prism/named.rs"]
mod named;
#[path = "sketch_prism/conditional_profile.rs"]
mod conditional_profile;
