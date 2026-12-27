// SPDX-License-Identifier: GPL-2.0-only
//! Exact analytic B-rep topology queries for Work Plane creation and picking (#3918).

use super::*;
use crate::{
    feature::work_axis::WorkAxisLine,
    identity::ReferenceEnvelope,
    sketch::{SketchPlane, SketchPlaneOptions},
};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods,
};
use martensite_tkg3d::adaptor3d::{Adaptor3dCurve, Adaptor3dSurface};
use martensite_tkmath::geom_abs::{CurveType, SurfaceType};

/// One named B-rep vertex hit along a viewport picking ray.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedKeyedVertexHit {
    pub key: Vec<u8>,
    pub point: [f64; 3],
    pub distance: f64,
    pub reach: f64,
}

impl NamedSolid {
    /// Query named vertices (kind 3) near a forward view ray in deterministic distance order.
    pub fn named_vertex_hits_on_ray(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        [origin, direction]: [[f64; 3]; 2],
        tolerance: f64,
    ) -> Result<Vec<NamedKeyedVertexHit>, String> {
        let dir = validate_vertex_ray(direction, tolerance)?;
        let mut hits = Vec::new();
        for key in self.subentity_reference_keys(history, document)? {
            if let Some(hit) =
                self.vertex_hit_on_ray(history, document, key, (origin, dir, tolerance))?
            {
                hits.push(hit);
            }
        }
        hits.sort_by(compare_vertex_hits);
        Ok(hits)
    }

    fn vertex_hit_on_ray(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: Vec<u8>,
        ray: ([f64; 3], [f64; 3], f64),
    ) -> Result<Option<NamedKeyedVertexHit>, String> {
        let kind = ReferenceEnvelope::decode(&key)
            .map_err(|c| c.to_string())?
            .kind;
        if kind != 3 {
            return Ok(None);
        }
        let point = self.subentity_point(history, document, &key)?;
        Ok(score_vertex_hit(key, point, ray))
    }

    /// Resolve a named B-rep vertex (kind 3) to its exact 3D model coordinates.
    pub fn resolve_topology_point(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<[f64; 3], String> {
        let envelope = ReferenceEnvelope::decode(key).map_err(|cause| cause.to_string())?;
        if envelope.kind != 3 {
            return Err(format!(
                "vertex reference kind {}: expected vertex kind 3",
                envelope.kind
            ));
        }
        self.subentity_point(history, document, key)
    }

    /// Resolve a named straight B-rep edge (kind 2) to an analytic axis line.
    pub fn resolve_straight_edge(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<WorkAxisLine, String> {
        let shape = self.native_edge(history, document, key)?;
        let edge = topods::edge(shape).map_err(|cause| cause.to_string())?;
        let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
        let kind = curve.get_type().map_err(|cause| cause.to_string())?;
        if kind != CurveType::Line {
            return Err(format!(
                "edge curve {kind:?}: expected a straight line edge"
            ));
        }
        straight_edge_line(&curve)
    }

    /// Resolve a toroidal face to its analytic midplane.
    pub fn resolve_torus_midplane(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        key: &[u8],
    ) -> Result<SketchPlane, String> {
        let face_shape = self.native_face(history, document, key)?;
        let native = topods::face(face_shape).map_err(|cause| cause.to_string())?;
        let adaptor =
            BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())?;
        let kind = adaptor.get_type().map_err(|cause| cause.to_string())?;
        if kind != SurfaceType::Torus {
            return Err(format!("face surface {kind:?}: expected a torus surface"));
        }
        let torus = adaptor.torus().map_err(|cause| cause.to_string())?;
        let center = *torus.position().location().coordinates();
        let axis = *torus.position().direction().coordinates();
        SketchPlane::from_origin_normal(center, axis, SketchPlaneOptions::default())
            .map_err(|cause| cause.to_string())
    }

    /// Resolve an analytic plane tangent to a curved face and passing through `point`.
    pub fn resolve_tangent_plane_through_point(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
        point: [f64; 3],
    ) -> Result<SketchPlane, String> {
        let adaptor = self.face_surface_adaptor(history, document, face_key)?;
        tangent_surface_through_point(&adaptor, point)
    }

    /// Resolve an analytic plane tangent to a curved face and containing `line`.
    pub fn resolve_tangent_plane_through_line(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
        line: WorkAxisLine,
    ) -> Result<SketchPlane, String> {
        let adaptor = self.face_surface_adaptor(history, document, face_key)?;
        tangent_surface_through_line(&adaptor, line)
    }

    /// Resolve an analytic plane tangent to a curved face and parallel to `plane`.
    pub fn resolve_tangent_plane_parallel(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
        plane: SketchPlane,
    ) -> Result<SketchPlane, String> {
        let adaptor = self.face_surface_adaptor(history, document, face_key)?;
        let origin = tangent_parallel_origin(&adaptor, plane.normal())?;
        let mut recipe = plane.recipe();
        recipe.origin = origin;
        SketchPlane::from_recipe(recipe, plane.options()).map_err(|cause| cause.to_string())
    }

    fn face_surface_adaptor(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
    ) -> Result<BRepAdaptorSurface, String> {
        let face_shape = self.native_face(history, document, face_key)?;
        let native = topods::face(face_shape).map_err(|cause| cause.to_string())?;
        BRepAdaptorSurface::with_face(&native, false).map_err(|cause| cause.to_string())
    }
}

fn validate_vertex_ray(direction: [f64; 3], tolerance: f64) -> Result<[f64; 3], String> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(format!(
            "vertex pick tolerance {tolerance}: expected a finite positive length"
        ));
    }
    normalize3(direction)
        .ok_or_else(|| format!("vertex ray direction {direction:?}: expected nonzero vector"))
}

fn compare_vertex_hits(a: &NamedKeyedVertexHit, b: &NamedKeyedVertexHit) -> std::cmp::Ordering {
    a.distance
        .total_cmp(&b.distance)
        .then(a.reach.total_cmp(&b.reach))
        .then(a.key.cmp(&b.key))
}

fn straight_edge_line(curve: &BRepAdaptorCurve) -> Result<WorkAxisLine, String> {
    let first = curve.first_parameter().map_err(|c| c.to_string())?;
    let last = curve.last_parameter().map_err(|c| c.to_string())?;
    let p0 = curve.value(first).map_err(|c| c.to_string())?;
    let p1 = curve.value(last).map_err(|c| c.to_string())?;
    WorkAxisLine::through_points([p0.x(), p0.y(), p0.z()], [p1.x(), p1.y(), p1.z()])
        .map_err(|c| c.to_string())
}

fn score_vertex_hit(
    key: Vec<u8>,
    point: [f64; 3],
    (origin, dir, tolerance): ([f64; 3], [f64; 3], f64),
) -> Option<NamedKeyedVertexHit> {
    let reach = dot3(sub3(point, origin), dir);
    if !reach.is_finite() || reach < 0.0 {
        return None;
    }
    let distance = len3(sub3(point, add3(origin, scale3(dir, reach))));
    (distance.is_finite() && distance <= tolerance).then_some(NamedKeyedVertexHit {
        key,
        point,
        distance,
        reach,
    })
}

fn tangent_surface_through_point(
    adaptor: &BRepAdaptorSurface,
    point: [f64; 3],
) -> Result<SketchPlane, String> {
    match adaptor.get_type().map_err(|c| c.to_string())? {
        SurfaceType::Cylinder => tangent_cylinder_adaptor_point(adaptor, point),
        SurfaceType::Sphere => {
            let s = adaptor.sphere().map_err(|e| e.to_string())?;
            tangent_sphere_point(*s.location().coordinates(), s.radius(), point)
        }
        SurfaceType::Torus => tangent_torus_adaptor_point(adaptor, point),
        other => Err(format!(
            "tangent surface {other:?}: expected a cylindrical, spherical, or toroidal face"
        )),
    }
}

fn tangent_cylinder_adaptor_point(
    adaptor: &BRepAdaptorSurface,
    point: [f64; 3],
) -> Result<SketchPlane, String> {
    let c = adaptor.cylinder().map_err(|e| e.to_string())?;
    tangent_cylinder_point(
        *c.position().location().coordinates(),
        *c.position().direction().coordinates(),
        c.radius(),
        point,
    )
}

fn tangent_torus_adaptor_point(
    adaptor: &BRepAdaptorSurface,
    point: [f64; 3],
) -> Result<SketchPlane, String> {
    let t = adaptor.torus().map_err(|e| e.to_string())?;
    tangent_torus_point(
        *t.position().location().coordinates(),
        *t.position().direction().coordinates(),
        t.major_radius(),
        t.minor_radius(),
        point,
    )
}

fn tangent_surface_through_line(
    adaptor: &BRepAdaptorSurface,
    line: WorkAxisLine,
) -> Result<SketchPlane, String> {
    match adaptor.get_type().map_err(|c| c.to_string())? {
        SurfaceType::Cylinder => tangent_cylinder_line(adaptor, line),
        SurfaceType::Sphere => tangent_sphere_line(adaptor, line),
        other => Err(format!(
            "tangent surface {other:?}: expected a cylindrical or spherical face"
        )),
    }
}

fn tangent_cylinder_line(
    adaptor: &BRepAdaptorSurface,
    line: WorkAxisLine,
) -> Result<SketchPlane, String> {
    let cyl = adaptor.cylinder().map_err(|c| c.to_string())?;
    let axis_dir = *cyl.position().direction().coordinates();
    if dot3(axis_dir, line.direction()).abs() < 1.0 - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("tangent through edge: expected edge parallel to cylinder axis".into());
    }
    tangent_cylinder_point(
        *cyl.position().location().coordinates(),
        axis_dir,
        cyl.radius(),
        line.origin(),
    )
}

fn tangent_sphere_line(
    adaptor: &BRepAdaptorSurface,
    line: WorkAxisLine,
) -> Result<SketchPlane, String> {
    let sphere = adaptor.sphere().map_err(|c| c.to_string())?;
    let center = *sphere.location().coordinates();
    let along = dot3(sub3(center, line.origin()), line.direction());
    let closest = add3(line.origin(), scale3(line.direction(), along));
    tangent_sphere_point(center, sphere.radius(), closest)
}

fn tangent_parallel_origin(
    adaptor: &BRepAdaptorSurface,
    normal: [f64; 3],
) -> Result<[f64; 3], String> {
    match adaptor.get_type().map_err(|c| c.to_string())? {
        SurfaceType::Cylinder => tangent_parallel_cylinder(adaptor, normal),
        SurfaceType::Sphere => {
            let s = adaptor.sphere().map_err(|c| c.to_string())?;
            Ok(add3(
                *s.location().coordinates(),
                scale3(normal, s.radius()),
            ))
        }
        SurfaceType::Torus => tangent_parallel_torus(adaptor, normal),
        other => Err(format!(
            "tangent surface {other:?}: expected a cylindrical, spherical, or toroidal face"
        )),
    }
}

fn tangent_parallel_cylinder(
    adaptor: &BRepAdaptorSurface,
    normal: [f64; 3],
) -> Result<[f64; 3], String> {
    let cyl = adaptor.cylinder().map_err(|c| c.to_string())?;
    let axis = *cyl.position().direction().coordinates();
    if dot3(normal, axis).abs() > crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(
            "tangent parallel plane: expected reference plane parallel to cylinder axis".into(),
        );
    }
    Ok(add3(
        *cyl.position().location().coordinates(),
        scale3(normal, cyl.radius()),
    ))
}

fn tangent_parallel_torus(
    adaptor: &BRepAdaptorSurface,
    normal: [f64; 3],
) -> Result<[f64; 3], String> {
    let torus = adaptor.torus().map_err(|c| c.to_string())?;
    let center = *torus.position().location().coordinates();
    let axis = *torus.position().direction().coordinates();
    if dot3(normal, axis).abs() >= 1.0 - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Ok(add3(center, scale3(normal, torus.minor_radius())));
    }
    let radial = normalize3(sub3(normal, scale3(axis, dot3(normal, axis))))
        .ok_or("torus tangent parallel: degenerate normal")?;
    let major = add3(center, scale3(radial, torus.major_radius()));
    Ok(add3(major, scale3(normal, torus.minor_radius())))
}

fn tangent_cylinder_point(
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    radius: f64,
    point: [f64; 3],
) -> Result<SketchPlane, String> {
    let rel = sub3(point, axis_origin);
    let radial = sub3(rel, scale3(axis_dir, dot3(rel, axis_dir)));
    let dist = len3(radial);
    if dist < radius - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("tangent through point: point lies inside cylinder".into());
    }
    let u_r = normalize3(radial).ok_or("tangent through point: point lies on cylinder axis")?;
    let normal = cylinder_tangent_normal(axis_dir, u_r, radius, dist)?;
    SketchPlane::from_origin_normal(point, normal, SketchPlaneOptions::default())
        .map_err(|c| c.to_string())
}

fn cylinder_tangent_normal(
    axis_dir: [f64; 3],
    u_r: [f64; 3],
    radius: f64,
    dist: f64,
) -> Result<[f64; 3], String> {
    if (dist - radius).abs() <= crate::tolerances::COARSE_SOLVER_TOL {
        return Ok(u_r);
    }
    let cos_t = (radius / dist).clamp(-1.0, 1.0);
    let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
    let u_t = normalize3(cross3(axis_dir, u_r))
        .ok_or("tangent through point: degenerate radial frame")?;
    Ok(add3(scale3(u_r, cos_t), scale3(u_t, sin_t)))
}

fn tangent_sphere_point(
    center: [f64; 3],
    radius: f64,
    point: [f64; 3],
) -> Result<SketchPlane, String> {
    let radial = sub3(point, center);
    let dist = len3(radial);
    if dist < radius - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("tangent through point: point lies inside sphere".into());
    }
    let normal = normalize3(radial).ok_or("tangent through point: point is at sphere center")?;
    SketchPlane::from_origin_normal(point, normal, SketchPlaneOptions::default())
        .map_err(|cause| cause.to_string())
}

fn tangent_torus_point(
    center: [f64; 3],
    axis: [f64; 3],
    major: f64,
    minor: f64,
    point: [f64; 3],
) -> Result<SketchPlane, String> {
    let rel = sub3(point, center);
    let along = dot3(rel, axis);
    let radial = sub3(rel, scale3(axis, along));
    let r_unit = normalize3(radial).ok_or("tangent through point: point lies on torus axis")?;
    let tube_center = add3(center, scale3(r_unit, major));
    tangent_sphere_point(tube_center, minor, point)
}

use crate::vec3::dot as dot3;

use crate::vec3::sub as sub3;

use crate::vec3::add as add3;

use crate::vec3::scale as scale3;

use crate::vec3::cross as cross3;

use crate::vec3::norm as len3;

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let length = len3(v);
    (length.is_finite() && length > crate::tolerances::SINGULARITY_TOL)
        .then(|| scale3(v, 1.0 / length))
}
