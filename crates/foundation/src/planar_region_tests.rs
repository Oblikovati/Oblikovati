// SPDX-License-Identifier: GPL-2.0-only
//! Regions with holes, islands, and points in difficult positions (#4400).

use crate::PlanarRegion;
use std::f64::consts::TAU;

fn circle(center: [f64; 2], radius: f64, count: usize) -> Vec<[f64; 2]> {
    let angle = |k: usize| TAU * k as f64 / count as f64;
    (0..count)
        .map(|k| {
            let (sin, cos) = angle(k).sin_cos();
            [center[0] + radius * cos, center[1] + radius * sin]
        })
        .collect()
}

fn square(center: [f64; 2], half: f64) -> Vec<[f64; 2]> {
    [[-half, -half], [half, -half], [half, half], [-half, half]]
        .map(|p| [center[0] + p[0], center[1] + p[1]])
        .to_vec()
}

fn reversed(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    points.reverse();
    points
}

/// The sum of the triangle areas. Each triangle must turn in the direction of `sign`.
fn covered(region: &PlanarRegion, sign: f64) -> f64 {
    let points = region.points();
    let areas = region.triangles().unwrap().into_iter().map(|triangle| {
        let [a, b, c] = triangle.map(|at| points[at]);
        let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(
            twice * sign > 0.0,
            "triangle {triangle:?} turns the wrong way"
        );
        twice * sign / 2.0
    });
    areas.sum()
}

fn assert_covered(region: &PlanarRegion, sign: f64) {
    let (found, expected) = (covered(region, sign), region.area());
    let slack = expected * 1e-12;
    assert!(
        (found - expected).abs() < slack,
        "{found}, expected {expected}"
    );
}

#[test]
fn a_tube_section_keeps_its_hole_open() {
    let tube = PlanarRegion::new(circle([0.0; 2], 2.0, 64), vec![circle([0.0; 2], 1.0, 48)]);
    assert_eq!(tube.triangles().unwrap().len(), 64 + 48);
    assert_covered(&tube, 1.0);
}

#[test]
fn many_holes_in_a_row_stay_open() {
    let holes = (0..25).map(|k| {
        let center = [(k % 5) as f64 * 2.0 - 4.0, (k / 5) as f64 * 2.0 - 4.0];
        circle(center, 0.9, 24)
    });
    assert_covered(
        &PlanarRegion::new(square([0.0; 2], 5.0), holes.collect()),
        1.0,
    );
}

#[test]
fn a_clockwise_outer_loop_gives_clockwise_triangles() {
    let region = PlanarRegion::new(
        reversed(square([0.0; 2], 2.0)),
        vec![square([0.5, 0.0], 1.0)],
    );
    assert_covered(&region, -1.0);
}

#[test]
fn each_loop_goes_to_the_smallest_loop_around_it() {
    let loops = vec![
        reversed(square([0.0; 2], 4.0)),
        square([0.0; 2], 5.0),
        square([0.0; 2], 3.0),
        reversed(square([0.0; 2], 1.0)),
        square([20.0, 0.0], 1.0),
    ];
    let (regions, alone) = PlanarRegion::from_loops(loops);
    assert!(alone.is_empty());
    let areas: Vec<_> = regions.iter().map(|region| covered(region, 1.0)).collect();
    assert_eq!(areas, [36.0, 32.0, 4.0]);
}

/// A pin that fills a bore has the same border as the bore, thus the bore belongs to the plate.
#[test]
fn a_loop_on_the_border_of_a_hole_does_not_own_the_hole() {
    let bore = circle([0.0; 2], 1.0, 32);
    let loops = vec![bore.clone(), reversed(bore), square([0.0; 2], 3.0)];
    let (regions, alone) = PlanarRegion::from_loops(loops);
    assert!(alone.is_empty());
    let total: f64 = regions.iter().map(PlanarRegion::area).sum();
    assert!((total - 36.0).abs() < 1e-12, "{total}");
}

#[test]
fn a_hole_can_touch_the_outer_loop_and_another_hole() {
    let diamond = |x: f64| vec![[x - 1.0, 0.0], [x, -1.0], [x + 1.0, 0.0], [x, 1.0]];
    let outer = vec![
        [-2.0, 0.0],
        [-2.0, -3.0],
        [6.0, -3.0],
        [6.0, 3.0],
        [-2.0, 3.0],
    ];
    let region = PlanarRegion::new(outer, vec![diamond(-1.0), diamond(1.0)]);
    assert_covered(&region, 1.0);
}

#[test]
fn points_on_a_straight_side_stay_in_the_triangles() {
    let mut side: Vec<_> = (0..=10).map(|k| [k as f64 * 0.1, 0.0]).collect();
    side.extend([[1.0, 1.0], [0.0, 1.0]]);
    let region = PlanarRegion::new(side.clone(), Vec::new());
    let triangles = region.triangles().unwrap();
    assert_eq!(triangles.len(), side.len() - 2);
    assert!((0..side.len()).all(|at| triangles.iter().flatten().any(|used| *used == at)));
    assert_covered(&region, 1.0);
}

/// The doubles near 0.5 are not on one line, but the rounded determinant says so.
#[test]
fn a_very_thin_region_is_covered() {
    let step = f64::EPSILON / 2.0;
    let thin = vec![
        [0.5, 0.5],
        [12.0, 12.0],
        [24.0, 24.0],
        [0.5, 0.5 + 8.0 * step],
    ];
    let region = PlanarRegion::new(thin, Vec::new());
    assert_eq!(region.triangles().unwrap().len(), 2);
}

#[test]
fn loops_that_cross_and_a_hole_without_an_owner_are_refused() {
    let bow = vec![[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 1.0]];
    let refused = PlanarRegion::new(bow, Vec::new()).triangles().unwrap_err();
    assert!(refused.to_string().contains("cross"), "{refused}");
    let hole = reversed(square([0.0; 2], 1.0));
    let (regions, alone) = PlanarRegion::from_loops(vec![hole.clone()]);
    assert!(regions.is_empty() && alone == [hole]);
    let outside = PlanarRegion::new(square([0.0; 2], 1.0), vec![square([5.0, 0.0], 1.0)]);
    assert!(
        outside
            .triangles()
            .unwrap_err()
            .to_string()
            .contains("the hole at")
    );
    let open = PlanarRegion::new(vec![[f64::NAN, 0.0], [1.0, 0.0], [0.0, 1.0]], Vec::new());
    assert!(open.triangles().is_err());
}
