// SPDX-License-Identifier: GPL-2.0-only
//! The patches of a cage with irregular points have no gap (#4395).
use super::{SubdCage, SubdError, catmull_clark_subdivide, subd_to_nurbs_patches};
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, vec_dist};
use std::collections::BTreeMap;

/// The four control points of each side, from the smaller end to the larger one.
fn sides(patch: &NurbsSurfacePatch) -> [Vec<[u64; 3]>; 4] {
    let at = |u: usize, v: usize| patch.cv_grid[u][v].map(|value| (value + 0.0).to_bits());
    let line = |point: &dyn Fn(usize) -> [u64; 3]| {
        let line: Vec<_> = (0..4).map(point).collect();
        let back: Vec<_> = line.iter().rev().copied().collect();
        line.min(back)
    };
    [
        line(&|at_u| at(at_u, 0)),
        line(&|at_u| at(at_u, 3)),
        line(&|at_v| at(0, at_v)),
        line(&|at_v| at(3, at_v)),
    ]
}

#[test]
fn the_patches_of_a_box_close_it() {
    let cage = SubdCage::box_cage(4.0, 3.0, 2.0).unwrap();
    for levels in 0..3 {
        let patches = subd_to_nurbs_patches(&cage, levels).unwrap().patches;
        assert_eq!(patches.len(), 6 * 4usize.pow(levels as u32));
        let mut uses = BTreeMap::new();
        for side in patches.iter().flat_map(sides) {
            *uses.entry(side).or_insert(0) += 1;
        }
        assert!(uses.values().all(|&count| count == 2), "level {levels}");
    }
}

/// The corners of the patches are points of the limit surface, also at the irregular points.
#[test]
fn a_corner_is_the_limit_of_its_point() {
    let cage = SubdCage::box_cage(4.0, 3.0, 2.0).unwrap();
    let fine = catmull_clark_subdivide(&cage, 6).unwrap();
    let patches = subd_to_nurbs_patches(&cage, 0).unwrap().patches;
    for (patch, quad) in patches.iter().zip(&cage.faces) {
        // A level keeps the numbers of the earlier points.
        let gap = vec_dist(patch.eval(0.0, 0.0), fine.vertices[quad[0]]);
        assert!(gap < 1e-3, "point {}: {gap}", quad[0]);
    }
}

#[test]
fn a_face_with_three_corners_needs_one_level() {
    let corners = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let cage = SubdCage::new(corners, vec![vec![0, 1, 2]]).unwrap();
    let refused = subd_to_nurbs_patches(&cage, 0).unwrap_err();
    assert_eq!(
        refused,
        SubdError::NotAQuad {
            face: 0,
            corners: 3
        }
    );
    assert_eq!(subd_to_nurbs_patches(&cage, 1).unwrap().patches.len(), 3);
}
