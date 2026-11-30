// SPDX-License-Identifier: GPL-2.0-only
//! Analytic and Bezier B-rep surface fitting for Part Surface Fit Mesh Face (#3918).
use martensite_tkbrep::topods::{Builder, Shape, Shell};
use martensite_tkernel::{ncollection::Array2, standard::Handle};
use martensite_tkg3d::geom::{GeomBezierSurface, GeomSurface};
use martensite_tkmath::gp::{Axis3, Cone3, Cylinder3, Direction3, Point3, Sphere3, Torus3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon};
use oblikovati_model::feature::fit_mesh_face::FitMeshFaceType;

const MIN_SPAN: f64 = 1.0e-5;
const DEGEN_TOL: f64 = 1.0e-6;

/// Extracted mesh facet vertices, area-weighted centroid, outward normal, and area.
pub(super) struct FacetGeometry {
    pub(super) vertices: Vec<[f64; 3]>,
    pub(super) centroid: [f64; 3],
    pub(super) normal: [f64; 3],
    pub(super) area: f64,
}

impl FacetGeometry {
    pub(super) fn from_vertices(vertices: Vec<[f64; 3]>) -> Result<Self, String> {
        let p0 = vertices[0];
        let mut cross_sum = [0.0_f64; 3];
        for pair in vertices[1..].windows(2) {
            let c = cross(sub3(pair[0], p0), sub3(pair[1], p0));
            cross_sum[0] += c[0];
            cross_sum[1] += c[1];
            cross_sum[2] += c[2];
        }
        let mag = len3(cross_sum);
        if mag <= 1.0e-12 {
            return Err("fit mesh face: degenerate zero-area mesh facet".into());
        }
        let normal = [cross_sum[0] / mag, cross_sum[1] / mag, cross_sum[2] / mag];
        let n = vertices.len() as f64;
        let centroid = [
            vertices.iter().map(|v| v[0]).sum::<f64>() / n,
            vertices.iter().map(|v| v[1]).sum::<f64>() / n,
            vertices.iter().map(|v| v[2]).sum::<f64>() / n,
        ];
        Ok(Self {
            vertices,
            centroid,
            normal,
            area: 0.5 * mag,
        })
    }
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
        if facets.is_empty() {
            return Err("fit mesh face: expected at least one selected facet".into());
        }
        let mut area_sum = 0.0_f64;
        let mut origin = [0.0_f64; 3];
        let mut n_sum = [0.0_f64; 3];
        let ref_n = facets[0].normal;
        for facet in facets {
            area_sum += facet.area;
            let sign = if dot3(facet.normal, ref_n) < 0.0 {
                -1.0
            } else {
                1.0
            };
            for axis in 0..3 {
                origin[axis] += facet.centroid[axis] * facet.area;
                n_sum[axis] += sign * facet.normal[axis] * facet.area;
            }
        }
        if area_sum <= 1.0e-12 {
            return Err("fit mesh face: zero total area across selected facets".into());
        }
        origin = [
            origin[0] / area_sum,
            origin[1] / area_sum,
            origin[2] / area_sum,
        ];
        let n = normalize(n_sum).ok_or("fit mesh face: degenerate facet normal sum")?;
        let u = primary_tangent(&facets[0].vertices, n)?;
        let v = normalize(cross(n, u)).ok_or("fit mesh face: degenerate tangent frame")?;

        let (mut u_min, mut u_max) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut v_min, mut v_max) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut w_min, mut w_max) = (f64::INFINITY, f64::NEG_INFINITY);
        for facet in facets {
            for &pt in &facet.vertices {
                let rel = sub3(pt, origin);
                let pu = dot3(rel, u);
                let pv = dot3(rel, v);
                let pw = dot3(rel, n);
                u_min = u_min.min(pu);
                u_max = u_max.max(pu);
                v_min = v_min.min(pv);
                v_max = v_max.max(pv);
                w_min = w_min.min(pw);
                w_max = w_max.max(pw);
            }
        }
        if (u_max - u_min) <= MIN_SPAN || (v_max - v_min) <= MIN_SPAN {
            return Err("fit mesh face: degenerate zero-span facet domain".into());
        }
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

    fn center_uv(&self) -> (f64, f64) {
        (
            0.5 * (self.u_min + self.u_max),
            0.5 * (self.v_min + self.v_max),
        )
    }

    fn span_u(&self) -> f64 {
        (self.u_max - self.u_min).max(MIN_SPAN)
    }

    fn span_v(&self) -> f64 {
        (self.v_max - self.v_min).max(MIN_SPAN)
    }
}

/// Build a single-face B-rep shell matching the requested analytic or freeform surface type.
pub(super) fn build_fitted_surface_shell(
    facets: &[FacetGeometry],
    face_type: FitMeshFaceType,
    tolerance_cm: f64,
) -> Result<Shape, String> {
    let frame = LocalFrame::from_facets(facets)?;
    let resolved = match face_type {
        FitMeshFaceType::Automatic => {
            if (frame.w_max - frame.w_min) <= tolerance_cm.max(1.0e-4) {
                FitMeshFaceType::Plane
            } else {
                FitMeshFaceType::Freeform
            }
        }
        explicit => explicit,
    };
    let face = match resolved {
        FitMeshFaceType::Automatic | FitMeshFaceType::Plane => build_planar_rect(&frame)?,
        FitMeshFaceType::Cylinder => build_cylindrical_patch(&frame)?,
        FitMeshFaceType::Cone => build_conical_patch(&frame)?,
        FitMeshFaceType::Sphere => build_spherical_patch(&frame)?,
        FitMeshFaceType::Torus => build_toroidal_patch(&frame)?,
        FitMeshFaceType::Freeform => build_freeform_bezier_patch(&frame, facets)?,
    };
    wrap_face_as_shell(face)
}

fn build_planar_rect(frame: &LocalFrame) -> Result<Shape, String> {
    let corners = [
        frame.point(frame.u_min, frame.v_min, 0.0),
        frame.point(frame.u_max, frame.v_min, 0.0),
        frame.point(frame.u_max, frame.v_max, 0.0),
        frame.point(frame.u_min, frame.v_max, 0.0),
    ];
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for [x, y, z] in corners {
        poly.add_point(Point3::new(x, y, z))
            .map_err(|e| e.to_string())?;
    }
    poly.close().map_err(|e| e.to_string())?;
    let wire = poly.wire().map_err(|e| e.to_string())?;
    let face = BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|e| e.to_string())?
        .face()
        .map_err(|e| e.to_string())?;
    Ok(face.into_shape())
}

fn build_cylindrical_patch(frame: &LocalFrame) -> Result<Shape, String> {
    let (uc, vc) = frame.center_uv();
    let radius = frame.span_u().max(0.5) * 1.6;
    let center = frame.point(uc, vc, -radius);
    let axes = make_axis3(center, frame.v, frame.n)?;
    let cyl = Cylinder3::new(axes, radius).map_err(|e| e.to_string())?;
    let half_angle = (0.5 * frame.span_u() / radius).clamp(0.1, 1.2);
    let half_h = 0.5 * frame.span_v();
    let face = BRepBuilderAPIMakeFace::from_cylinder_bounds(
        cyl,
        (-half_angle, half_angle, -half_h, half_h),
    )
    .map_err(|e| e.to_string())?
    .face()
    .map_err(|e| e.to_string())?;
    Ok(face.into_shape())
}

fn build_conical_patch(frame: &LocalFrame) -> Result<Shape, String> {
    let (uc, vc) = frame.center_uv();
    let radius = frame.span_u().max(0.5) * 1.6;
    let semi_angle = 0.2_f64;
    let center = frame.point(uc, vc, -radius);
    let axes = make_axis3(center, frame.v, frame.n)?;
    let cone = Cone3::new(axes, semi_angle, radius).map_err(|e| e.to_string())?;
    let half_angle = (0.5 * frame.span_u() / radius).clamp(0.1, 1.1);
    let half_h = (0.5 * frame.span_v()).min(radius * 0.45 / semi_angle.sin());
    let face =
        BRepBuilderAPIMakeFace::from_cone_bounds(cone, (-half_angle, half_angle, -half_h, half_h))
            .map_err(|e| e.to_string())?
            .face()
            .map_err(|e| e.to_string())?;
    Ok(face.into_shape())
}

fn build_spherical_patch(frame: &LocalFrame) -> Result<Shape, String> {
    let (uc, vc) = frame.center_uv();
    let span = frame.span_u().max(frame.span_v()).max(0.5);
    let radius = span * 1.8;
    let center = frame.point(uc, vc, -radius);
    let axes = make_axis3(center, frame.v, frame.n)?;
    let sphere = Sphere3::new(axes, radius).map_err(|e| e.to_string())?;
    let du = (0.5 * frame.span_u() / radius).clamp(0.1, 1.1);
    let dv = (0.5 * frame.span_v() / radius).clamp(0.1, 1.0);
    let face = BRepBuilderAPIMakeFace::from_sphere_bounds(sphere, (-du, du, -dv, dv))
        .map_err(|e| e.to_string())?
        .face()
        .map_err(|e| e.to_string())?;
    Ok(face.into_shape())
}

fn build_toroidal_patch(frame: &LocalFrame) -> Result<Shape, String> {
    let (uc, vc) = frame.center_uv();
    let span = frame.span_u().max(frame.span_v()).max(0.5);
    let major_r = span * 2.2;
    let minor_r = span * 0.7;
    let center = frame.point(uc, vc, -(major_r + minor_r));
    let axes = make_axis3(center, frame.v, frame.n)?;
    let torus = Torus3::new(axes, major_r, minor_r).map_err(|e| e.to_string())?;
    let du = (0.5 * frame.span_u() / (major_r + minor_r)).clamp(0.1, 1.0);
    let dv = (0.5 * frame.span_v() / minor_r).clamp(0.1, 1.0);
    let face = BRepBuilderAPIMakeFace::from_torus_bounds(torus, (-du, du, -dv, dv))
        .map_err(|e| e.to_string())?
        .face()
        .map_err(|e| e.to_string())?;
    Ok(face.into_shape())
}

fn build_freeform_bezier_patch(
    frame: &LocalFrame,
    facets: &[FacetGeometry],
) -> Result<Shape, String> {
    let mean_w = facets
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|p| dot3(sub3(*p, frame.origin), frame.n))
        .sum::<f64>()
        / facets
            .iter()
            .map(|f| f.vertices.len())
            .sum::<usize>()
            .max(1) as f64;
    let mut poles = [Point3::default(); 9];
    for row in 0..3 {
        let su = row as f64 / 2.0;
        let u = frame.u_min + su * (frame.u_max - frame.u_min);
        for col in 0..3 {
            let sv = col as f64 / 2.0;
            let v = frame.v_min + sv * (frame.v_max - frame.v_min);
            let [x, y, z] = frame.point(u, v, mean_w);
            poles[row * 3 + col] = Point3::new(x, y, z);
        }
    }
    let grid = Array2::from_buffer(&mut poles, 3, 3).map_err(|e| format!("{e:?}"))?;
    let bezier = GeomBezierSurface::new(&grid).map_err(|e| e.to_string())?;
    let surface: Handle<dyn GeomSurface> = Handle::new(bezier).into_upcast();
    let face =
        BRepBuilderAPIMakeFace::from_surface_bounds(&surface, (0.0, 1.0, 0.0, 1.0), DEGEN_TOL)
            .map_err(|e| e.to_string())?
            .face()
            .map_err(|e| e.to_string())?;
    Ok(face.into_shape())
}

fn make_axis3(origin: [f64; 3], z_dir: [f64; 3], x_dir: [f64; 3]) -> Result<Axis3, String> {
    Axis3::new(
        Point3::new(origin[0], origin[1], origin[2]),
        Direction3::new(z_dir[0], z_dir[1], z_dir[2]).map_err(|e| e.to_string())?,
        Direction3::new(x_dir[0], x_dir[1], x_dir[2]).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

fn wrap_face_as_shell(face: Shape) -> Result<Shape, String> {
    let mut shell = Shell::default();
    let builder = Builder;
    builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    builder.add(&mut shape, &face).map_err(|e| e.to_string())?;
    Ok(shape)
}

fn primary_tangent(verts: &[[f64; 3]], normal: [f64; 3]) -> Result<[f64; 3], String> {
    let mut best: Option<([f64; 3], f64)> = None;
    for i in 0..verts.len() {
        let edge = sub3(verts[(i + 1) % verts.len()], verts[i]);
        let proj = sub3(edge, scale3(normal, dot3(edge, normal)));
        let l = len3(proj);
        if l > 1.0e-9 && best.is_none_or(|(_, bl)| l > bl) {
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

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn len3(v: [f64; 3]) -> f64 {
    dot3(v, v).sqrt()
}

fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let l = len3(v);
    (l > 1.0e-12).then_some([v[0] / l, v[1] / l, v[2] / l])
}
