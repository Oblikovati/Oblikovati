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
        let query = (query_point, unit_normal, dist_tol_cm);
        let mut best: Option<FaceGeomMatch> = None;
        for key in self.face_reference_keys(history, document)? {
            if let Some(c) = self.match_single_face(history, document, &key, query)? {
                update_best(&mut best, c);
            }
        }
        Ok(best)
    }

    fn match_single_face(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
        query: ([f64; 3], [f64; 3], f64),
    ) -> Result<Option<FaceGeomMatch>, String> {
        match self.face_plane(history, document, key) {
            Ok(plane) => Ok(self.match_planar_face((history, document, key), plane, query)),
            Err(_) => self.match_curved_face((history, document, key), query),
        }
    }

    fn match_planar_face(
        &self,
        (history, doc, key): (&DocumentEditHistory, DocumentGuid, &[u8]),
        plane: crate::sketch::SketchPlane,
        (pt, unit_normal, tol): ([f64; 3], [f64; 3], f64),
    ) -> Option<FaceGeomMatch> {
        let (fnorm, origin) = (plane.normal(), plane.recipe().origin);
        let dot = dot3(fnorm, unit_normal);
        let dist = dot3(sub3(pt, origin), fnorm).abs();
        if dot.abs() < PLANAR_COS_TOL || dist > tol {
            return None;
        }
        let center = self.face_bounds_center(history, doc, key).unwrap_or(origin);
        Some((dot < 0.0, dist3(pt, center), dist, key.to_vec()))
    }

    fn match_curved_face(
        &self,
        (history, doc, key): (&DocumentEditHistory, DocumentGuid, &[u8]),
        (pt, unit_normal, tol): ([f64; 3], [f64; 3], f64),
    ) -> Result<Option<FaceGeomMatch>, String> {
        let Ok(shape) = self.named_face_shape(history, doc, key) else {
            return Ok(None);
        };
        let Some((dist, on_face, fnorm)) = curved_face_projection(&shape, pt, tol)? else {
            return Ok(None);
        };
        let dot = dot3(fnorm, unit_normal);
        if dot.abs() < CURVED_COS_TOL {
            return Ok(None);
        }
        let center = self
            .face_bounds_center(history, doc, key)
            .unwrap_or(on_face);
        Ok(Some((dot < 0.0, dist3(pt, center), dist, key.to_vec())))
    }

    /// Resolve a named face's B-rep `Shape` on this solid without requiring planarity.
    pub(crate) fn named_face_shape(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<Shape, String> {
        match self {
            Self::Prism(body) => prism_face_shape(body, history, document, key),
            Self::Derived(body) => body.named_face_shape(history, document, key),
        }
    }
}

fn prism_face_shape(
    body: &NamedPrismSnapshot,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    key: &[u8],
) -> Result<Shape, String> {
    let matches: Vec<_> = body
        .blend_sources(history, document)?
        .into_iter()
        .filter_map(|(name, shape)| (name == key).then_some(shape))
        .collect();
    match matches.as_slice() {
        [shape] => Ok(shape.clone()),
        _ => Err(format!(
            "face reference {key:?}: expected 1 named face, found {}",
            matches.len()
        )),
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

pub(super) fn project_point_to_face(
    point: [f64; 3],
    face: &Shape,
) -> Result<Option<(f64, [f64; 3])>, String> {
    let mut maker = BRepBuilderAPIMakeVertex::new(Point3::new(point[0], point[1], point[2]))
        .map_err(|c| c.to_string())?;
    let vertex = maker.shape().map_err(|c| c.to_string())?.clone();
    let ext = BRepExtremaDistShapeShape::with_shapes(&vertex, face, Default::default())
        .map_err(|c| c.to_string())?;
    if !ext.is_done() || ext.nb_solution() == 0 {
        return Ok(None);
    }
    let dist = ext.value().map_err(|c| c.to_string())?;
    let p = ext.point_on_shape2(1).map_err(|c| c.to_string())?;
    Ok(Some((dist, [p.x(), p.y(), p.z()])))
}

type CurvedFaceHit = (f64, [f64; 3], [f64; 3]);

fn curved_face_projection(
    shape: &Shape,
    pt: [f64; 3],
    tol: f64,
) -> Result<Option<CurvedFaceHit>, String> {
    let Some((dist, on_face)) = project_point_to_face(pt, shape)? else {
        return Ok(None);
    };
    if dist > tol {
        return Ok(None);
    }
    Ok(surface_outward_normal(shape, on_face)?.map(|fnorm| (dist, on_face, fnorm)))
}

fn surface_outward_normal(
    face_shape: &Shape,
    on_face: [f64; 3],
) -> Result<Option<[f64; 3]>, String> {
    let face = topods::face(face_shape).map_err(|c| c.to_string())?;
    let surf = BRepAdaptorSurface::with_face(&face, true).map_err(|c| c.to_string())?;
    let bounds = surface_uv_bounds(&surf)?;
    let (u, v) = refine_uv(
        &surf,
        coarse_uv_seed(&surf, bounds, on_face),
        bounds,
        on_face,
    );
    let d1 = surf.d1(u, v).map_err(|e| e.to_string())?;
    let n = cross3(
        [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()],
        [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()],
    );
    Ok(oriented_unit_normal(n, face_shape.orientation()))
}

fn oriented_unit_normal(n: [f64; 3], orientation: Orientation) -> Option<[f64; 3]> {
    let len = dot3(n, n).sqrt();
    let sign = if orientation == Orientation::Reversed {
        -1.0
    } else {
        1.0
    };
    (len.is_finite() && len > crate::tolerances::SINGULARITY_TOL)
        .then(|| [sign * n[0] / len, sign * n[1] / len, sign * n[2] / len])
}

fn surface_uv_bounds(surf: &BRepAdaptorSurface) -> Result<[f64; 4], String> {
    Ok([
        clamp_param(surf.first_u_parameter().map_err(|e| e.to_string())?),
        clamp_param(surf.last_u_parameter().map_err(|e| e.to_string())?),
        clamp_param(surf.first_v_parameter().map_err(|e| e.to_string())?),
        clamp_param(surf.last_v_parameter().map_err(|e| e.to_string())?),
    ])
}

fn coarse_uv_seed(
    surf: &BRepAdaptorSurface,
    [u0, u1, v0, v1]: [f64; 4],
    target: [f64; 3],
) -> (f64, f64) {
    let (mut best_u, mut best_v, mut best_d2) = (0.5 * (u0 + u1), 0.5 * (v0 + v1), f64::INFINITY);
    for iu in 0..=PROJ_GRID {
        let u = u0 + (u1 - u0) * (iu as f64 / PROJ_GRID as f64);
        for iv in 0..=PROJ_GRID {
            let v = v0 + (v1 - v0) * (iv as f64 / PROJ_GRID as f64);
            if let Ok(p) = surf.value(u, v) {
                let d2 = dist2([p.x(), p.y(), p.z()], target);
                if d2 < best_d2 {
                    (best_d2, best_u, best_v) = (d2, u, v);
                }
            }
        }
    }
    (best_u, best_v)
}

fn refine_uv(
    surf: &BRepAdaptorSurface,
    (mut u, mut v): (f64, f64),
    [u0, u1, v0, v1]: [f64; 4],
    target: [f64; 3],
) -> (f64, f64) {
    for _ in 0..10 {
        let Some((du, dv)) = gauss_newton_uv_step(surf, (u, v), target) else {
            break;
        };
        u = (u + du).clamp(u0, u1);
        v = (v + dv).clamp(v0, v1);
        if du * du + dv * dv < crate::tolerances::SQUARED_LENGTH_TOL {
            break;
        }
    }
    (u, v)
}

fn gauss_newton_uv_step(
    surf: &BRepAdaptorSurface,
    (u, v): (f64, f64),
    target: [f64; 3],
) -> Option<(f64, f64)> {
    let d1 = surf.d1(u, v).ok()?;
    let r = sub3([d1.point.x(), d1.point.y(), d1.point.z()], target);
    if dot3(r, r) < crate::tolerances::SQUARED_LENGTH_TOL {
        return None;
    }
    let du = [d1.d1u.x(), d1.d1u.y(), d1.d1u.z()];
    let dv = [d1.d1v.x(), d1.d1v.y(), d1.d1v.z()];
    solve_2x2_normal_equations(du, dv, r)
}

fn solve_2x2_normal_equations(du: [f64; 3], dv: [f64; 3], r: [f64; 3]) -> Option<(f64, f64)> {
    let (a11, a12, a22) = (dot3(du, du), dot3(du, dv), dot3(dv, dv));
    let det = a11 * a22 - a12 * a12;
    if det.abs() < crate::tolerances::SQUARED_LENGTH_TOL {
        return None;
    }
    let (b1, b2) = (-dot3(du, r), -dot3(dv, r));
    Some(((b1 * a22 - b2 * a12) / det, (a11 * b2 - a12 * b1) / det))
}

fn clamp_param(v: f64) -> f64 {
    if !v.is_finite() {
        0.0
    } else {
        v.clamp(-PARAM_CLAMP, PARAM_CLAMP)
    }
}

use crate::vec3::dot as dot3;

use crate::vec3::sub as sub3;

use crate::vec3::cross as cross3;

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    dot3(d, d)
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    dist2(a, b).sqrt()
}
