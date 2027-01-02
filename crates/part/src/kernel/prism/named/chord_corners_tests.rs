// SPDX-License-Identifier: GPL-2.0-only
use super::{chord_corners, to_segment};

/// Points on a circle of radius 5 from the angle 0 to `turn`.
fn arc(count: usize, turn: f64) -> Vec<[f64; 2]> {
    let angle = |at: usize| turn * at as f64 / (count - 1) as f64;
    let place = |at| [5.0 * angle(at).cos(), 5.0 * angle(at).sin()];
    (0..count).map(place).collect()
}

#[test]
fn a_straight_row_has_two_corners() {
    let row: Vec<_> = (0..100).map(|at| [f64::from(at), 2.0]).collect();
    assert_eq!(chord_corners(&row, 1e-3), [[0.0, 2.0], [99.0, 2.0]]);
}

#[test]
fn a_dense_arc_keeps_only_the_points_that_the_tolerance_needs() {
    for turn in [1.5, std::f64::consts::TAU] {
        let dense = arc(4001, turn);
        let corners = chord_corners(&dense, 1e-3);
        // The best row has 157 lines for the circle, and halves give less than two times as many.
        assert!(corners.len() < 300, "{} corners", corners.len());
        assert_eq!((corners[0], corners.last()), (dense[0], dense.last()));
        for at in &dense {
            let gaps = corners
                .windows(2)
                .map(|ends| to_segment(*at, [ends[0], ends[1]]));
            let gap = gaps.fold(f64::INFINITY, f64::min);
            assert!(gap <= 1e-3, "{at:?} is {gap} from the corners");
        }
    }
}

#[test]
fn a_row_without_an_inner_point_stays() {
    assert!(chord_corners(&[], 1e-3).is_empty());
    assert_eq!(chord_corners(&[[1.0, 2.0]], 1e-3), [[1.0, 2.0]]);
}
