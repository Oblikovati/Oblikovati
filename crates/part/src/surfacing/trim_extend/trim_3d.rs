// SPDX-License-Identifier: GPL-2.0-only
//! Surface trimming by 3D NURBS curve projection and surface-plane intersection
//! (Milestone M49 P2, #4253).

use super::TrimExtendError;
use super::cos::{CurveOnSurface2D, project_curve_onto_surface};
use super::cos_intersect::surface_plane_intersection_cos;
use super::open_cut::split_uv_domain_with_open_curve;
use super::trim::{TrimKeepRegion, build_split_trimmed_body, trim_surface_with_uv_loop};
use super::uv_poly::{is_closed_uv_curve, natural_uv_polygon, sample_cos_uv};
use crate::feature::non_parametric_base::BrepBodyModel;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;

/// Project a 3D `NurbsCurve3D` (open or closed) onto `patch` via [`project_curve_onto_surface`],
/// construct closed 2D UV trim loop(s), and emit a certified trimmed ADR-0044 [`BrepBodyModel`].
///
/// - When the projected UV curve is **closed**, `KeepInside` retains the interior of the loop,
///   `KeepOutside` punches the loop as a hole in the natural domain, and `Divide` returns both.
/// - When the projected UV curve is **open**, it must reach the edge of the surface at both ends,
///   splitting the natural domain into two complementary trimmed faces:
///   `KeepInside` retains the left-hand side of the oriented curve, `KeepOutside` retains the
///   right-hand side, and `Divide` returns both faces.
///
/// Example:
/// ```ignore
/// let body = trim_surface_by_3d_curve(&patch, &curve, Some([0.0, 0.0, -1.0]), TrimKeepRegion::KeepInside)?;
/// ```ignore
pub fn trim_surface_by_3d_curve(
    patch: &NurbsSurfacePatch,
    curve_3d: &NurbsCurve3D,
    direction: Option<[f64; 3]>,
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let cos = project_curve_onto_surface(curve_3d, patch, direction)?;
    trim_surface_by_cos(patch, &cos, keep, None)
}

/// Intersect `patch` with the plane `(plane_origin, plane_normal)` via
/// [`surface_plane_intersection_cos`] and trim away the discarded side.
///
/// - When the intersection contour is **open** (crossing from boundary to boundary), `KeepInside`
///   retains the negative-normal (inside) side (`dot(P - origin, normal) <= 0`), `KeepOutside`
///   retains the positive-normal (outside) side (`dot(P - origin, normal) >= 0`), and `Divide`
///   returns `[inside_face, outside_face]`.
/// - When the intersection contour is **closed** (e.g. a horizontal slice through a dome),
///   `KeepInside` retains the enclosed region, `KeepOutside` punches it as a hole, and `Divide`
///   returns both.
///
/// Example:
/// ```ignore
/// let body = trim_surface_by_plane(&patch, [5.0, 0.0, 0.0], [1.0, 0.0, 0.0], TrimKeepRegion::KeepInside)?;
/// ```ignore
pub fn trim_surface_by_plane(
    patch: &NurbsSurfacePatch,
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let n_unit =
        vec3::normalize(plane_normal, crate::tolerances::SINGULARITY_TOL).ok_or_else(|| {
            TrimExtendError::InvalidInput(format!(
                "plane normal {plane_normal:?}: must be non-zero"
            ))
        })?;
    let cos = surface_plane_intersection_cos(patch, plane_origin, n_unit)?;
    trim_surface_by_cos(patch, &cos, keep, Some((plane_origin, n_unit)))
}

fn trim_surface_by_cos(
    patch: &NurbsSurfacePatch,
    cos: &CurveOnSurface2D,
    keep: TrimKeepRegion,
    plane_side: Option<([f64; 3], [f64; 3])>,
) -> Result<BrepBodyModel, TrimExtendError> {
    let uv_pts = sample_cos_uv(cos, patch, (cos.control_points.len() * 2).clamp(32, 96));
    if uv_pts.len() < 2 {
        return Err(TrimExtendError::InvalidInput(
            "projected UV curve collapsed to fewer than 2 distinct points".into(),
        ));
    }
    if is_closed_uv_curve(&uv_pts, patch) {
        return trim_surface_with_uv_loop(patch, &uv_pts[..uv_pts.len() - 1], keep);
    }
    let natural = natural_uv_polygon(patch);
    let (mut la, mut lb) = split_uv_domain_with_open_curve(patch, &uv_pts, (&natural, &[]))?;
    orient_plane_split(patch, &mut la, &mut lb, plane_side);
    build_split_trimmed_body(patch, &la, &lb, keep)
}

fn orient_plane_split(
    patch: &NurbsSurfacePatch,
    loop_a: &mut Vec<[f64; 2]>,
    loop_b: &mut Vec<[f64; 2]>,
    plane_side: Option<([f64; 3], [f64; 3])>,
) {
    if let Some((o, n)) = plane_side
        && average_plane_signed_dist(patch, loop_a, o, n)
            > average_plane_signed_dist(patch, loop_b, o, n)
    {
        std::mem::swap(loop_a, loop_b);
    }
}

fn average_plane_signed_dist(
    patch: &NurbsSurfacePatch,
    polygon: &[[f64; 2]],
    origin: [f64; 3],
    normal_unit: [f64; 3],
) -> f64 {
    if polygon.is_empty() {
        return 0.0;
    }
    let n = polygon.len() as f64;
    let sum_u: f64 = polygon.iter().map(|p| p[0]).sum();
    let sum_v: f64 = polygon.iter().map(|p| p[1]).sum();
    let signed = |u, v| vec3::dot(vec3::sub(patch.eval(u, v), origin), normal_unit);
    let total =
        signed(sum_u / n, sum_v / n) + polygon.iter().map(|p| signed(p[0], p[1])).sum::<f64>();
    total / (n + 1.0)
}
