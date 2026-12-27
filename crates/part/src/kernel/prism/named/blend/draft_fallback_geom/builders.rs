// SPDX-License-Identifier: GPL-2.0-only
//! Additive wedge and outside half-space cutter solid builders for draft fallback (#4232).
use super::{AnalyzedFace, ClipSurface, Frame, LateralGeom};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::message::ProgressRange;
use martensite_tkmath::gp::{Axis1, Direction3, Point3, Vector3};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakePrism, BRepPrimAPIMakeRevol};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon, BRepBuilderAPIMakeShape,
};
use std::f64::consts::PI;

const WEDGE_INSET: f64 = 0.05; // 0.5 mm inside original body for clean boolean overlap
const CUTTER_EXTENT: f64 = 50.0;

pub(in crate::kernel::prism::named::blend) fn build_additive_wedge(
    item: &AnalyzedFace,
    frame: &Frame,
    tan_draft: f64,
    ext: (f64, f64),
) -> Option<Shape> {
    if let Some((dirs, d0, span)) = plane_wedge_params(&item.geom, ext) {
        return build_plane_wedge(frame, dirs, (d0, item.h_far, tan_draft), span);
    }
    let (cone, span) = cone_wedge_params(&item.geom, ext)?;
    build_cone_wedge(frame, cone, (item.h_far, tan_draft), span)
}

type PlaneWedgeParams = (([f64; 2], [f64; 2]), f64, (f64, f64));
type ConeWedgeParams = (([f64; 2], f64, bool), (f64, f64));

fn plane_wedge_params(geom: &LateralGeom, (lo, hi): (f64, f64)) -> Option<PlaneWedgeParams> {
    match *geom {
        LateralGeom::Plane {
            n2d,
            t2d,
            d0,
            s_min,
            s_max,
            ..
        } => Some(((n2d, t2d), d0, (s_min - lo, s_max + hi))),
        LateralGeom::Cone { .. } => None,
    }
}

fn cone_wedge_params(geom: &LateralGeom, (lo, hi): (f64, f64)) -> Option<ConeWedgeParams> {
    match *geom {
        LateralGeom::Cone {
            center,
            r0,
            outward_is_radial_out: out,
            a_min,
            a_max,
            ..
        } => Some(((center, r0, out), (a_min - lo, a_max + hi))),
        LateralGeom::Plane { .. } => None,
    }
}

fn build_plane_wedge(
    frame: &Frame,
    (n2d, t2d): ([f64; 2], [f64; 2]),
    (d0, h_far, tan_draft): (f64, f64, f64),
    (s0, s1): (f64, f64),
) -> Option<Shape> {
    let (d_draft_far, d_back) = (d0 - h_far * tan_draft, d0 - WEDGE_INSET);
    let pt = |d: f64, h: f64| frame.to_world(d * n2d[0] + s0 * t2d[0], d * n2d[1] + s0 * t2d[1], h);
    let face = make_quad_face(&[
        pt(d_back, 0.0),
        pt(d0, 0.0),
        pt(d_draft_far, h_far),
        pt(d_back, h_far),
    ])?;
    let extrude_vec = frame.vec_to_world((s1 - s0) * t2d[0], (s1 - s0) * t2d[1], 0.0);
    make_prism_shape(&face, extrude_vec)
}

fn build_cone_wedge(
    frame: &Frame,
    (center, r0, out): ([f64; 2], f64, bool),
    (h_far, tan_draft): (f64, f64),
    (a0, a1): (f64, f64),
) -> Option<Shape> {
    let (r_far, r_back) = cone_wedge_radii(r0, h_far, tan_draft, out);
    let (ca, sa) = (a0.cos(), a0.sin());
    let pt = |r: f64, h: f64| frame.to_world(center[0] + r * ca, center[1] + r * sa, h);
    let face = make_quad_face(&[
        pt(r_back, 0.0),
        pt(r0, 0.0),
        pt(r_far, h_far),
        pt(r_back, h_far),
    ])?;
    let span = (a1 - a0).clamp(1e-4, 2.0 * PI - 1e-4);
    make_revol_shape(&face, frame_z_axis(frame, center)?, Some(span))
}

fn cone_wedge_radii(r0: f64, h_far: f64, tan_draft: f64, out: bool) -> (f64, f64) {
    if out {
        (r0 - h_far * tan_draft, (r0 - WEDGE_INSET).max(1e-3))
    } else {
        (r0 + h_far * tan_draft, r0 + WEDGE_INSET)
    }
}

pub(in crate::kernel::prism::named::blend) fn build_outside_cutter(
    clip: &ClipSurface,
    frame: &Frame,
    (h_lo, h_hi): (f64, f64),
    span_h: f64,
) -> Option<Shape> {
    let pad_h = span_h.max(0.5);
    let h_range = (h_lo - pad_h, h_hi + pad_h);
    match *clip {
        ClipSurface::Plane { n2d, d0, tan_slope } => {
            build_plane_cutter(frame, n2d, (d0, tan_slope), h_range)
        }
        ClipSurface::Cone {
            center,
            r0,
            dr_dh,
            outward_is_radial_out: out,
        } => build_cone_cutter(frame, center, (r0, dr_dh, out), h_range),
    }
}

fn build_plane_cutter(
    frame: &Frame,
    n2d: [f64; 2],
    (d0, tan_slope): (f64, f64),
    (hb, ht): (f64, f64),
) -> Option<Shape> {
    let (t2d, big) = ([-n2d[1], n2d[0]], CUTTER_EXTENT);
    let (db, dt) = (d0 - hb * tan_slope, d0 - ht * tan_slope);
    let pt =
        |d: f64, h: f64| frame.to_world(d * n2d[0] - big * t2d[0], d * n2d[1] - big * t2d[1], h);
    let face = make_quad_face(&[pt(db, hb), pt(db + big, hb), pt(dt + big, ht), pt(dt, ht)])?;
    let vec = frame.vec_to_world(2.0 * big * t2d[0], 2.0 * big * t2d[1], 0.0);
    make_prism_shape(&face, vec)
}

fn build_cone_cutter(
    frame: &Frame,
    center: [f64; 2],
    (r0, dr_dh, out): (f64, f64, bool),
    (hb, ht): (f64, f64),
) -> Option<Shape> {
    let (r_in_b, r_out_b) = cone_cutter_radial_span((r0 + hb * dr_dh).max(1e-3), out);
    let (r_in_t, r_out_t) = cone_cutter_radial_span((r0 + ht * dr_dh).max(1e-3), out);
    let pt = |r: f64, h: f64| frame.to_world(center[0] + r, center[1], h);
    let quad = [
        pt(r_in_b, hb),
        pt(r_out_b, hb),
        pt(r_out_t, ht),
        pt(r_in_t, ht),
    ];
    make_revol_shape(&make_quad_face(&quad)?, frame_z_axis(frame, center)?, None)
}

fn cone_cutter_radial_span(r: f64, out: bool) -> (f64, f64) {
    if out {
        (r, r + CUTTER_EXTENT)
    } else {
        (1e-3, r)
    }
}

fn frame_z_axis(frame: &Frame, center: [f64; 2]) -> Option<Axis1> {
    Some(Axis1::new(
        frame.to_world(center[0], center[1], 0.0),
        Direction3::new(frame.ez[0], frame.ez[1], frame.ez[2]).ok()?,
    ))
}

fn make_prism_shape(face: &Shape, vec: Vector3) -> Option<Shape> {
    let mut prism = BRepPrimAPIMakePrism::new(face, vec, true, true).ok()?;
    prism.build(&ProgressRange::default()).ok()?;
    prism.shape().ok().cloned()
}

fn make_revol_shape(face: &Shape, axis: Axis1, span: Option<f64>) -> Option<Shape> {
    let mut revol = match span {
        Some(angle) => BRepPrimAPIMakeRevol::new(face, axis, angle, true).ok()?,
        None => BRepPrimAPIMakeRevol::full(face, axis, true).ok()?,
    };
    revol.build(&ProgressRange::default()).ok()?;
    revol.shape().ok().cloned()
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
