// SPDX-License-Identifier: GPL-2.0-only
//! Analytic surface classification, wedge construction, and half-space cutters for topology-changing draft (#4232).
use martensite_tkbrep::brep::BRepTool;
use martensite_tkbrep::topexp::Explorer;
use martensite_tkbrep::topods::{self, Face, Shape};
use martensite_tkernel::message::ProgressRange;
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::geom::{GeomConicalSurface, GeomCylindricalSurface, GeomPlane, GeomSurface};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkmath::gp::{Axis1, Direction3, Plane3, Point3, Vector3};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakePrism, BRepPrimAPIMakeRevol};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon, BRepBuilderAPIMakeShape,
};
use std::f64::consts::PI;

pub(super) struct Frame {
    pub origin: [f64; 3],
    pub ex: [f64; 3],
    pub ey: [f64; 3],
    pub ez: [f64; 3],
}

impl Frame {
    pub(super) fn from_pull_and_plane(pull_dir: Direction3, neutral: &Plane3) -> Option<Self> {
        let ez = [pull_dir.x(), pull_dir.y(), pull_dir.z()];
        let pn = neutral.axis().direction();
        let dot = (pn.x() * ez[0] + pn.y() * ez[1] + pn.z() * ez[2]).abs();
        if dot < 1.0 - 1e-4 {
            return None;
        }
        let loc = neutral.location();
        let origin = [loc.x(), loc.y(), loc.z()];
        let ref_v = if ez[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let ex = normalize3(cross3(ez, ref_v))?;
        let ey = normalize3(cross3(ez, ex))?;
        Some(Self { origin, ex, ey, ez })
    }

    pub(super) fn to_local(&self, p: [f64; 3]) -> [f64; 3] {
        let d = [
            p[0] - self.origin[0],
            p[1] - self.origin[1],
            p[2] - self.origin[2],
        ];
        [dot3(d, self.ex), dot3(d, self.ey), dot3(d, self.ez)]
    }

    pub(super) fn to_world(&self, u: f64, v: f64, h: f64) -> Point3 {
        Point3::new(
            self.origin[0] + u * self.ex[0] + v * self.ey[0] + h * self.ez[0],
            self.origin[1] + u * self.ex[1] + v * self.ey[1] + h * self.ez[1],
            self.origin[2] + u * self.ex[2] + v * self.ey[2] + h * self.ez[2],
        )
    }

    pub(super) fn vec_to_world(&self, u: f64, v: f64, h: f64) -> Vector3 {
        Vector3::new(
            u * self.ex[0] + v * self.ey[0] + h * self.ez[0],
            u * self.ex[1] + v * self.ey[1] + h * self.ez[1],
            u * self.ex[2] + v * self.ey[2] + h * self.ez[2],
        )
    }
}

#[derive(Clone)]
pub(super) enum LateralGeom {
    Plane {
        n2d: [f64; 2],
        t2d: [f64; 2],
        d0: f64,
        tan_orig: f64,
        s_min: f64,
        s_max: f64,
    },
    Cone {
        center: [f64; 2],
        r0: f64,
        dr_dh: f64,
        outward_is_radial_out: bool,
        a_min: f64,
        a_max: f64,
    },
}

pub(super) struct AnalyzedFace {
    pub face: Face,
    pub geom: LateralGeom,
    pub h_far: f64,
    pub additive: bool,
}

#[derive(Clone)]
pub(super) enum ClipSurface {
    Plane {
        n2d: [f64; 2],
        d0: f64,
        tan_slope: f64,
    },
    Cone {
        center: [f64; 2],
        r0: f64,
        dr_dh: f64,
        outward_is_radial_out: bool,
    },
}

pub(super) fn analyze_face(
    body: &Shape,
    face: &Face,
    frame: &Frame,
    tan_draft: f64,
) -> Option<AnalyzedFace> {
    let ori = face_orientation_in_body(body, face)?;
    let (surf, loc) = BRepTool::surface_with_location(face).ok()?;
    let surf = surf
        .get()?
        .transformed(loc.transformation())
        .ok()?
        .into_cast::<dyn GeomSurface>();
    let verts = face_sample_points(face, frame);
    if verts.is_empty() {
        return None;
    }
    let mut h_min = f64::INFINITY;
    let mut h_max = f64::NEG_INFINITY;
    for p in &verts {
        h_min = h_min.min(p[2]);
        h_max = h_max.max(p[2]);
    }
    let h_far = if h_max <= 1e-3 && h_min < -1e-4 {
        h_min
    } else if h_min >= -1e-3 && h_max > 1e-4 {
        h_max
    } else {
        return None;
    };

    let geom = classify_lateral_surface(&surf, ori, &verts, frame)?;
    let tan_orig = match &geom {
        LateralGeom::Plane { tan_orig, .. } => *tan_orig,
        LateralGeom::Cone {
            dr_dh,
            outward_is_radial_out,
            r0,
            ..
        } => {
            let r_draft = if *outward_is_radial_out {
                r0 - h_far * tan_draft
            } else {
                r0 + h_far * tan_draft
            };
            if r_draft <= 1e-3 {
                return None;
            }
            if *outward_is_radial_out {
                -dr_dh
            } else {
                *dr_dh
            }
        }
    };
    let delta_out = -h_far * (tan_draft - tan_orig);
    if delta_out.abs() <= crate::tolerances::COARSE_SOLVER_TOL {
        return None;
    }
    Some(AnalyzedFace {
        face: face.clone(),
        geom,
        h_far,
        additive: delta_out > 0.0,
    })
}

pub(super) fn classify_lateral_surface(
    surf: &Handle<dyn GeomSurface>,
    ori: Orientation,
    verts: &[[f64; 3]],
    frame: &Frame,
) -> Option<LateralGeom> {
    let s = surf.get()?;
    if s.is_instance_name("Geom_Plane") {
        let pl = surf.downcast::<GeomPlane>().get()?.pln();
        let dir = pl.axis().direction();
        let mut n = [dir.x(), dir.y(), dir.z()];
        if ori == Orientation::Reversed {
            n = [-n[0], -n[1], -n[2]];
        }
        let nz = dot3(n, frame.ez);
        let horiz_len = (1.0 - nz * nz).max(0.0).sqrt();
        if horiz_len < 1e-3 {
            return None;
        }
        let n2d = [dot3(n, frame.ex) / horiz_len, dot3(n, frame.ey) / horiz_len];
        let t2d = [-n2d[1], n2d[0]];
        let loc = pl.location();
        let pl_rel = [
            loc.x() - frame.origin[0],
            loc.y() - frame.origin[1],
            loc.z() - frame.origin[2],
        ];
        let d0 = dot3(pl_rel, n) / horiz_len;
        let tan_orig = nz / horiz_len;
        let mut s_min = f64::INFINITY;
        let mut s_max = f64::NEG_INFINITY;
        for p in verts {
            let s_val = p[0] * t2d[0] + p[1] * t2d[1];
            s_min = s_min.min(s_val);
            s_max = s_max.max(s_val);
        }
        if s_max - s_min < crate::tolerances::COARSE_SOLVER_TOL {
            return None;
        }
        return Some(LateralGeom::Plane {
            n2d,
            t2d,
            d0,
            tan_orig,
            s_min,
            s_max,
        });
    }
    if s.is_instance_name("Geom_CylindricalSurface") || s.is_instance_name("Geom_ConicalSurface") {
        let (ax_loc, ax_dir, r0, dr_dh, direct) = if s.is_instance_name("Geom_CylindricalSurface") {
            let cyl = surf
                .downcast::<GeomCylindricalSurface>()
                .get()?
                .cylinder()
                .ok()?;
            let pos = cyl.position();
            (
                pos.location(),
                pos.direction(),
                cyl.radius(),
                0.0,
                pos.direct().ok()?,
            )
        } else {
            let cone = surf.downcast::<GeomConicalSurface>().get()?.cone().ok()?;
            let pos = cone.position();
            let dir = pos.direction();
            let dot_z = dir.x() * frame.ez[0] + dir.y() * frame.ez[1] + dir.z() * frame.ez[2];
            if dot_z.abs() < 1.0 - 1e-4 {
                return None;
            }
            let sign = if dot_z >= 0.0 { 1.0 } else { -1.0 };
            let loc = pos.location();
            let h_loc = frame.to_local([loc.x(), loc.y(), loc.z()])[2];
            let tan_semi = cone.semi_angle().tan();
            let r0 = cone.ref_radius() - sign * h_loc * tan_semi;
            let dr_dh = sign * tan_semi;
            (loc, dir, r0, dr_dh, pos.direct().ok()?)
        };
        let dot_z = ax_dir.x() * frame.ez[0] + ax_dir.y() * frame.ez[1] + ax_dir.z() * frame.ez[2];
        if dot_z.abs() < 1.0 - 1e-4 {
            return None;
        }
        let loc_local = frame.to_local([ax_loc.x(), ax_loc.y(), ax_loc.z()]);
        let center = [loc_local[0], loc_local[1]];
        let outward_is_radial_out =
            (direct && ori == Orientation::Forward) || (!direct && ori == Orientation::Reversed);
        let (a_min, a_max) = unwrap_angular_span(verts, center)?;
        return Some(LateralGeom::Cone {
            center,
            r0,
            dr_dh,
            outward_is_radial_out,
            a_min,
            a_max,
        });
    }
    None
}

pub(super) fn build_additive_wedge(
    item: &AnalyzedFace,
    frame: &Frame,
    tan_draft: f64,
    ext_lo: f64,
    ext_hi: f64,
) -> Option<Shape> {
    let inset = 0.05; // 0.5 mm inside original body for clean boolean overlap
    let h_far = item.h_far;
    match &item.geom {
        LateralGeom::Plane {
            n2d,
            t2d,
            d0,
            s_min,
            s_max,
            ..
        } => {
            let s0 = s_min - ext_lo;
            let s1 = s_max + ext_hi;
            let d_draft_far = d0 - h_far * tan_draft;
            let d_back = d0 - inset;
            let pt = |d: f64, h: f64| {
                frame.to_world(d * n2d[0] + s0 * t2d[0], d * n2d[1] + s0 * t2d[1], h)
            };
            let face = make_quad_face(&[
                pt(d_back, 0.0),
                pt(*d0, 0.0),
                pt(d_draft_far, h_far),
                pt(d_back, h_far),
            ])?;
            let extrude_vec = frame.vec_to_world((s1 - s0) * t2d[0], (s1 - s0) * t2d[1], 0.0);
            let mut prism = BRepPrimAPIMakePrism::new(&face, extrude_vec, true, true).ok()?;
            prism.build(&ProgressRange::default()).ok()?;
            prism.shape().ok().cloned()
        }
        LateralGeom::Cone {
            center,
            r0,
            outward_is_radial_out,
            a_min,
            a_max,
            ..
        } => {
            let a0 = a_min - ext_lo;
            let a1 = a_max + ext_hi;
            let span = (a1 - a0).clamp(1e-4, 2.0 * PI - 1e-4);
            let (r_draft_far, r_back) = if *outward_is_radial_out {
                (r0 - h_far * tan_draft, (r0 - inset).max(1e-3))
            } else {
                (r0 + h_far * tan_draft, r0 + inset)
            };
            let (ca, sa) = (a0.cos(), a0.sin());
            let pt = |r: f64, h: f64| frame.to_world(center[0] + r * ca, center[1] + r * sa, h);
            let face = make_quad_face(&[
                pt(r_back, 0.0),
                pt(*r0, 0.0),
                pt(r_draft_far, h_far),
                pt(r_back, h_far),
            ])?;
            let axis = Axis1::new(
                frame.to_world(center[0], center[1], 0.0),
                Direction3::new(frame.ez[0], frame.ez[1], frame.ez[2]).ok()?,
            );
            let mut revol = BRepPrimAPIMakeRevol::new(&face, axis, span, true).ok()?;
            revol.build(&ProgressRange::default()).ok()?;
            revol.shape().ok().cloned()
        }
    }
}

pub(super) fn build_outside_cutter(
    clip: &ClipSurface,
    frame: &Frame,
    h_lo: f64,
    h_hi: f64,
    span_h: f64,
) -> Option<Shape> {
    let pad_h = span_h.max(0.5);
    let hb = h_lo - pad_h;
    let ht = h_hi + pad_h;
    let big = 50.0;
    match clip {
        ClipSurface::Plane { n2d, d0, tan_slope } => {
            let t2d = [-n2d[1], n2d[0]];
            let db = d0 - hb * tan_slope;
            let dt = d0 - ht * tan_slope;
            let pt = |d: f64, h: f64| {
                frame.to_world(d * n2d[0] - big * t2d[0], d * n2d[1] - big * t2d[1], h)
            };
            let face =
                make_quad_face(&[pt(db, hb), pt(db + big, hb), pt(dt + big, ht), pt(dt, ht)])?;
            let vec = frame.vec_to_world(2.0 * big * t2d[0], 2.0 * big * t2d[1], 0.0);
            let mut prism = BRepPrimAPIMakePrism::new(&face, vec, true, true).ok()?;
            prism.build(&ProgressRange::default()).ok()?;
            prism.shape().ok().cloned()
        }
        ClipSurface::Cone {
            center,
            r0,
            dr_dh,
            outward_is_radial_out,
        } => {
            let rb = (r0 + hb * dr_dh).max(1e-3);
            let rt = (r0 + ht * dr_dh).max(1e-3);
            let (r_in_b, r_out_b, r_in_t, r_out_t) = if *outward_is_radial_out {
                (rb, rb + big, rt, rt + big)
            } else {
                (1e-3, rb, 1e-3, rt)
            };
            let pt = |r: f64, h: f64| frame.to_world(center[0] + r, center[1], h);
            let face = make_quad_face(&[
                pt(r_in_b, hb),
                pt(r_out_b, hb),
                pt(r_out_t, ht),
                pt(r_in_t, ht),
            ])?;
            let axis = Axis1::new(
                frame.to_world(center[0], center[1], 0.0),
                Direction3::new(frame.ez[0], frame.ez[1], frame.ez[2]).ok()?,
            );
            let mut revol = BRepPrimAPIMakeRevol::full(&face, axis, true).ok()?;
            revol.build(&ProgressRange::default()).ok()?;
            revol.shape().ok().cloned()
        }
    }
}

pub(super) fn face_orientation_in_body(body: &Shape, face: &Face) -> Option<Orientation> {
    let mut exp = Explorer::new(body, ShapeEnum::Face, ShapeEnum::Shape).ok()?;
    while exp.more() {
        if exp.current().is_same(face) {
            return Some(exp.current().orientation());
        }
        exp.next().ok()?;
    }
    None
}

pub(super) fn face_sample_points(face: &Face, frame: &Frame) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    if let Ok(mut exp) = Explorer::new(face, ShapeEnum::Vertex, ShapeEnum::Shape) {
        while exp.more() {
            if let Ok(v) = topods::vertex(exp.current())
                && let Ok(p) = BRepTool::pnt(&v)
            {
                out.push(frame.to_local([p.x(), p.y(), p.z()]));
            }
            if exp.next().is_err() {
                break;
            }
        }
    }
    out
}

pub(super) fn unwrap_near(mut a: f64, reference: f64) -> f64 {
    while a - reference > PI {
        a -= 2.0 * PI;
    }
    while a - reference < -PI {
        a += 2.0 * PI;
    }
    a
}

fn unwrap_angular_span(verts: &[[f64; 3]], center: [f64; 2]) -> Option<(f64, f64)> {
    let mut angles: Vec<f64> = verts
        .iter()
        .map(|p| (p[1] - center[1]).atan2(p[0] - center[0]))
        .collect();
    if angles.is_empty() {
        return None;
    }
    let a0 = angles[0];
    for a in &mut angles[1..] {
        *a = unwrap_near(*a, a0);
    }
    let min = angles.iter().copied().fold(f64::INFINITY, f64::min);
    let max = angles.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if max - min < crate::tolerances::COARSE_SOLVER_TOL {
        return None;
    }
    Some((min, max))
}

fn make_quad_face(pts: &[Point3; 4]) -> Option<Shape> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for p in pts {
        poly.add_point(*p).ok()?;
    }
    poly.close().ok()?;
    let wire = poly.wire().ok()?.clone();
    let mut face = BRepBuilderAPIMakeFace::from_wire(&wire, true).ok()?;
    face.build(&ProgressRange::default()).ok()?;
    face.shape().ok().cloned()
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot3(v, v).sqrt();
    if len < crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    Some([v[0] / len, v[1] / len, v[2] / len])
}
