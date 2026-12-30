// SPDX-License-Identifier: GPL-2.0-only
//! The number of faces for a deviation (#4405).
use super::*;

/// A sheet of 4 x 4 cm that is a parabola with a height of `rise` cm along its length.
fn arch(rise: f64) -> NurbsSurfacePatch {
    let column = |x: f64, z: f64| vec![[x, 0.0, z], [x, 4.0, z]];
    let net = vec![column(0.0, 0.0), column(2.0, 2.0 * rise), column(4.0, 0.0)];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(2, 1, knots, vec![0.0, 0.0, 1.0, 1.0], net, None).unwrap()
}

#[test]
fn a_flat_direction_needs_one_face() {
    let faces = spaced_faces(&arch(1.0), ([4, 4], [None, Some(0.1)]));
    assert_eq!(faces, Ok([4, 1]));
    assert_eq!(
        spaced_faces(&arch(0.0), ([4, 4], [Some(1e-6); 2])),
        Ok([1, 1])
    );
}

#[test]
fn a_smaller_deviation_needs_more_faces() {
    let faces = |limit| spaced_faces(&arch(1.0), ([4, 4], [Some(limit), None])).unwrap()[0];
    let counts = [1.1, 0.1, 0.01, 0.001].map(faces);
    assert_eq!(counts[0], 1);
    assert!(
        counts.windows(2).all(|pair| pair[0] < pair[1]),
        "{counts:?}"
    );
    let kept = deviation(&arch(1.0), 0, counts[2]).unwrap();
    let before = deviation(&arch(1.0), 0, counts[2] - 1).unwrap();
    assert!(kept <= 0.01 && before > 0.01, "{before} {kept}");
}

#[test]
fn a_deviation_that_no_cage_keeps_is_refused() {
    for limit in [0.0, -1.0, f64::NAN, 1e-12] {
        let reason = spaced_faces(&arch(1.0), ([4, 4], [Some(limit), None])).unwrap_err();
        assert!(reason.contains("deviation"), "{reason}");
    }
}
