// SPDX-License-Identifier: GPL-2.0-only
//! Tests of an extension that stays a surface of its own (#4405).

use super::{ExtendMode, extend_surface_edge, extension_of_edge};
use crate::{
    surfacing::{
        primary_surfaces::{NurbsSurfacePatch, primitive_cylinder_with_options},
        symmetry::SurfaceBoundaryEdge::{self, UMax, UMin, VMax, VMin},
    },
    vec3,
};

const MODES: [ExtendMode; 4] = [
    ExtendMode::Linear,
    ExtendMode::Extrapolate,
    ExtendMode::AlongEdge,
    ExtendMode::Circular,
];

/// A rational surface with a different shape along each side.
fn quarter_cylinder() -> NurbsSurfacePatch {
    let axis = [0.0, 0.0, 1.0];
    let sweep = Some(90.0);
    let body = primitive_cylinder_with_options([0.0; 3], axis, 2.0, 5.0, None, None, sweep, None);
    let surface = body.expect("cylinder").faces.remove(0).surface;
    NurbsSurfacePatch::from_bspline_surface_model(&surface.bspline.expect("spline")).expect("patch")
}

/// The point at `along` on the side `edge`.
fn on_side(patch: &NurbsSurfacePatch, edge: SurfaceBoundaryEdge, along: f64) -> [f64; 3] {
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let (u, v) = (u0 + along * (u1 - u0), v0 + along * (v1 - v0));
    match edge {
        UMin => patch.eval(u0, v),
        UMax => patch.eval(u1, v),
        VMin => patch.eval(u, v0),
        VMax => patch.eval(u, v1),
    }
}

fn opposite(edge: SurfaceBoundaryEdge) -> SurfaceBoundaryEdge {
    match edge {
        UMin => UMax,
        UMax => UMin,
        VMin => VMax,
        VMax => VMin,
    }
}

/// The extended surface is the source of the expected shape: it has the same points outside.
#[test]
fn an_extension_is_the_part_of_the_extended_surface_after_the_old_edge() {
    let base = quarter_cylinder();
    for (edge, mode) in [UMin, UMax, VMin, VMax]
        .map(|edge| MODES.map(|mode| (edge, mode)))
        .concat()
    {
        let whole = extend_surface_edge(&base, edge, 1.5, mode).expect("extended");
        let part = extension_of_edge(&base, edge, 1.5, mode).expect("extension");
        let ((u0, u1), (v0, v1)) = (part.u_domain(), part.v_domain());
        for step in [0.0, 0.3, 0.5, 1.0] {
            let (u, v) = (u0 + step * (u1 - u0), v0 + step * (v1 - v0));
            let gap = vec3::norm(vec3::sub(part.eval(u, v), whole.eval(u, v)));
            assert!(gap < 1e-12, "{edge:?} {mode:?} at {step}: gap {gap}");
            let [old, new] = [(&base, edge), (&part, opposite(edge))]
                .map(|(patch, side)| on_side(patch, side, step));
            let gap = vec3::norm(vec3::sub(new, old));
            assert!(gap < 1e-12, "{edge:?} {mode:?}: {gap} from the old edge");
        }
    }
}

/// A merge extrapolation has no knot at the old edge, thus it has no part to separate.
#[test]
fn a_merge_mode_and_a_bad_distance_have_no_separate_extension() {
    let base = quarter_cylinder();
    let merge = extension_of_edge(&base, UMax, 1.0, ExtendMode::Merge).unwrap_err();
    assert!(merge.to_string().contains("separate surface"), "{merge}");
    let zero = extension_of_edge(&base, UMax, 0.0, ExtendMode::Linear).unwrap_err();
    assert!(zero.to_string().contains("extend distance 0"), "{zero}");
}
