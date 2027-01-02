// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::{
    primary_surfaces::primitive_plane,
    trim_extend::{
        CurveOnSurface2D, TrimKeepRegion, trim::signed_area_2d, trim_chain::trim_body_by_uv_line,
        trim_surface_along_curve,
    },
};

fn plate() -> NurbsSurfacePatch {
    primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap()
}

/// The poles of a parabola are not on it. Its area below the line v = 0.5 is 2/3 of 0.25.
#[test]
fn a_curved_edge_gives_places_on_its_curve() {
    let curve = CurveOnSurface2D {
        degree: 2,
        control_points: vec![[0.0, 0.5], [0.5, 0.0], [1.0, 0.5]],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        max_3d_residual: 0.0,
    };
    let body = trim_surface_along_curve(&plate(), &curve, &[[1.0, 1.0], [0.0, 1.0]]);
    let (outer, holes) = face_outer_and_holes(&body.faces[0], &plate());
    let wanted = 0.5 + 2.0 / 3.0 * 0.25;
    assert!((signed_area_2d(&outer) - wanted).abs() < 1e-4, "{outer:?}");
    assert!(holes.is_empty());
}

#[test]
fn a_line_through_places_keeps_the_part_on_its_left() {
    let body = plate().to_brep_body_model();
    let line = [[0.25, 0.0], [0.25, 1.0]];
    let kept = trim_body_by_uv_line(&body, &line, TrimKeepRegion::KeepInside).unwrap();
    let (outer, _) = face_outer_and_holes(&kept.faces[0], &plate());
    assert!((signed_area_2d(&outer) - 0.25).abs() < 1e-9, "{outer:?}");
}
