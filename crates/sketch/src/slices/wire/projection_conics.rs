// SPDX-License-Identifier: GPL-2.0-only
//! Conic (circle, ellipse) and circular-arc 2D sketch projection across oblique planes (#4306).

use super::{
    SketchWireContext,
    projection_curves::{
        PROJ_COLLINEAR_TOL_CM, PROJ_MIN_LEN_CM, dist2, insert_arc, insert_circle, insert_ellipse,
        insert_line_or_point, insert_point, insert_projected_polyline, map_2d, map_point_id,
    },
};
use crate::sketch::{Sketch2D, SketchArc2D, SketchCircle2D, SketchEllipse2D, SketchPlane};
use oblikovati_api::Error;

// tol:unit_normal — cosine threshold for parallel sketch planes.
const PARALLEL_COS_TOL: f64 = 1.0 - 1.0e-7;
// tol:angular — full-circle arc sweep wrap threshold (rad).
const FULL_SWEEP_RAD_TOL: f64 = 1.0e-9;

pub(super) fn project_circle(
    ctx: &mut SketchWireContext<'_>,
    src_plane: SketchPlane,
    src: &Sketch2D,
    dst_plane: SketchPlane,
    dst: &mut Sketch2D,
    circle: SketchCircle2D,
) -> Result<Vec<u64>, Error> {
    let c_src = src
        .point(circle.center)
        .map_err(|e| Error(e.to_string()))?
        .position;
    let r = circle.radius;
    let u2 = project_axis_delta(src_plane, dst_plane, c_src, [r, 0.0])?;
    let v2 = project_axis_delta(src_plane, dst_plane, c_src, [0.0, r])?;
    let c_dst = map_2d(src_plane, dst_plane, c_src)?;
    insert_projected_conic(ctx, dst, c_dst, u2, v2)
}

pub(super) fn project_ellipse(
    ctx: &mut SketchWireContext<'_>,
    src_plane: SketchPlane,
    src: &Sketch2D,
    dst_plane: SketchPlane,
    dst: &mut Sketch2D,
    ellipse: &SketchEllipse2D,
) -> Result<Vec<u64>, Error> {
    let c_src = src
        .point(ellipse.center())
        .map_err(|e| Error(e.to_string()))?
        .position;
    let [ax, ay] = ellipse.major_axis();
    let [rx, ry] = ellipse.radii();
    let u2 = project_axis_delta(src_plane, dst_plane, c_src, [ax * rx, ay * rx])?;
    let v2 = project_axis_delta(src_plane, dst_plane, c_src, [-ay * ry, ax * ry])?;
    let c_dst = map_2d(src_plane, dst_plane, c_src)?;
    insert_projected_conic(ctx, dst, c_dst, u2, v2)
}

fn insert_projected_conic(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    center: [f64; 2],
    u2: [f64; 2],
    v2: [f64; 2],
) -> Result<Vec<u64>, Error> {
    let (major, minor, axis) = principal_conic_axes(u2, v2);
    if major < PROJ_MIN_LEN_CM {
        return insert_point(ctx, dst, center);
    }
    if minor < PROJ_MIN_LEN_CM {
        return insert_flat_conic(ctx, dst, center, axis, major);
    }
    if (major - minor).abs() <= PROJ_COLLINEAR_TOL_CM {
        return insert_circle(ctx, dst, center, 0.5 * (major + minor));
    }
    insert_ellipse(ctx, dst, center, axis, [major, minor])
}

fn insert_flat_conic(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    center: [f64; 2],
    axis: [f64; 2],
    major: f64,
) -> Result<Vec<u64>, Error> {
    let [dx, dy] = [axis[0] * major, axis[1] * major];
    let a = [center[0] - dx, center[1] - dy];
    let b = [center[0] + dx, center[1] + dy];
    insert_line_or_point(ctx, dst, a, b)
}

fn principal_conic_axes(u: [f64; 2], v: [f64; 2]) -> (f64, f64, [f64; 2]) {
    let m00 = u[0] * u[0] + v[0] * v[0];
    let m11 = u[1] * u[1] + v[1] * v[1];
    let m01 = u[0] * u[1] + v[0] * v[1];
    let avg = 0.5 * (m00 + m11);
    let rad = (0.5 * (m00 - m11)).hypot(m01);
    let theta = 0.5 * (2.0 * m01).atan2(m00 - m11);
    (
        (avg + rad).max(0.0).sqrt(),
        (avg - rad).max(0.0).sqrt(),
        [theta.cos(), theta.sin()],
    )
}

pub(super) fn project_arc(
    ctx: &mut SketchWireContext<'_>,
    src_plane: SketchPlane,
    src: &Sketch2D,
    dst_plane: SketchPlane,
    dst: &mut Sketch2D,
    arc: SketchArc2D,
) -> Result<Vec<u64>, Error> {
    let ndot = crate::vec3::dot(src_plane.normal(), dst_plane.normal());
    if ndot.abs() >= PARALLEL_COS_TOL {
        return project_parallel_arc(ctx, src_plane, src, dst_plane, dst, arc, ndot >= 0.0);
    }
    let samples = sample_arc_projected(src_plane, dst_plane, src, arc, 12)?;
    insert_projected_polyline(ctx, dst, &samples)
}

fn project_parallel_arc(
    ctx: &mut SketchWireContext<'_>,
    src_plane: SketchPlane,
    src: &Sketch2D,
    dst_plane: SketchPlane,
    dst: &mut Sketch2D,
    arc: SketchArc2D,
    same_normal: bool,
) -> Result<Vec<u64>, Error> {
    let c = map_point_id(src_plane, dst_plane, src, arc.center)?;
    let s = map_point_id(src_plane, dst_plane, src, arc.start)?;
    let e = map_point_id(src_plane, dst_plane, src, arc.end)?;
    let ccw = if same_normal {
        arc.counter_clockwise
    } else {
        !arc.counter_clockwise
    };
    insert_arc(ctx, dst, c, s, e, ccw)
}

fn sample_arc_projected(
    src_plane: SketchPlane,
    dst_plane: SketchPlane,
    src: &Sketch2D,
    arc: SketchArc2D,
    steps: usize,
) -> Result<Vec<[f64; 2]>, Error> {
    let [c, s, e] = arc_points_2d(src, arc)?;
    let (r, a0, sweep) = arc_polar_span(c, s, e, arc.counter_clockwise);
    let mut out = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let ang = a0 + sweep * (i as f64 / steps as f64);
        let p = [c[0] + r * ang.cos(), c[1] + r * ang.sin()];
        out.push(map_2d(src_plane, dst_plane, p)?);
    }
    Ok(out)
}

fn arc_points_2d(src: &Sketch2D, arc: SketchArc2D) -> Result<[[f64; 2]; 3], Error> {
    let pt = |id| {
        src.point(id)
            .map(|p| p.position)
            .map_err(|e| Error(e.to_string()))
    };
    Ok([pt(arc.center)?, pt(arc.start)?, pt(arc.end)?])
}

fn arc_polar_span(c: [f64; 2], s: [f64; 2], e: [f64; 2], ccw: bool) -> (f64, f64, f64) {
    let r = dist2(c, s);
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
    let tau = std::f64::consts::TAU;
    let sweep = if ccw {
        (a1 - a0).rem_euclid(tau)
    } else {
        -(a0 - a1).rem_euclid(tau)
    };
    (
        r,
        a0,
        if sweep.abs() < FULL_SWEEP_RAD_TOL {
            tau
        } else {
            sweep
        },
    )
}

fn project_axis_delta(
    src_plane: SketchPlane,
    dst_plane: SketchPlane,
    origin_2d: [f64; 2],
    delta_2d: [f64; 2],
) -> Result<[f64; 2], Error> {
    let c = map_2d(src_plane, dst_plane, origin_2d)?;
    let tip = [origin_2d[0] + delta_2d[0], origin_2d[1] + delta_2d[1]];
    let p = map_2d(src_plane, dst_plane, tip)?;
    Ok([p[0] - c[0], p[1] - c[1]])
}
