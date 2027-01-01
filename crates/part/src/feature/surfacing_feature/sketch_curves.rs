// SPDX-License-Identifier: GPL-2.0-only
//! Exact 2D and 3D sketch curve extraction into `NurbsCurve3D` (lines, splines, exact rational
//! circular arcs, and exact rational circles) for associative surfacing (#4248, #4251, #4261).

use crate::sketch::{Sketch2D, SketchEntityId, SketchPlane};
use crate::spatial_sketch::SpatialSketch;
use crate::surfacing::curves::NurbsCurve3D;
use crate::vec3;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, TAU};

/// The curves of a 2D sketch on `plane`, each with its entity ID.
///
/// The order is lines, splines, arcs, circles. A curve number of the API is a position in this list.
pub(crate) fn sketch2d_curves(
    geom: &Sketch2D,
    plane: SketchPlane,
) -> Result<Vec<(SketchEntityId, NurbsCurve3D)>, String> {
    let lines = geom.lines().iter().map(|line| line.id);
    let splines = geom.splines().iter().map(|spline| spline.id());
    let arcs = geom.arcs().iter().map(|arc| arc.id);
    let circles = geom.circles().iter().map(|circle| circle.id);
    let mut curves = Vec::new();
    for id in lines.chain(splines).chain(arcs).chain(circles) {
        curves.extend(entity_curve(geom, plane, id)?.map(|curve| (id, curve)));
    }
    Ok(curves)
}

/// Extract a single 2D sketch entity by `SketchEntityId` into an exact 3D `NurbsCurve3D`.
pub(crate) fn extract_sketch2d_entity_curve(
    geom: &Sketch2D,
    plane: SketchPlane,
    id: SketchEntityId,
) -> Result<NurbsCurve3D, String> {
    let curve = entity_curve(geom, plane, id)?;
    curve.ok_or_else(|| format!("sketch curve entity {id:?} not found or has no length"))
}

/// The curve of an entity; nothing for a point, an unknown ID, or a curve without a length.
fn entity_curve(
    geom: &Sketch2D,
    plane: SketchPlane,
    id: SketchEntityId,
) -> Result<Option<NurbsCurve3D>, String> {
    if let Ok(line) = geom.line(id) {
        return line2d_to_nurbs(geom, plane, line.endpoints).map(Some);
    }
    if let Ok(arc) = geom.arc(id) {
        let pts = (arc.center, arc.start, arc.end);
        return arc2d_to_nurbs(geom, plane, pts, arc.counter_clockwise);
    }
    if let Ok(circle) = geom.circle(id) {
        return circle2d_to_nurbs(geom, plane, circle.center, circle.radius).map(Some);
    }
    spline2d_to_nurbs(geom, plane, id)
}

fn line2d_to_nurbs(
    geom: &Sketch2D,
    plane: SketchPlane,
    endpoints: [SketchEntityId; 2],
) -> Result<NurbsCurve3D, String> {
    let a = point_3d(geom, plane, endpoints[0])?;
    let b = point_3d(geom, plane, endpoints[1])?;
    Ok(NurbsCurve3D::line(a, b))
}

fn circle2d_to_nurbs(
    geom: &Sketch2D,
    plane: SketchPlane,
    center: SketchEntityId,
    radius: f64,
) -> Result<NurbsCurve3D, String> {
    let c = point_3d(geom, plane, center)?;
    exact_rational_circle_3d(c, plane.normal(), plane.recipe().x_axis, radius)
}

fn point_3d(geom: &Sketch2D, plane: SketchPlane, id: SketchEntityId) -> Result<[f64; 3], String> {
    let point = geom.point(id).map_err(|cause| cause.to_string())?;
    Ok(to_3d(plane, point.position))
}

fn spline2d_to_nurbs(
    geom: &Sketch2D,
    plane: SketchPlane,
    id: SketchEntityId,
) -> Result<Option<NurbsCurve3D>, String> {
    let Ok(spline) = geom.spline(id) else {
        return Ok(None);
    };
    let pts: Vec<_> = spline
        .points()
        .iter()
        .map(|&pid| point_3d(geom, plane, pid))
        .collect::<Result<_, _>>()?;
    match pts {
        pts if pts.len() < 2 => Ok(None),
        pts => NurbsCurve3D::from_cvs(3.min(pts.len() - 1), pts, None).map(Some),
    }
}

/// Extract all 3D curves (lines, splines, arcs, circles) from a 3D `SpatialSketch`.
pub(crate) fn extract_spatial_sketch_curves(
    spatial: &SpatialSketch,
) -> Result<Vec<NurbsCurve3D>, String> {
    let curves = spatial_sketch_curves(spatial)?.into_iter();
    Ok(curves.map(|(_, curve)| curve).collect())
}

type NamedCurves = Vec<(SketchEntityId, NurbsCurve3D)>;

/// As [`extract_spatial_sketch_curves`], each with its entity ID.
pub(crate) fn spatial_sketch_curves(spatial: &SpatialSketch) -> Result<NamedCurves, String> {
    let mut out = Vec::new();
    for line in spatial.lines() {
        if let Some((a, b)) = spatial.line_endpoints(line) {
            out.push((line.id, NurbsCurve3D::line(a, b)));
        }
    }
    push_spatial_splines(spatial, &mut out)?;
    push_spatial_arcs(spatial, &mut out)?;
    for c in spatial.circles() {
        let circle = exact_rational_circle_3d(c.center, c.normal, c.x_axis, c.radius)?;
        out.push((c.id, circle));
    }
    Ok(out)
}

fn push_spatial_splines(spatial: &SpatialSketch, out: &mut NamedCurves) -> Result<(), String> {
    for spline in spatial.splines() {
        let pts = spatial_spline_points(spatial, &spline.control_vertices)?;
        if pts.len() >= 2 {
            let curve = NurbsCurve3D::from_cvs(3.min(pts.len() - 1), pts, None)?;
            out.push((spline.id, curve));
        }
    }
    Ok(())
}

fn spatial_spline_points(
    spatial: &SpatialSketch,
    ids: &[SketchEntityId],
) -> Result<Vec<[f64; 3]>, String> {
    ids.iter()
        .map(|&pid| {
            spatial
                .point(pid)
                .map(|p| p.position)
                .ok_or_else(|| format!("3D sketch spline point {pid:?} missing"))
        })
        .collect()
}

fn push_spatial_arcs(spatial: &SpatialSketch, out: &mut NamedCurves) -> Result<(), String> {
    for arc in spatial.arcs() {
        let c = spatial_pt(spatial, arc.center, "center")?;
        let s = spatial_pt(spatial, arc.start, "start")?;
        if let Some(x_axis) = vec3::normalize(vec3::sub(s, c), crate::tolerances::SINGULARITY_TOL) {
            let (normal, radius) = (arc.normal, arc.radius);
            let curve = exact_rational_arc_3d(c, normal, x_axis, radius, arc.sweep_radians)?;
            out.push((arc.id, curve));
        }
    }
    Ok(())
}

fn spatial_pt(spatial: &SpatialSketch, id: SketchEntityId, role: &str) -> Result<[f64; 3], String> {
    spatial
        .point(id)
        .map(|p| p.position)
        .ok_or_else(|| format!("3D sketch arc {role} {id:?} missing"))
}

fn orthonormal_frame(
    normal: [f64; 3],
    x_axis: [f64; 3],
    label: &str,
) -> Result<([f64; 3], [f64; 3]), String> {
    let tol = crate::tolerances::SINGULARITY_TOL;
    let n = vec3::normalize(normal, tol).ok_or_else(|| format!("{label} normal is degenerate"))?;
    let ux = vec3::normalize(x_axis, tol).ok_or_else(|| format!("{label} x_axis is degenerate"))?;
    let uy = vec3::normalize(vec3::cross(n, ux), tol)
        .ok_or_else(|| format!("{label} frame is degenerate"))?;
    Ok((ux, uy))
}

/// Build an exact rational degree-2 NURBS circular arc in 3D from `(center, normal, x_axis, radius, sweep_rad)`.
pub(crate) fn exact_rational_arc_3d(
    center: [f64; 3],
    normal: [f64; 3],
    x_axis: [f64; 3],
    radius: f64,
    sweep_rad: f64,
) -> Result<NurbsCurve3D, String> {
    if !radius.is_finite() || radius <= crate::tolerances::DIRECTION_TOL {
        return Err(format!("circular arc radius {radius}: expected positive"));
    }
    if !sweep_rad.is_finite() || sweep_rad.abs() <= crate::tolerances::DIRECTION_TOL {
        return Err(format!("circular arc sweep {sweep_rad}: expected non-zero"));
    }
    let (ux, uy) = orthonormal_frame(normal, x_axis, "arc")?;
    let segs = ((sweep_rad.abs() / FRAC_PI_2).ceil() as usize).clamp(1, 4);
    let (cvs, weights) = build_arc_cvs(center, (ux, uy), radius, sweep_rad, segs);
    NurbsCurve3D::from_explicit(2, cvs, Some(weights), arc_knots(segs))
}

fn build_arc_cvs(
    center: [f64; 3],
    frame: ([f64; 3], [f64; 3]),
    radius: f64,
    sweep_rad: f64,
    segs: usize,
) -> (Vec<[f64; 3]>, Vec<f64>) {
    let (d_theta, half) = (sweep_rad / (segs as f64), 0.5 * sweep_rad / (segs as f64));
    let (mut cvs, mut weights) = (vec![arc_point(center, frame, radius, 0.0)], vec![1.0]);
    for s in 0..segs {
        let (a0, a1) = ((s as f64) * d_theta, ((s + 1) as f64) * d_theta);
        cvs.push(arc_mid_cv(center, frame, radius, a0, half));
        weights.push(half.cos());
        cvs.push(arc_point(center, frame, radius, a1));
        weights.push(1.0);
    }
    (cvs, weights)
}

fn arc_mid_cv(
    center: [f64; 3],
    frame: ([f64; 3], [f64; 3]),
    radius: f64,
    a0: f64,
    half: f64,
) -> [f64; 3] {
    let tan = vec3::add(
        vec3::scale(frame.0, -a0.sin()),
        vec3::scale(frame.1, a0.cos()),
    );
    vec3::add(
        arc_point(center, frame, radius, a0),
        vec3::scale(tan, radius * half.tan()),
    )
}

fn arc_point(center: [f64; 3], (ux, uy): ([f64; 3], [f64; 3]), radius: f64, a: f64) -> [f64; 3] {
    let dir = vec3::add(vec3::scale(ux, a.cos()), vec3::scale(uy, a.sin()));
    vec3::add(center, vec3::scale(dir, radius))
}

fn arc_knots(segs: usize) -> Vec<f64> {
    let mut knots = Vec::with_capacity(2 * segs + 4);
    knots.extend_from_slice(&[0.0, 0.0, 0.0]);
    for s in 1..segs {
        let k = (s as f64) / (segs as f64);
        knots.push(k);
        knots.push(k);
    }
    knots.extend_from_slice(&[1.0, 1.0, 1.0]);
    knots
}

const CIRCLE_OFFSETS: [(f64, f64); 9] = [
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
    (1.0, 0.0),
];
const CIRCLE_KNOTS: [f64; 12] = [
    0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
];

/// Build an exact rational degree-2 9-CV NURBS full circle in 3D.
pub(crate) fn exact_rational_circle_3d(
    center: [f64; 3],
    normal: [f64; 3],
    x_axis: [f64; 3],
    radius: f64,
) -> Result<NurbsCurve3D, String> {
    if !radius.is_finite() || radius <= crate::tolerances::DIRECTION_TOL {
        return Err(format!("circle radius {radius}: expected positive"));
    }
    let frame = orthonormal_frame(normal, x_axis, "circle")?;
    let pts = circle_cv_points(center, frame, radius);
    let w = FRAC_1_SQRT_2;
    let weights = vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0];
    NurbsCurve3D::from_explicit(2, pts, Some(weights), CIRCLE_KNOTS.to_vec())
}

fn circle_cv_points(
    center: [f64; 3],
    (ux, uy): ([f64; 3], [f64; 3]),
    radius: f64,
) -> Vec<[f64; 3]> {
    CIRCLE_OFFSETS
        .into_iter()
        .map(|(dx, dy)| {
            let offset = vec3::add(vec3::scale(ux, radius * dx), vec3::scale(uy, radius * dy));
            vec3::add(center, offset)
        })
        .collect()
}

fn point_2d(geom: &Sketch2D, id: SketchEntityId) -> Result<[f64; 2], String> {
    geom.point(id)
        .map(|p| p.position)
        .map_err(|e| e.to_string())
}

fn arc2d_to_nurbs(
    geom: &Sketch2D,
    plane: SketchPlane,
    (cid, sid, eid): (SketchEntityId, SketchEntityId, SketchEntityId),
    ccw: bool,
) -> Result<Option<NurbsCurve3D>, String> {
    let (c, s, e) = (
        point_2d(geom, cid)?,
        point_2d(geom, sid)?,
        point_2d(geom, eid)?,
    );
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    if r <= crate::tolerances::DIRECTION_TOL {
        return Ok(None);
    }
    let (c3, s3) = (to_3d(plane, c), to_3d(plane, s));
    let x = arc_start_axis(c3, s3)?;
    let sweep = arc_signed_sweep(c, s, e, ccw);
    exact_rational_arc_3d(c3, plane.normal(), x, r, sweep).map(Some)
}

fn arc_start_axis(c3: [f64; 3], s3: [f64; 3]) -> Result<[f64; 3], String> {
    vec3::normalize(vec3::sub(s3, c3), crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| "2D arc start coincides with center".to_string())
}

fn arc_signed_sweep(c: [f64; 2], s: [f64; 2], e: [f64; 2], ccw: bool) -> f64 {
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
    let mut sweep = if ccw { a1 - a0 } else { a0 - a1 };
    if sweep <= 0.0 {
        sweep += TAU;
    }
    if ccw { sweep } else { -sweep }
}

fn to_3d(plane: SketchPlane, p: [f64; 2]) -> [f64; 3] {
    let rec = plane.recipe();
    vec3::add(
        rec.origin,
        vec3::add(vec3::scale(rec.x_axis, p[0]), vec3::scale(rec.y_axis, p[1])),
    )
}
