// SPDX-License-Identifier: GPL-2.0-only
use super::super::skin::{SkinOptions, SkinTopology, skin_surface_with_options};
use crate::{surfacing::curves::NurbsCurve3D, vec3};

/// Three lines at the corners of a triangle; the skin is a closed tube with the direction X.
#[test]
fn a_closed_skin_is_smooth_at_the_seam_and_goes_through_all_sections() {
    let corners = [[0.0, 0.0], [4.0, 0.0], [1.0, 3.0]];
    let line =
        |[y, z]: [f64; 2]| NurbsCurve3D::from_cvs(1, vec![[0.0, y, z], [5.0, y, z]], None).unwrap();
    let options = SkinOptions {
        topology: SkinTopology::Closed,
        ..SkinOptions::default()
    };
    let patch = skin_surface_with_options(&corners.map(line), &options).unwrap();
    let step = 1e-4;
    let at = |v: f64| patch.eval(0.5, v);
    assert!(vec3::dist(at(0.0), at(1.0)) < 1e-12);
    let slope = |a: f64, b: f64| vec3::scale(vec3::sub(at(b), at(a)), 1.0 / step);
    let [after, before] = [slope(0.0, step), slope(1.0 - step, 1.0)];
    assert!(vec3::norm(after) > 1.0, "{after:?}");
    // The two chords are one step apart, thus only the curvature makes a difference.
    assert!(vec3::dist(after, before) < 0.05, "{after:?} {before:?}");
    for [y, z] in corners {
        let gap = |i: i32| vec3::dist(at(f64::from(i) / 3000.0), [2.5, y, z]);
        let nearest = (0..=3000).map(gap).fold(f64::INFINITY, f64::min);
        assert!(nearest < 5e-3, "{y} {z}: {nearest}");
    }
}
