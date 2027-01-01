// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::surface_joint::JointDifference;
use oblikovati_api::wire::ContinuitySample;

/// A sample with the gap 0 and these differences: angle, curvature, and ratio of the rates.
fn sample([g1_angle_deg, g2_curv_diff, rate_ratio]: [f64; 3]) -> RatedSample {
    let sample = ContinuitySample {
        g1_angle_deg,
        g2_curv_diff,
        g3_rate_diff: 0.2 * rate_ratio,
        ..ContinuitySample::default()
    };
    RatedSample {
        sample,
        joint: JointDifference {
            rate_ratio,
            ..JointDifference::default()
        },
        ..RatedSample::default()
    }
}

/// The rate was sent, but no result told that the surfaces are G3.
#[test]
fn the_level_is_the_highest_one_with_each_difference_in_its_limit() {
    let cases = [
        ([0.0, 0.0, 0.05], "G3"),
        ([0.0, 0.0, 0.5], "G2"),
        ([0.0, 0.2, 0.0], "G1"),
        ([2.0, 0.0, 0.0], "G0"),
    ];
    for (differences, expected) in cases {
        let samples = vec![sample([0.0; 3]), sample(differences)];
        let found = summarize_continuity(("surfaceEdge", "max"), samples, None);
        assert_eq!(found.achieved, expected, "{differences:?}");
        let passes = [found.pass_g0, found.pass_g1, found.pass_g2, found.pass_g3];
        assert_eq!(
            passes.iter().filter(|passes| **passes).count(),
            1 + expected[1..].parse::<usize>().unwrap()
        );
        assert_eq!(found.max_g3_rate_diff, 0.2 * differences[2]);
    }
}
