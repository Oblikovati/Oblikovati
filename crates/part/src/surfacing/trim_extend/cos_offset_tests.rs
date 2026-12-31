// SPDX-License-Identifier: GPL-2.0-only
//! Offsets on a cylinder, where a straight walk on the surface is a known curve (#4405).
use super::offset_curve_on_surface;
use crate::{
    surfacing::{curves::NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
    vec3,
};
use std::f64::consts::FRAC_1_SQRT_2;

const RADIUS: f64 = 2.0;

/// A quarter of a cylinder of radius 2 cm about the Y axis, 10 cm long.
fn quarter() -> NurbsSurfacePatch {
    let row = |y: f64| vec![[RADIUS, y, 0.0], [RADIUS, y, RADIUS], [0.0, y, RADIUS]];
    let weights = vec![vec![1.0, FRAC_1_SQRT_2, 1.0]; 2];
    let along = vec![0.0, 0.0, 1.0, 1.0];
    let around = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let grid = vec![row(0.0), row(10.0)];
    NurbsSurfacePatch::new(1, 2, along, around, grid, Some(weights)).expect("quarter cylinder")
}

fn line(from: [f64; 3], to: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, vec![from, to], None).expect("line")
}

/// The line on the cylinder at 45 degrees around it.
fn ruling() -> NurbsCurve3D {
    let at = RADIUS * FRAC_1_SQRT_2;
    line([at, 0.0, at], [at, 10.0, at])
}

#[test]
fn the_distance_is_an_arc_around_the_cylinder() {
    for distance in [0.5, -0.5] {
        let made = offset_curve_on_surface(&ruling(), &quarter(), distance).expect("offset");
        let (start, end) = made.domain();
        for i in 0..=20 {
            let at = made.eval(start + (end - start) * f64::from(i) / 20.0);
            let arc = RADIUS * (at[2].atan2(at[0]) - std::f64::consts::FRAC_PI_4).abs();
            assert!((arc - 0.5).abs() < 2e-5, "{distance}: arc {arc} at {at:?}");
            assert!((at[0].hypot(at[2]) - RADIUS).abs() < 1e-6, "{at:?}");
        }
    }
}

#[test]
fn an_offset_past_the_side_of_the_surface_is_refused() {
    let refusal = offset_curve_on_surface(&ruling(), &quarter(), 3.0).expect_err("too far");
    assert!(refusal.contains("leaves the surface"), "{refusal}");
}

#[test]
fn a_curve_beside_the_surface_is_refused() {
    let off = line([5.0, 0.0, 5.0], [5.0, 10.0, 5.0]);
    let refusal = offset_curve_on_surface(&off, &quarter(), 0.5).expect_err("not on the surface");
    assert!(refusal.contains("from the surface"), "{refusal}");
    assert!(vec3::norm(off.eval(0.0)) > RADIUS);
}
