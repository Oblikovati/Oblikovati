// SPDX-License-Identifier: GPL-2.0-only
//! The layers of section curves (#4405).
use super::*;

fn layer(points: &[[f64; 3]]) -> Option<&'static str> {
    let curve = NurbsCurve3D::from_cvs(points.len() - 1, points.to_vec(), None);
    layer_of(&[&curve.expect("test curve")])
}

#[test]
fn the_normal_of_the_plane_gives_the_layer() {
    let tilted = |angle: f64| {
        let x = (angle.to_radians()).tan();
        layer(&[[0.0; 3], [x, 1.0, 0.0], [0.0, 2.0, 1.0]].map(|[_, y, z]| [x * z, y, z]))
    };
    assert_eq!(tilted(0.0), Some("sections_X"));
    assert_eq!(tilted(0.9), Some("sections_X"));
    assert_eq!(tilted(1.1), Some("sections_oblique"));
    assert_eq!(
        layer(&[[0.0, 5.0, 0.0], [1.0, 5.0, 2.0], [3.0, 5.0, 0.0]]),
        Some("sections_Y")
    );
    assert_eq!(
        layer(&[[0.0; 3], [1.0, 2.0, 0.0], [3.0, 0.0, 0.0]]),
        Some("sections_Z")
    );
}

#[test]
fn a_line_is_oblique_and_a_space_curve_has_no_layer() {
    assert_eq!(
        layer(&[[0.0; 3], [1.0, 0.0, 0.0]]),
        Some("sections_oblique")
    );
    let twisted = [[0.0; 3], [1.0, 2.0, 0.0], [2.0, 0.0, 1.0], [3.0, 1.0, 0.0]];
    assert_eq!(layer(&twisted), None);
    assert_eq!(layer_of(&[]), None);
}
