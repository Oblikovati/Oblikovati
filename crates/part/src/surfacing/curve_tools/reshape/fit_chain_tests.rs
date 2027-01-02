// SPDX-License-Identifier: GPL-2.0-only
//! One curve for a chain of curves.
use super::{super::test_curves::*, ChainFit, fit_chain};
use crate::surfacing::curve_tools::{build_rational_arc, reverse_curve};
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;

fn quarter(from: f64) -> NurbsCurve3D {
    let (x, y) = (
        [from.cos(), from.sin(), 0.0],
        [-from.sin(), from.cos(), 0.0],
    );
    build_rational_arc([0.0; 3], x, y, 2.0, std::f64::consts::FRAC_PI_2).expect("arc")
}

const fn fit(degree: usize, spans: usize, tolerance: Option<f64>) -> ChainFit {
    ChainFit {
        degree,
        spans,
        tolerance,
    }
}

#[test]
fn a_single_curve_gets_the_degree_and_the_spans() {
    let made = fit_chain(&[quarter(0.0)], fit(5, 2, None)).expect("fit");
    assert_eq!((made.degree, made.control_points.len()), (5, 7));
    assert!(made.weights.is_none());
}

#[test]
fn a_chain_in_any_direction_becomes_one_curve() {
    let pieces = [
        reverse_curve(&quarter(0.0)),
        quarter(std::f64::consts::FRAC_PI_2),
    ];
    let made = fit_chain(&pieces, fit(5, 3, None)).expect("fit");
    assert_at(ends(&made)[0], [2.0, 0.0, 0.0]);
    assert_at(ends(&made)[1], [-2.0, 0.0, 0.0]);
    assert!((vec3::norm(made.eval(0.3)) - 2.0).abs() < 1e-3);
}

#[test]
fn a_tolerance_adds_spans() {
    let pieces = [quarter(0.0), quarter(std::f64::consts::FRAC_PI_2)];
    let made = fit_chain(&pieces, fit(3, 1, Some(1e-3))).expect("fit");
    assert!(made.control_points.len() > 4);
    for step in 0..=50 {
        let radius = vec3::norm(made.eval(f64::from(step) / 50.0));
        assert!((radius - 2.0).abs() <= 1e-3, "{radius}");
    }
}

#[test]
fn a_gap_no_curves_and_a_wrong_number_of_spans_are_refused() {
    let apart = [quarter(0.0), quarter(3.0)];
    for refused in [
        fit_chain(&apart, fit(3, 1, None)),
        fit_chain(&[], fit(3, 1, None)),
        fit_chain(&[quarter(0.0)], fit(3, 0, None)),
        fit_chain(&[quarter(0.0)], fit(1, 1, Some(1e-9))),
    ] {
        assert!(refused.expect_err("refused").contains("expected"));
    }
}
