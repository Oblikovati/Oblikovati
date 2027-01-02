// SPDX-License-Identifier: GPL-2.0-only
//! Copies, order, and size of the cut edges of a section.
use super::*;

fn segment(start: Place, end: Place) -> PlanarCurve {
    PlanarCurve::Segment { start, end }
}

fn circle(center: Place, radius: f64) -> PlanarCurve {
    let turn = [0.0, std::f64::consts::TAU];
    PlanarCurve::from_conic(center, [radius, 0.0], [0.0, radius], turn, 1e-7)
}

fn bow(height: f64) -> PlanarCurve {
    PlanarCurve::Path(vec![[0.0, 0.0], [1.0, height], [2.0, 0.0]])
}

#[test]
fn a_copy_in_the_other_direction_is_one_curve() {
    let back = PlanarCurve::Path(vec![[2.0, 0.0], [1.0, 1.0], [0.0, 0.0]]);
    let lines = [segment([0.0; 2], [1.0, 0.0]), segment([1.0, 0.0], [0.0; 2])];
    let curves = [
        &lines[..],
        &[bow(1.0), back],
        &[circle([0.0; 2], 1.0), circle([0.0; 2], 1.0)],
    ];
    for pair in curves {
        assert_eq!(unique_in_order(pair.to_vec()), [pair[0].clone()]);
    }
}

#[test]
fn curves_with_the_same_ends_or_center_stay_apart() {
    let curves = vec![
        bow(1.0),
        bow(-1.0),
        circle([0.0; 2], 1.0),
        circle([0.0; 2], 2.0),
    ];
    assert_eq!(unique_in_order(curves).len(), 4);
}

#[test]
fn the_order_does_not_follow_the_order_of_the_edges() {
    let curves = vec![
        bow(1.0),
        segment([3.0, 0.0], [4.0, 0.0]),
        segment([0.0; 2], [1.0, 0.0]),
    ];
    let back: Vec<_> = curves.iter().rev().cloned().collect();
    assert_eq!(unique_in_order(curves), unique_in_order(back));
}

#[test]
fn only_a_curve_with_no_size_is_small() {
    let speck = PlanarCurve::Path(vec![[1.0, 1.0], [1.0, 1.0 + 1e-7]]);
    assert!(is_small(&speck) && is_small(&segment([0.0; 2], [1e-6, 0.0])));
    assert!(!is_small(&bow(1.0)) && !is_small(&circle([0.0; 2], 0.1)));
}

#[test]
fn halfway_is_at_half_the_length() {
    assert_eq!(halfway(&[[0.0, 0.0], [1.0, 0.0], [4.0, 0.0]]), [2.0, 0.0]);
}
