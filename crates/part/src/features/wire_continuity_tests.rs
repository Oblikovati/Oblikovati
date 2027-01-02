// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the seam curvature sample of `analysis.continuity`.

use super::normal_curvature_across_seam;
use crate::{
    features::wire_continuity_curve::{CurvatureNormMode, same_curvature_limit},
    kernel::body_queries::{FaceCurvatureSample, FaceDifferentialOutput},
};

const NORMAL: [f64; 3] = [0.0, 0.0, 1.0];
const SEAM: [f64; 3] = [1.0, 0.0, 0.0];

#[test]
fn a_missing_curvature_sample_is_not_a_flat_face() {
    let absent = FaceDifferentialOutput::default();
    assert_eq!(normal_curvature_across_seam(&absent, NORMAL, SEAM), None);
    let empty = FaceDifferentialOutput {
        curvature: Some(Vec::new()),
        ..Default::default()
    };
    assert_eq!(normal_curvature_across_seam(&empty, NORMAL, SEAM), None);
}

#[test]
fn curvature_is_read_in_the_direction_across_the_seam() {
    let sample = FaceCurvatureSample {
        k1: 2.0,
        k2: 5.0,
        dir1: [1.0, 0.0, 0.0],
        dir2: [0.0, 1.0, 0.0],
        gaussian: 10.0,
        mean: 3.5,
    };
    let diff = FaceDifferentialOutput {
        curvature: Some(vec![sample]),
        ..Default::default()
    };
    assert_eq!(normal_curvature_across_seam(&diff, NORMAL, SEAM), Some(5.0));
}

#[test]
fn the_noise_of_two_flat_sides_is_not_a_curvature_difference() {
    let seam = [0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 6.0, 0.0, 0.0];
    let same = same_curvature_limit(&seam);
    let diff = |pair| CurvatureNormMode::Relative.diff(pair, same);
    assert_eq!(diff((1.0e-12, 4.0e-9)), 0.0);
    assert_eq!(diff((1.0, 2.0)), 1.0);
    assert!(diff((0.0, 1.0e-3)) > 0.0);
    assert_eq!(same_curvature_limit(&seam[..3]), 0.0);
}
