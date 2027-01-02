// SPDX-License-Identifier: GPL-2.0-only
//! Analytic and Bezier B-rep surface fitting for Part Surface Fit Mesh Face (#3918).
use crate::feature::fit_mesh_face::FitMeshFaceType;
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Axis3, Direction3, Point3};

#[path = "fit_mesh_face_round.rs"]
mod round;

const MIN_SPAN: f64 = 1.0e-5;

/// Extracted mesh facet vertices, area-weighted centroid, outward normal, and area.
pub(super) struct FacetGeometry {
    pub(super) vertices: Vec<[f64; 3]>,
    pub(super) centroid: [f64; 3],
    pub(super) normal: [f64; 3],
    pub(super) area: f64,
}

impl FacetGeometry {
    pub(super) fn from_vertices(vertices: Vec<[f64; 3]>) -> Result<Self, String> {
        let cross_sum = fan_cross_sum(&vertices);
        let mag = len3(cross_sum);
        if mag <= crate::tolerances::SINGULARITY_TOL {
            return Err("fit mesh face: degenerate zero-area mesh facet".into());
        }
        let normal = [cross_sum[0] / mag, cross_sum[1] / mag, cross_sum[2] / mag];
        let centroid = mean_vertex(&vertices);
        Ok(Self {
            vertices,
            centroid,
            normal,
            area: 0.5 * mag,
        })
    }
}

fn fan_cross_sum(vertices: &[[f64; 3]]) -> [f64; 3] {
    let p0 = vertices[0];
    vertices[1..].windows(2).fold([0.0; 3], |acc, pair| {
        let c = cross(sub3(pair[0], p0), sub3(pair[1], p0));
        [acc[0] + c[0], acc[1] + c[1], acc[2] + c[2]]
    })
}

fn mean_vertex(vertices: &[[f64; 3]]) -> [f64; 3] {
    let n = vertices.len() as f64;
    [0, 1, 2].map(|i| vertices.iter().map(|v| v[i]).sum::<f64>() / n)
}

struct LocalFrame {
    origin: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    n: [f64; 3],
    u_min: f64,
    u_max: f64,
    v_min: f64,
    v_max: f64,
    w_min: f64,
    w_max: f64,
}

impl LocalFrame {
    fn from_facets(facets: &[FacetGeometry]) -> Result<Self, String> {
        let (origin, n) = weighted_origin_and_normal(facets)?;
        let u = primary_tangent(&facets[0].vertices, n)?;
        let v = normalize(cross(n, u)).ok_or("fit mesh face: degenerate tangent frame")?;
        let ([u_min, u_max], [v_min, v_max], [w_min, w_max]) =
            project_facet_bounds(facets, origin, (u, v, n))?;
        Ok(Self {
            origin,
            u,
            v,
            n,
            u_min,
            u_max,
            v_min,
            v_max,
            w_min,
            w_max,
        })
    }

    fn point(&self, u: f64, v: f64, w: f64) -> [f64; 3] {
        [
            self.origin[0] + u * self.u[0] + v * self.v[0] + w * self.n[0],
            self.origin[1] + u * self.u[1] + v * self.v[1] + w * self.n[1],
            self.origin[2] + u * self.u[2] + v * self.v[2] + w * self.n[2],
        ]
    }
}

fn weighted_origin_and_normal(facets: &[FacetGeometry]) -> Result<([f64; 3], [f64; 3]), String> {
    let Some(first) = facets.first() else {
        return Err("fit mesh face: expected at least one selected facet".into());
    };
    let (area_sum, origin, n_sum) = accumulate_facet_moments(facets, first.normal);
    if area_sum <= crate::tolerances::SINGULARITY_TOL {
        return Err("fit mesh face: zero total area across selected facets".into());
    }
    let n = normalize(n_sum).ok_or("fit mesh face: degenerate facet normal sum")?;
    Ok((origin.map(|c| c / area_sum), n))
}

fn accumulate_facet_moments(
    facets: &[FacetGeometry],
    ref_n: [f64; 3],
) -> (f64, [f64; 3], [f64; 3]) {
    let (mut area_sum, mut origin, mut n_sum) = (0.0_f64, [0.0_f64; 3], [0.0_f64; 3]);
    for f in facets {
        let sign = if dot3(f.normal, ref_n) < 0.0 {
            -1.0
        } else {
            1.0
        };
        area_sum += f.area;
        for axis in 0..3 {
            origin[axis] += f.centroid[axis] * f.area;
            n_sum[axis] += sign * f.normal[axis] * f.area;
        }
    }
    (area_sum, origin, n_sum)
}

type FrameBounds = ([f64; 2], [f64; 2], [f64; 2]);

fn project_facet_bounds(
    facets: &[FacetGeometry],
    origin: [f64; 3],
    (u, v, n): ([f64; 3], [f64; 3], [f64; 3]),
) -> Result<FrameBounds, String> {
    let mut u_b = [f64::INFINITY, f64::NEG_INFINITY];
    let mut v_b = [f64::INFINITY, f64::NEG_INFINITY];
    let mut w_b = [f64::INFINITY, f64::NEG_INFINITY];
    for pt in facets.iter().flat_map(|f| &f.vertices) {
        let rel = sub3(*pt, origin);
        update_range(&mut u_b, dot3(rel, u));
        update_range(&mut v_b, dot3(rel, v));
        update_range(&mut w_b, dot3(rel, n));
    }
    if (u_b[1] - u_b[0]) <= MIN_SPAN || (v_b[1] - v_b[0]) <= MIN_SPAN {
        return Err("fit mesh face: degenerate zero-span facet domain".into());
    }
    Ok((u_b, v_b, w_b))
}

fn update_range(bounds: &mut [f64; 2], val: f64) {
    bounds[0] = bounds[0].min(val);
    bounds[1] = bounds[1].max(val);
}

/// Build a surface shell of one face that is at most `tolerance_cm` away from the facets.
pub(super) fn build_fitted_surface_shell(
    facets: &[FacetGeometry],
    face_type: FitMeshFaceType,
    tolerance_cm: f64,
) -> Result<Shape, String> {
    let fitted = match face_type {
        FitMeshFaceType::Automatic => simplest_fit(facets, tolerance_cm)?,
        explicit => fit(facets, explicit)?,
    };
    if fitted.deviation > tolerance_cm {
        return Err(format!(
            "fit mesh face {face_type}: deviation {:.6} cm, expected at most {tolerance_cm} cm",
            fitted.deviation
        ));
    }
    wrap_face_as_shell(fitted.face)
}

/// A face, and the largest distance from a facet vertex to its surface.
pub(super) struct FittedFace {
    pub(super) face: Shape,
    pub(super) deviation: f64,
}

/// The first type in the order of its number of parameters that is in the tolerance.
fn simplest_fit(facets: &[FacetGeometry], tolerance_cm: f64) -> Result<FittedFace, String> {
    let types = [
        FitMeshFaceType::Plane,
        FitMeshFaceType::Cylinder,
        FitMeshFaceType::Cone,
        FitMeshFaceType::Sphere,
    ];
    let mut fits = types.iter().filter_map(|kind| fit(facets, *kind).ok());
    fits.find(|fitted| fitted.deviation <= tolerance_cm)
        .ok_or_else(|| {
            format!(
                "fit mesh face Automatic: expected facets of a plane, cylinder, cone, or sphere in {tolerance_cm} cm"
            )
        })
}

fn fit(facets: &[FacetGeometry], face_type: FitMeshFaceType) -> Result<FittedFace, String> {
    match face_type {
        FitMeshFaceType::Plane => fit_plane(facets),
        FitMeshFaceType::Cylinder => round::fit_cylinder(facets),
        FitMeshFaceType::Cone => round::fit_cone(facets),
        FitMeshFaceType::Sphere => round::fit_sphere(facets),
        // No solver exists for these types, and a surface with an assumed size is not a fit.
        FitMeshFaceType::Automatic | FitMeshFaceType::Torus | FitMeshFaceType::Freeform => {
            Err(format!(
                "fit mesh face {face_type}: expected Automatic, Plane, Cylinder, Cone, or Sphere"
            ))
        }
    }
}

fn fit_plane(facets: &[FacetGeometry]) -> Result<FittedFace, String> {
    let frame = LocalFrame::from_facets(facets)?;
    Ok(FittedFace {
        face: build_planar_rect(&frame)?,
        deviation: frame.w_max.max(-frame.w_min),
    })
}

fn build_planar_rect(frame: &LocalFrame) -> Result<Shape, String> {
    let corners = [
        frame.point(frame.u_min, frame.v_min, 0.0),
        frame.point(frame.u_max, frame.v_min, 0.0),
        frame.point(frame.u_max, frame.v_max, 0.0),
        frame.point(frame.u_min, frame.v_max, 0.0),
    ];
    crate::kernel::boundary_patch::build_planar_face_from_points(&corners)
}

pub(super) fn make_axis3(
    origin: [f64; 3],
    z_dir: [f64; 3],
    x_dir: [f64; 3],
) -> Result<Axis3, String> {
    Axis3::new(
        Point3::new(origin[0], origin[1], origin[2]),
        Direction3::new(z_dir[0], z_dir[1], z_dir[2]).map_err(|e| e.to_string())?,
        Direction3::new(x_dir[0], x_dir[1], x_dir[2]).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

fn wrap_face_as_shell(face: Shape) -> Result<Shape, String> {
    crate::kernel::boundary_patch::wrap_face_as_shell(face)
}

pub(super) fn primary_tangent(verts: &[[f64; 3]], normal: [f64; 3]) -> Result<[f64; 3], String> {
    let mut best: Option<([f64; 3], f64)> = None;
    for i in 0..verts.len() {
        let edge = sub3(verts[(i + 1) % verts.len()], verts[i]);
        let proj = sub3(edge, scale3(normal, dot3(edge, normal)));
        let l = len3(proj);
        if l > crate::tolerances::DIRECTION_TOL && best.is_none_or(|(_, bl)| l > bl) {
            best = Some(([proj[0] / l, proj[1] / l, proj[2] / l], l));
        }
    }
    if let Some((u, _)) = best {
        return Ok(u);
    }
    let fallback = if normal[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    normalize(cross(normal, fallback)).ok_or_else(|| "fit mesh face: degenerate frame".into())
}

use crate::vec3::sub as sub3;

use crate::vec3::scale as scale3;

use crate::vec3::dot as dot3;

use crate::vec3::cross;

use crate::vec3::norm as len3;

pub(super) fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let l = len3(v);
    (l > crate::tolerances::SINGULARITY_TOL).then_some([v[0] / l, v[1] / l, v[2] / l])
}
