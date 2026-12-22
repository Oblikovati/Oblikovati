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
    let place = |id| {
        let point = geom.point(id).map_err(|cause| cause.to_string());
        point.map(|point| to_3d(plane, point.position))
    };
    if let Ok(line) = geom.line(id) {
        let [start, end] = line.endpoints;
        return Ok(Some(NurbsCurve3D::line(place(start)?, place(end)?)));
    }
    if let Ok(arc) = geom.arc(id) {
        let turn = arc.counter_clockwise;
        return arc2d_to_nurbs(geom, plane, arc.center, arc.start, arc.end, turn);
    }
    if let Ok(circle) = geom.circle(id) {
        let (center, x_axis) = (place(circle.center)?, plane.recipe().x_axis);
        return exact_rational_circle_3d(center, plane.normal(), x_axis, circle.radius).map(Some);
    }
    let Ok(spline) = geom.spline(id) else {
        return Ok(None);
    };
    let points: Result<Vec<_>, String> = spline.points().iter().map(|id| place(*id)).collect();
    match points? {
        points if points.len() < 2 => Ok(None),
        points => NurbsCurve3D::from_cvs(3.min(points.len() - 1), points, None).map(Some),
    }
}

/// Extract all 3D curves (lines, splines, arcs, circles) from a 3D `SpatialSketch`.
pub(crate) fn extract_spatial_sketch_curves(
    spatial: &SpatialSketch,
) -> Result<Vec<NurbsCurve3D>, String> {
    let mut out = Vec::new();
    for line in spatial.lines() {
        if let Some((a, b)) = spatial.line_endpoints(line) {
            out.push(NurbsCurve3D::line(a, b));
        }
    }
    for spline in spatial.splines() {
        let mut pts = Vec::with_capacity(spline.control_vertices.len());
        for &pid in &spline.control_vertices {
            let pt = spatial
                .point(pid)
                .ok_or_else(|| format!("3D sketch spline point {pid:?} missing"))?;
            pts.push(pt.position);
        }
        if pts.len() >= 2 {
            out.push(NurbsCurve3D::from_cvs(3.min(pts.len() - 1), pts, None)?);
        }
    }
    for arc in spatial.arcs() {
        let c = spatial
            .point(arc.center)
            .ok_or_else(|| format!("3D sketch arc center {:?} missing", arc.center))?
            .position;
        let s = spatial
            .point(arc.start)
            .ok_or_else(|| format!("3D sketch arc start {:?} missing", arc.start))?
            .position;
        let start_vec = vec3::sub(s, c);
        if let Some(x_axis) = vec3::normalize(start_vec, crate::tolerances::SINGULARITY_TOL) {
            out.push(exact_rational_arc_3d(
                c,
                arc.normal,
                x_axis,
                arc.radius,
                arc.sweep_radians,
            )?);
        }
    }
    for circle in spatial.circles() {
        out.push(exact_rational_circle_3d(
            circle.center,
            circle.normal,
            circle.x_axis,
            circle.radius,
        )?);
    }
    Ok(out)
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
    let n = vec3::normalize(normal, crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| "arc normal is degenerate".to_string())?;
    let ux = vec3::normalize(x_axis, crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| "arc x_axis is degenerate".to_string())?;
    let uy = vec3::normalize(vec3::cross(n, ux), crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| "arc frame is degenerate".to_string())?;

    let segs = ((sweep_rad.abs() / FRAC_PI_2).ceil() as usize).clamp(1, 4);
    let d_theta = sweep_rad / (segs as f64);
    let half = 0.5 * d_theta;
    let w_mid = half.cos();

    let pt_at = |ang: f64| -> [f64; 3] {
        vec3::add(
            center,
            vec3::add(
                vec3::scale(ux, radius * ang.cos()),
                vec3::scale(uy, radius * ang.sin()),
            ),
        )
    };
    let tan_at = |ang: f64| -> [f64; 3] {
        vec3::add(vec3::scale(ux, -ang.sin()), vec3::scale(uy, ang.cos()))
    };

    let mut cvs = Vec::with_capacity(2 * segs + 1);
    let mut weights = Vec::with_capacity(2 * segs + 1);
    cvs.push(pt_at(0.0));
    weights.push(1.0);
    for s in 0..segs {
        let a0 = (s as f64) * d_theta;
        let a1 = ((s + 1) as f64) * d_theta;
        let p0 = pt_at(a0);
        let t0 = tan_at(a0);
        let mid_dist = radius * half.tan();
        let p_mid = vec3::add(p0, vec3::scale(t0, mid_dist));
        cvs.push(p_mid);
        weights.push(w_mid);
        cvs.push(pt_at(a1));
        weights.push(1.0);
    }
    let mut knots = Vec::with_capacity(2 * segs + 4);
    knots.extend_from_slice(&[0.0, 0.0, 0.0]);
    for s in 1..segs {
        let k = (s as f64) / (segs as f64);
        knots.push(k);
        knots.push(k);
    }
    knots.extend_from_slice(&[1.0, 1.0, 1.0]);
    NurbsCurve3D::from_explicit(2, cvs, Some(weights), knots)
}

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
    let n = vec3::normalize(normal, crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| "circle normal is degenerate".to_string())?;
    let ux = vec3::normalize(x_axis, crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| "circle x_axis is degenerate".to_string())?;
    let uy = vec3::normalize(vec3::cross(n, ux), crate::tolerances::SINGULARITY_TOL)
        .ok_or_else(|| "circle frame is degenerate".to_string())?;
    let p = |dx: f64, dy: f64| {
        vec3::add(
            center,
            vec3::add(vec3::scale(ux, radius * dx), vec3::scale(uy, radius * dy)),
        )
    };
    let w = FRAC_1_SQRT_2;
    let pts = vec![
        p(1.0, 0.0),
        p(1.0, 1.0),
        p(0.0, 1.0),
        p(-1.0, 1.0),
        p(-1.0, 0.0),
        p(-1.0, -1.0),
        p(0.0, -1.0),
        p(1.0, -1.0),
        p(1.0, 0.0),
    ];
    NurbsCurve3D::from_explicit(
        2,
        pts,
        Some(vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0]),
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
    )
}

fn arc2d_to_nurbs(
    geom: &Sketch2D,
    plane: SketchPlane,
    center_id: SketchEntityId,
    start_id: SketchEntityId,
    end_id: SketchEntityId,
    ccw: bool,
) -> Result<Option<NurbsCurve3D>, String> {
    let c = geom.point(center_id).map_err(|e| e.to_string())?.position;
    let s = geom.point(start_id).map_err(|e| e.to_string())?.position;
    let e = geom.point(end_id).map_err(|e| e.to_string())?.position;
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    if r <= crate::tolerances::DIRECTION_TOL {
        return Ok(None);
    }
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
    let mut sweep = if ccw { a1 - a0 } else { a0 - a1 };
    if sweep <= 0.0 {
        sweep += TAU;
    }
    let signed_sweep = if ccw { sweep } else { -sweep };
    let center_3d = to_3d(plane, c);
    let start_3d = to_3d(plane, s);
    let x_axis = vec3::normalize(
        vec3::sub(start_3d, center_3d),
        crate::tolerances::SINGULARITY_TOL,
    )
    .ok_or_else(|| "2D arc start coincides with center".to_string())?;
    exact_rational_arc_3d(center_3d, plane.normal(), x_axis, r, signed_sweep).map(Some)
}

fn to_3d(plane: SketchPlane, p: [f64; 2]) -> [f64; 3] {
    let rec = plane.recipe();
    vec3::add(
        rec.origin,
        vec3::add(vec3::scale(rec.x_axis, p[0]), vec3::scale(rec.y_axis, p[1])),
    )
}
