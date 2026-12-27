// SPDX-License-Identifier: GPL-2.0-only
//! Analytic surface extension and normal-offset helpers for extrude-to-surface (#4224, #4238).
use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods, topods::Shape};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::Orientation};
use martensite_tkmath::geom_abs::SurfaceType;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakeShape};

/// Extend an analytic bound face (`Plane`, `Cylinder`, `Cone`) so it cleanly spans the extruded
/// profile while keeping cones strictly on their valid single nappe (never crossing the apex).
pub(super) fn extend_analytic_bound_face(shape: &Shape, half_size: f64) -> Shape {
    let Ok(face) = topods::face(shape) else {
        return shape.clone();
    };
    let Ok(adaptor) = BRepAdaptorSurface::with_face(&face, true) else {
        return shape.clone();
    };
    let extended = match adaptor.get_type() {
        Ok(SurfaceType::Plane) => extend_plane_bound(&adaptor, half_size),
        Ok(SurfaceType::Cylinder) => extend_cylinder_bound(&adaptor, half_size),
        Ok(SurfaceType::Cone) => extend_cone_bound(&adaptor, half_size),
        _ => None,
    };
    extended.unwrap_or_else(|| shape.clone())
}

fn extend_plane_bound(adaptor: &BRepAdaptorSurface, half_size: f64) -> Option<Shape> {
    let plane = adaptor.plane().ok()?;
    let mut maker = BRepBuilderAPIMakeFace::from_plane_bounds(
        plane,
        (-half_size, half_size, -half_size, half_size),
    )
    .ok()?;
    maker.shape().cloned().ok()
}

fn finite_v_bounds(adaptor: &BRepAdaptorSurface, half_size: f64) -> Option<(f64, f64, f64, f64)> {
    let (v0, v1) = (
        adaptor.first_v_parameter().ok()?,
        adaptor.last_v_parameter().ok()?,
    );
    if !v0.is_finite() || !v1.is_finite() {
        return None;
    }
    let v_mid = 0.5 * (v0 + v1);
    let half_v = ((v1 - v0).abs() * 0.5 + half_size).max(half_size);
    Some((v0, v1, v_mid, half_v))
}

fn extend_cylinder_bound(adaptor: &BRepAdaptorSurface, half_size: f64) -> Option<Shape> {
    let (_, _, v_mid, half_v) = finite_v_bounds(adaptor, half_size)?;
    let cyl = adaptor.cylinder().ok()?;
    let bounds = (0.0, std::f64::consts::TAU, v_mid - half_v, v_mid + half_v);
    let mut maker = BRepBuilderAPIMakeFace::from_cylinder_bounds(cyl, bounds).ok()?;
    maker.shape().cloned().ok()
}

fn extend_cone_bound(adaptor: &BRepAdaptorSurface, half_size: f64) -> Option<Shape> {
    let (v0, v1, _, half_v) = finite_v_bounds(adaptor, half_size)?;
    let cone = adaptor.cone().ok()?;
    let sin_a = cone.semi_angle().sin();
    if sin_a.abs() < crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    let v_apex = -cone.ref_radius() / sin_a;
    let (v_lo, v_hi) = if sin_a > 0.0 {
        (v_apex, v0.max(v1).max(v_apex) + half_v)
    } else {
        (v0.min(v1).min(v_apex) - half_v, v_apex)
    };
    let mut maker =
        BRepBuilderAPIMakeFace::from_cone_bounds(cone, (0.0, std::f64::consts::TAU, v_lo, v_hi))
            .ok()?;
    maker.shape().cloned().ok()
}

/// Compute the effective translation vector for `OffsetFromSurface` on a solid face (#4238).
///
/// For a conical face, a true normal offset by `offset` along the inward (`reverse_offset == false`)
/// or outward (`reverse_offset == true`) topological face normal is geometrically identical to
/// shifting the cone along its axis by `offset / dot(n_offset, axis)` (i.e. `±offset / sin(|alpha|)`).
/// Other surface kinds preserve the extrusion-axis `fallback` translation.
pub(super) fn effective_offset_translation(
    shape: &Shape,
    fallback: [f64; 3],
    offset: f64,
    reverse_offset: bool,
) -> [f64; 3] {
    cone_offset_translation(shape, offset, reverse_offset).unwrap_or(fallback)
}

fn cone_offset_translation(shape: &Shape, offset: f64, reverse_offset: bool) -> Option<[f64; 3]> {
    let face = topods::face(shape).ok()?;
    let adaptor = BRepAdaptorSurface::with_face(&face, true).ok()?;
    if !matches!(adaptor.get_type(), Ok(SurfaceType::Cone)) {
        return None;
    }
    let cone = adaptor.cone().ok()?;
    let normal = midpoint_face_normal(&adaptor, face.orientation())?;
    let n_offset = if reverse_offset {
        normal
    } else {
        normal.map(|c| -c)
    };
    let axis = *cone.axis().direction().coordinates();
    let axial_dot = n_offset[0] * axis[0] + n_offset[1] * axis[1] + n_offset[2] * axis[2];
    (axial_dot.abs() > crate::tolerances::DIRECTION_TOL)
        .then(|| axis.map(|c| c * (offset / axial_dot)))
}

fn midpoint_face_normal(
    adaptor: &BRepAdaptorSurface,
    orientation: Orientation,
) -> Option<[f64; 3]> {
    let (u, v) = finite_uv_mid(adaptor)?;
    let d1 = adaptor.d1(u, v).ok()?;
    let du = [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()];
    let dv = [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()];
    let normal = [
        du[1] * dv[2] - du[2] * dv[1],
        du[2] * dv[0] - du[0] * dv[2],
        du[0] * dv[1] - du[1] * dv[0],
    ];
    normalize_oriented(normal, orientation)
}

fn finite_uv_mid(adaptor: &BRepAdaptorSurface) -> Option<(f64, f64)> {
    let (u0, u1) = (
        adaptor.first_u_parameter().ok()?,
        adaptor.last_u_parameter().ok()?,
    );
    let (v0, v1) = (
        adaptor.first_v_parameter().ok()?,
        adaptor.last_v_parameter().ok()?,
    );
    let ok = u0.is_finite() && u1.is_finite() && v0.is_finite() && v1.is_finite();
    ok.then_some((0.5 * (u0 + u1), 0.5 * (v0 + v1)))
}

fn normalize_oriented(normal: [f64; 3], orientation: Orientation) -> Option<[f64; 3]> {
    let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if len <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    let sign = if orientation == Orientation::Reversed {
        -1.0
    } else {
        1.0
    };
    Some([
        sign * normal[0] / len,
        sign * normal[1] / len,
        sign * normal[2] / len,
    ])
}
