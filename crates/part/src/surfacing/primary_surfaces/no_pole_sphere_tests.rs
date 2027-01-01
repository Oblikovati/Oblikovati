// SPDX-License-Identifier: GPL-2.0-only
//! The sphere without poles is exact, closed, and regular at each corner (#4405).
use super::{NurbsSurfacePatch, no_pole_sphere};
use crate::vec3::{cross, dist, dot, norm, sub};

const CENTER: [f64; 3] = [1.0, -2.0, 0.5];
const RADIUS: f64 = 2.5;
const EXACT: f64 = 1e-13;

fn steps() -> impl Iterator<Item = f64> {
    (0..=8).map(|step| f64::from(step) / 8.0)
}

fn sphere() -> Vec<NurbsSurfacePatch> {
    no_pole_sphere(CENTER, RADIUS).expect("sphere")
}

#[test]
fn each_point_is_on_the_sphere_and_has_a_normal_to_the_outside() {
    for patch in sphere() {
        for (u, v) in steps().flat_map(|u| steps().map(move |v| (u, v))) {
            let (at, du, dv) = patch.eval_with_partials(u, v);
            assert!((dist(at, CENTER) - RADIUS).abs() < EXACT, "{at:?}");
            let across = cross(du, dv);
            assert!(norm(across) > 0.1 * RADIUS * RADIUS, "a pole at {at:?}");
            assert!(dot(across, sub(at, CENTER)) > 0.0, "inward at {at:?}");
        }
    }
}

/// Each side of a patch is the side of exactly one other patch, also between its corners.
#[test]
fn the_six_patches_close_the_sphere() {
    let sides: Vec<Vec<[f64; 3]>> = sphere().iter().flat_map(sides_of).collect();
    for side in &sides {
        let is_same = |other: &&Vec<[f64; 3]>| {
            let same = |points: Vec<&[f64; 3]>| {
                let mut pairs = side.iter().zip(points);
                pairs.all(|(a, b)| dist(*a, *b) < EXACT)
            };
            same(other.iter().collect()) || same(other.iter().rev().collect())
        };
        assert_eq!(sides.iter().filter(is_same).count(), 2);
    }
}

fn sides_of(patch: &NurbsSurfacePatch) -> [Vec<[f64; 3]>; 4] {
    [
        steps().map(|t| patch.eval(t, 0.0)).collect(),
        steps().map(|t| patch.eval(t, 1.0)).collect(),
        steps().map(|t| patch.eval(0.0, t)).collect(),
        steps().map(|t| patch.eval(1.0, t)).collect(),
    ]
}

#[test]
fn a_radius_of_zero_is_refused() {
    let error = no_pole_sphere(CENTER, 0.0).unwrap_err().to_string();
    assert!(error.contains("radius 0"), "{error}");
}
