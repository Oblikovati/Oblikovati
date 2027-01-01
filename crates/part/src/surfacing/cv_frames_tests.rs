// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::Point;
use oblikovati_foundation::DocumentId;

fn part() -> PartDocument {
    PartDocument::new(DocumentId::new(1).unwrap(), "Part1")
}

/// A flat skewed patch of degree 1.
fn skewed() -> BSplineSurfaceDef {
    let pole = |x, y| Point { x, y, z: 0.0 };
    BSplineSurfaceDef {
        degree_u: 1,
        degree_v: 1,
        poles_u: 2,
        poles_v: 2,
        poles: Some(vec![pole(0., 0.), pole(3., 4.), pole(5., 0.), pole(8., 4.)]),
        knots_u: Some(vec![0., 0., 1., 1.]),
        knots_v: Some(vec![0., 0., 1., 1.]),
        ..Default::default()
    }
}

#[test]
fn the_directions_follow_the_rows_and_the_columns() {
    let found = part().cv_directions(&skewed(), [1, 1]).unwrap();
    let expected = [[1.0, 0.0, 0.0], [0.6, 0.8, 0.0], [0.0, 0.0, 1.0]];
    for (found, expected) in found.iter().zip(expected) {
        assert!(crate::vec3::dist(*found, expected) < 1e-12, "{found:?}");
    }
}

#[test]
fn a_cv_outside_the_net_is_refused() {
    let refused = part().cv_directions(&skewed(), [2, 0]);
    assert!(refused.unwrap_err().contains("[2, 2] net"));
}
