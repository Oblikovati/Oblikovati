// SPDX-License-Identifier: GPL-2.0-only
//! The continuity at the shared edges of surface strips.

use super::{EdgeStation, SharedEdges};
use crate::features::test_args_fixture::{Fixture, fixture};
use serde_json::json;

/// Add a strip from `x0` to `x0 + 5` cm. Z is `height` at each X and Y.
fn add_strip(part: &mut Fixture, x0: f64, height: impl Fn(f64, f64) -> f64) {
    let row = |y: f64| [x0, x0 + 2.5, x0 + 5.0].map(|x| [x, y, height(x, y)]);
    let curves = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    part.add("networkSurface", curves);
}

fn measure(part: &mut Fixture) -> SharedEdges {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let found = evaluated.shared_edges();
    assert_eq!(found.problems, Vec::<String>::new());
    found
}

#[test]
fn a_break_of_three_degrees_misses_g1_and_a_flat_edge_does_not() {
    let mut part = fixture();
    let slope = 3.0_f64.to_radians().tan();
    let height = |x: f64, _| (x - 10.0).max(0.0) * slope;
    for x0 in [0.0, 5.0, 10.0] {
        add_strip(&mut part, x0, height);
    }
    let edges = measure(&mut part).edges;
    let misses = edges.iter().map(|edge| {
        let worst = edge.worst();
        (worst.at[0].round() as i32, worst.miss(0), worst.miss(1))
    });
    let mut misses: Vec<_> = misses.collect();
    misses.sort();
    assert_eq!(
        misses,
        [(5, None, None), (10, None, Some("3.00 deg".into()))]
    );
}

#[test]
fn only_the_stations_with_a_different_curvature_miss_g2() {
    let mut part = fixture();
    add_strip(&mut part, 0.0, |_, _| 0.0);
    add_strip(&mut part, 5.0, |x, y| if x > 9.0 { y / 10.0 } else { 0.0 });
    let edges = measure(&mut part).edges;
    let stations = &edges[0].stations;
    let at = |y: f64| {
        let mut all = stations.iter();
        all.find(|it| (it.at[1] - y).abs() < 1.0e-6).unwrap()
    };
    assert_eq!((edges.len(), stations.len()), (1, 20));
    assert_eq!(at(0.0).miss(2), None);
    assert_eq!(at(10.0).miss(2).as_deref(), Some("100 %"));
    assert_eq!(edges[0].worst().miss(1), None);
}

#[test]
fn surfaces_with_a_space_between_them_share_no_edge() {
    let mut part = fixture();
    add_strip(&mut part, 0.0, |_, _| 0.0);
    add_strip(&mut part, 10.0, |_, _| 0.0);
    assert!(measure(&mut part).edges.is_empty());
}

#[test]
fn a_gap_is_told_before_an_angle() {
    let station = EdgeStation {
        gap_mm: 0.05,
        angle_deg: 2.0,
        ..EdgeStation::default()
    };
    assert_eq!(station.miss(2).as_deref(), Some("0.050 mm"));
}
