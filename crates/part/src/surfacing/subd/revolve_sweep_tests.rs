// SPDX-License-Identifier: GPL-2.0-only
//! The cage of a profile that turns about an axis for a part of a turn (#4405).
use super::{CageSweep, subd_revolve, subd_revolve_sweep};
use std::f64::consts::{PI, TAU};

const PROFILE: [[f64; 3]; 3] = [[4.0, 0.0, 0.0], [4.0, 0.0, 3.0], [4.0, 0.0, 6.0]];
const UP: [f64; 3] = [0.0, 0.0, 1.0];

fn sweep(angles: [f64; 2], segments: usize) -> CageSweep {
    CageSweep { angles, segments }
}

#[test]
fn a_full_turn_is_the_same_as_a_revolve() {
    let whole = subd_revolve(&PROFILE, [0.0; 3], UP, 8).unwrap();
    let turned = subd_revolve_sweep(&PROFILE, [0.0; 3], UP, sweep([0.0, TAU], 8)).unwrap();
    assert_eq!((whole.vertices.len(), whole.faces.len()), (24, 16));
    assert_eq!(whole.vertices, turned.vertices);
    assert_eq!(whole.faces, turned.faces);
}

#[test]
fn a_half_turn_ends_on_the_other_side_and_has_no_wrap() {
    let half = subd_revolve_sweep(&PROFILE, [0.0; 3], UP, sweep([0.0, PI], 4)).unwrap();
    assert_eq!((half.vertices.len(), half.faces.len()), (15, 8));
    assert!((half.vertices[0][0] - 4.0).abs() < 1e-12);
    assert!((half.vertices[4][0] + 4.0).abs() < 1e-12);
}

#[test]
fn a_turn_in_the_other_direction_has_faces_with_the_same_side_out() {
    let forward = subd_revolve_sweep(&PROFILE, [0.0; 3], UP, sweep([0.0, PI], 4)).unwrap();
    let back = subd_revolve_sweep(&PROFILE, [0.0; 3], UP, sweep([PI, 0.0], 4)).unwrap();
    let side = |cage: &super::SubdCage| {
        let [a, b, c] = [0, 1, 2].map(|at| cage.vertices[cage.faces[0][at]]);
        let (u, v) = (
            [0, 1, 2].map(|i| b[i] - a[i]),
            [0, 1, 2].map(|i| c[i] - b[i]),
        );
        let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2]];
        (normal[0] * a[0] + normal[1] * a[1]).signum()
    };
    assert_eq!(side(&forward), side(&back));
}

#[test]
fn a_sweep_or_a_profile_without_area_is_refused() {
    for angles in [[1.0, 1.0], [0.0, 7.0], [0.0, f64::NAN]] {
        let made = subd_revolve_sweep(&PROFILE, [0.0; 3], UP, sweep(angles, 4));
        assert!(made.unwrap_err().to_string().contains("sweep of"));
    }
    assert!(subd_revolve_sweep(&PROFILE, [0.0; 3], UP, sweep([0.0, TAU], 2)).is_err());
    let on_axis = [[0.0; 3], UP];
    assert!(subd_revolve_sweep(&on_axis, [0.0; 3], UP, sweep([0.0, PI], 4)).is_err());
}
