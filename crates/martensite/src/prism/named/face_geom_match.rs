// SPDX-License-Identifier: GPL-2.0-only
//! General geometric face lookup by surface point and outward normal (#4224).
use super::*;
use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::Orientation};
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPIMakeVertex},
    brep_extrema::BRepExtremaDistShapeShape,
};

const PLANAR_COS_TOL: f64 = 0.999;
const CURVED_COS_TOL: f64 = 0.98;
const PARAM_CLAMP: f64 = 1e4;
const PROJ_GRID: usize = 8;

/// Match result for geometric face selection: `(flipped_normal, center_dist, surface_dist, key)`.
pub type FaceGeomMatch = (bool, f64, f64, Vec<u8>);

impl NamedSolid {
    /// Find the best matching face (planar, cylindrical, conical, spherical, or other surface)
    /// near `query_point` (internal cm) with outward `unit_normal`.
    pub fn match_face_by_point_and_normal(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        query_point: [f64; 3],
        unit_normal: [f64; 3],
        dist_tol_cm: f64,
    ) -> Result<Option<FaceGeomMatch>, String> {
        let keys = self.face_reference_keys(history, document)?;
        let mut best: Option<FaceGeomMatch> = None;
        for key in &keys {
            if let Ok(plane) = self.face_plane(history, document, key) {
                let face_normal = plane.normal();
                let dot = dot3(face_normal, unit_normal);
                if dot.abs() < PLANAR_COS_TOL {
                    continue;
                }
                let plane_origin = plane.recipe().origin;
                let plane_dist = dot3(sub3(query_point, plane_origin), face_normal).abs();
                if plane_dist > dist_tol_cm {
                    continue;
                }
                let center = self
                    .face_bounds_center(history, document, key)
                    .unwrap_or(plane_origin);
                let center_dist = dist3(query_point, center);
                let flipped = dot < 0.0;
                update_best(&mut best, (flipped, center_dist, plane_dist, key.clone()));
                continue;
            }
            let Ok(face_shape) = self.named_face_shape(history, document, key) else {
                continue;
            };
            let Some((surf_dist, on_face)) = project_point_to_face(query_point, &face_shape)?
            else {
                continue;
            };
            if surf_dist > dist_tol_cm {
                continue;
            }
            let Some(face_normal) = surface_outward_normal(&face_shape, on_face)? else {
                continue;
            };
            let dot = dot3(face_normal, unit_normal);
            if dot.abs() < CURVED_COS_TOL {
                continue;
            }
            let center = self
                .face_bounds_center(history, document, key)
                .unwrap_or(on_face);
            let center_dist = dist3(query_point, center);
            let flipped = dot < 0.0;
            update_best(&mut best, (flipped, center_dist, surf_dist, key.clone()));
        }
        Ok(best)
    }

    /// Resolve a named face's B-rep `Shape` on this solid without requiring planarity.
    pub(crate) fn named_face_shape(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Shape, String> {
        match self {
            Self::Prism(body) => {
                let sources = body.blend_sources(history, document)?;
                let matches: Vec<_> = sources
                    .into_iter()
                    .filter(|(name, _)| name == key)
                    .map(|(_, shape)| shape)
                    .collect();
                match matches.as_slice() {
                    [shape] => Ok(shape.clone()),
                    _ => Err(format!(
                        "face reference {key:?}: expected 1 named face, found {}",
                        matches.len()
                    )),
                }
            }
            Self::Derived(body) => body.named_face_shape(history, document, key),
        }
    }
}

fn update_best(best: &mut Option<FaceGeomMatch>, candidate: FaceGeomMatch) {
    let replace = match best {
        None => true,
        Some((bf, bc, bd, _)) => (candidate.0, candidate.1, candidate.2) < (*bf, *bc, *bd),
    };
    if replace {
        *best = Some(candidate);
    }
}

fn project_point_to_face(point: [f64; 3], face: &Shape) -> Result<Option<(f64, [f64; 3])>, String> {
    let mut vertex_maker = BRepBuilderAPIMakeVertex::new(Point3::new(point[0], point[1], point[2]))
        .map_err(|cause| cause.to_string())?;
    let vertex = vertex_maker
        .shape()
        .map_err(|cause| cause.to_string())?
        .clone();
    let extrema = BRepExtremaDistShapeShape::with_shapes(&vertex, face, Default::default())
        .map_err(|cause| cause.to_string())?;
    if !extrema.is_done() || extrema.nb_solution() == 0 {
        return Ok(None);
    }
    let dist = extrema.value().map_err(|cause| cause.to_string())?;
    let on_face = extrema
        .point_on_shape2(1)
        .map_err(|cause| cause.to_string())?;
    Ok(Some((dist, [on_face.x(), on_face.y(), on_face.z()])))
}

fn surface_outward_normal(
    face_shape: &Shape,
    on_face: [f64; 3],
) -> Result<Option<[f64; 3]>, String> {
    let face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
    let surf = BRepAdaptorSurface::with_face(&face, true).map_err(|cause| cause.to_string())?;
    let u0 = clamp_param(surf.first_u_parameter().map_err(|e| e.to_string())?);
    let u1 = clamp_param(surf.last_u_parameter().map_err(|e| e.to_string())?);
    let v0 = clamp_param(surf.first_v_parameter().map_err(|e| e.to_string())?);
    let v1 = clamp_param(surf.last_v_parameter().map_err(|e| e.to_string())?);
    let (mut best_u, mut best_v, mut best_d2) = (0.5 * (u0 + u1), 0.5 * (v0 + v1), f64::INFINITY);
    for iu in 0..=PROJ_GRID {
        let u = u0 + (u1 - u0) * (iu as f64 / PROJ_GRID as f64);
        for iv in 0..=PROJ_GRID {
            let v = v0 + (v1 - v0) * (iv as f64 / PROJ_GRID as f64);
            if let Ok(p) = surf.value(u, v) {
                let d2 = dist2([p.x(), p.y(), p.z()], on_face);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best_u = u;
                    best_v = v;
                }
            }
        }
    }
    // Gauss-Newton refinement on (u, v) for exact surface normal at `on_face`.
    for _ in 0..10 {
        let Ok(d1) = surf.d1(best_u, best_v) else {
            break;
        };
        let r = [
            d1.point.x() - on_face[0],
            d1.point.y() - on_face[1],
            d1.point.z() - on_face[2],
        ];
        if dot3(r, r) < 1e-18 {
            break;
        }
        let du = [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()];
        let dv = [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()];
        let a11 = dot3(du, du);
        let a12 = dot3(du, dv);
        let a22 = dot3(dv, dv);
        let det = a11 * a22 - a12 * a12;
        if det.abs() < 1e-18 {
            break;
        }
        let b1 = -dot3(du, r);
        let b2 = -dot3(dv, r);
        let step_u = (b1 * a22 - b2 * a12) / det;
        let step_v = (a11 * b2 - a12 * b1) / det;
        best_u = (best_u + step_u).clamp(u0, u1);
        best_v = (best_v + step_v).clamp(v0, v1);
        if step_u * step_u + step_v * step_v < 1e-18 {
            break;
        }
    }
    let d1 = surf.d1(best_u, best_v).map_err(|e| e.to_string())?;
    let du = [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()];
    let dv = [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()];
    let n = cross3(du, dv);
    let len = dot3(n, n).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        return Ok(None);
    }
    let sign = if face_shape.orientation() == Orientation::Reversed {
        -1.0
    } else {
        1.0
    };
    Ok(Some([
        sign * n[0] / len,
        sign * n[1] / len,
        sign * n[2] / len,
    ]))
}

fn clamp_param(v: f64) -> f64 {
    if !v.is_finite() {
        0.0
    } else {
        v.clamp(-PARAM_CLAMP, PARAM_CLAMP)
    }
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d)
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    dist2(a, b).sqrt()
}
