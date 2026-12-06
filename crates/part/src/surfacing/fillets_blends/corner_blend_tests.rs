// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3-sided and 4-sided Class-A corner blends (Milestone M49 P1, #4252).

use super::super::{primary_surfaces::primitive_plane, tool_contract::ClassAContinuityTolerances};
use super::corner_blend::{
    CornerBlend3Spec, CornerBlend4Spec, CornerBoundary, verify_corner_blend_3,
    verify_corner_blend_4,
};
use super::edge_eval::SurfaceEdgeSide;
use crate::vec3;

const GEOM_EPS: f64 = 1e-12;

#[test]
fn four_sided_corner_blend_closes_and_aligns_g1_with_all_four_boundaries() {
    let bottom = primitive_plane([0.0, -3.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0)
        .expect("bottom");
    let top =
        primitive_plane([0.0, 4.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).expect("top");
    let left = primitive_plane([-3.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.0, 4.0)
        .expect("left");
    let right = primitive_plane([4.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.0, 4.0)
        .expect("right");

    let spec = CornerBlend4Spec {
        v_min_edge: CornerBoundary {
            surface: bottom,
            side: SurfaceEdgeSide::VMax,
            flip: false,
            tangent_scale: 1.0,
        },
        v_max_edge: CornerBoundary {
            surface: top,
            side: SurfaceEdgeSide::VMin,
            flip: false,
            tangent_scale: 1.0,
        },
        u_min_edge: CornerBoundary {
            surface: left,
            side: SurfaceEdgeSide::UMax,
            flip: false,
            tangent_scale: 1.0,
        },
        u_max_edge: CornerBoundary {
            surface: right,
            side: SurfaceEdgeSide::UMin,
            flip: false,
            tangent_scale: 1.0,
        },
        corner_tolerance: 1e-3,
    };
    let patch = spec.build().expect("4-sided corner blend");
    let report = verify_corner_blend_4(&patch, &spec, 10).expect("report");
    assert!(
        report.satisfies_g1(ClassAContinuityTolerances::default()),
        "4-sided corner G1 failed: {report:?}"
    );
}

#[test]
fn three_sided_corner_blend_closes_and_aligns_g1_with_all_three_boundaries() {
    let edge_a_surf = primitive_plane([0.0, -2.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 2.0)
        .expect("edge_a_surf");
    let dir_b = vec3::normalize([-2.0, 3.5, 0.0], GEOM_EPS).expect("dir_b");
    let out_b = [dir_b[1], -dir_b[0], 0.0];
    let len_b = vec3::norm([-2.0, 3.5, 0.0]);
    let edge_b_surf =
        primitive_plane([4.0, 0.0, 0.0], out_b, dir_b, 2.0, len_b).expect("edge_b_surf");
    let dir_c = vec3::normalize([2.0, 3.5, 0.0], GEOM_EPS).expect("dir_c");
    let out_c = [-dir_c[1], dir_c[0], 0.0];
    let len_c = vec3::norm([2.0, 3.5, 0.0]);
    let edge_c_surf =
        primitive_plane([0.0, 0.0, 0.0], out_c, dir_c, 2.0, len_c).expect("edge_c_surf");

    let spec = CornerBlend3Spec {
        edge_a: CornerBoundary {
            surface: edge_a_surf,
            side: SurfaceEdgeSide::VMax,
            flip: false,
            tangent_scale: 1.0,
        },
        edge_b: CornerBoundary {
            surface: edge_b_surf,
            side: SurfaceEdgeSide::UMin,
            flip: false,
            tangent_scale: 1.0,
        },
        edge_c: CornerBoundary {
            surface: edge_c_surf,
            side: SurfaceEdgeSide::UMin,
            flip: false,
            tangent_scale: 1.0,
        },
        corner_tolerance: 1e-3,
    };
    let patch = spec.build().expect("3-sided corner blend");
    let report = verify_corner_blend_3(&patch, &spec, 10).expect("report");
    assert!(
        report.satisfies_g1(ClassAContinuityTolerances::default()),
        "3-sided corner G1 failed: {report:?}"
    );
}
