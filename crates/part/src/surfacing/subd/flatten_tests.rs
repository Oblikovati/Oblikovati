// SPDX-License-Identifier: GPL-2.0-only
//! Planes for the points of a cage that become flat (#4405).
use super::*;

const WAVE: [[f64; 3]; 5] = [
    [-5.0, 0.0, 0.0],
    [-2.5, 0.4, 0.5],
    [0.0, -0.3, -0.5],
    [2.5, 0.1, 0.5],
    [5.0, 0.0, 0.0],
];

fn flat(normal: Option<[f64; 3]>, locks_ends: bool) -> Vec<[f64; 3]> {
    let shifts = flattening(&WAVE, normal, locks_ends).unwrap();
    let moved = WAVE.iter().zip(shifts);
    moved.map(|(at, shift)| vec3::add(*at, shift)).collect()
}

fn assert_on_one_plane(points: &[[f64; 3]]) {
    let (origin, normal) = best_fit_plane(points).unwrap();
    for point in points {
        let off = vec3::dot(vec3::sub(*point, origin), normal);
        assert!(off.abs() < 1e-12, "{point:?} is {off} cm from the plane");
    }
}

#[test]
fn the_best_plane_takes_all_points() {
    assert_on_one_plane(&flat(None, false));
    let shifts = flattening(&WAVE, None, false).unwrap();
    assert!(shifts.iter().any(|shift| vec3::norm(*shift) > 0.01));
}

#[test]
fn locked_ends_stay() {
    let points = flat(None, true);
    assert_on_one_plane(&points);
    assert_eq!([points[0], points[4]], [WAVE[0], WAVE[4]]);
}

/// No plane through the ends is nearer to the points than the one that the closed form gives.
#[test]
fn the_plane_through_the_ends_is_the_nearest() {
    let (start, normal) = plane_with_locked_ends(&WAVE).unwrap();
    let sum = |normal: [f64; 3]| -> f64 {
        let off = WAVE.map(|at| vec3::dot(vec3::sub(at, start), normal));
        off.iter().map(|off| off * off).sum()
    };
    for degrees in 0..180 {
        let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
        assert!(sum(normal) <= sum([0.0, cos, sin]) + 1e-12);
    }
}

#[test]
fn a_parallel_plane_keeps_its_normal_and_has_no_locked_ends() {
    let up = [0.0, 0.0, 1.0];
    assert!(
        flat(Some(up), false)
            .iter()
            .all(|at| (at[2] - 0.1).abs() < 1e-12)
    );
    assert!(flattening(&WAVE, Some(up), true).is_err());
}
