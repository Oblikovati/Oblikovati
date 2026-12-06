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
    let Ok(kind) = adaptor.get_type() else {
        return shape.clone();
    };
    if matches!(kind, SurfaceType::Plane) {
        return adaptor
            .plane()
            .ok()
            .and_then(|plane| {
                BRepBuilderAPIMakeFace::from_plane_bounds(
                    plane,
                    (-half_size, half_size, -half_size, half_size),
                )
                .ok()
                .and_then(|mut m| m.shape().cloned().ok())
            })
            .unwrap_or_else(|| shape.clone());
    }
    let (Ok(v0), Ok(v1)) = (adaptor.first_v_parameter(), adaptor.last_v_parameter()) else {
        return shape.clone();
    };
    if !v0.is_finite() || !v1.is_finite() {
        return shape.clone();
    }
    let v_mid = 0.5 * (v0 + v1);
    let half_v = ((v1 - v0).abs() * 0.5 + half_size).max(half_size);
    let extended = match kind {
        SurfaceType::Cylinder => adaptor.cylinder().ok().and_then(|cyl| {
            BRepBuilderAPIMakeFace::from_cylinder_bounds(
                cyl,
                (0.0, std::f64::consts::TAU, v_mid - half_v, v_mid + half_v),
            )
            .ok()
            .and_then(|mut m| m.shape().cloned().ok())
        }),
        SurfaceType::Cone => adaptor.cone().ok().and_then(|cone| {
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
            BRepBuilderAPIMakeFace::from_cone_bounds(cone, (0.0, std::f64::consts::TAU, v_lo, v_hi))
                .ok()
                .and_then(|mut m| m.shape().cloned().ok())
        }),
        _ => None,
    };
    extended.unwrap_or_else(|| shape.clone())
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
    let Ok(face) = topods::face(shape) else {
        return fallback;
    };
    let Ok(adaptor) = BRepAdaptorSurface::with_face(&face, true) else {
        return fallback;
    };
    if !matches!(adaptor.get_type(), Ok(SurfaceType::Cone)) {
        return fallback;
    }
    let Ok(cone) = adaptor.cone() else {
        return fallback;
    };
    let (Ok(u0), Ok(u1), Ok(v0), Ok(v1)) = (
        adaptor.first_u_parameter(),
        adaptor.last_u_parameter(),
        adaptor.first_v_parameter(),
        adaptor.last_v_parameter(),
    ) else {
        return fallback;
    };
    if !u0.is_finite() || !u1.is_finite() || !v0.is_finite() || !v1.is_finite() {
        return fallback;
    }
    let Ok(d1) = adaptor.d1(0.5 * (u0 + u1), 0.5 * (v0 + v1)) else {
        return fallback;
    };
    let du = [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()];
    let dv = [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()];
    let mut normal = [
        du[1] * dv[2] - du[2] * dv[1],
        du[2] * dv[0] - du[0] * dv[2],
        du[0] * dv[1] - du[1] * dv[0],
    ];
    let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if len <= crate::tolerances::SINGULARITY_TOL {
        return fallback;
    }
    for c in &mut normal {
        *c /= len;
    }
    if face.orientation() == Orientation::Reversed {
        for c in &mut normal {
            *c = -*c;
        }
    }
    let n_offset = if reverse_offset {
        normal
    } else {
        [-normal[0], -normal[1], -normal[2]]
    };
    let axis = *cone.axis().direction().coordinates();
    let axial_dot = n_offset[0] * axis[0] + n_offset[1] * axis[1] + n_offset[2] * axis[2];
    if axial_dot.abs() <= crate::tolerances::DIRECTION_TOL {
        return fallback;
    }
    let shift = offset / axial_dot;
    [axis[0] * shift, axis[1] * shift, axis[2] * shift]
}
