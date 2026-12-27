// SPDX-License-Identifier: GPL-2.0-only
//! `sketch.projectSilhouette`: the exact outline of a body or a face as sketch curves (#4397).
//!
//! The host computes the outline from the B-rep on the plane of the sketch. This module only makes
//! the sketch curves, thus a line stays a line and a circle stays a circle.

use super::{
    SketchWireContext, decode_args, encode_reply,
    projection_curves::{
        PROJ_COLLINEAR_TOL_CM, dist2, insert_arc, insert_circle, insert_ellipse,
        insert_line_or_point, insert_spline,
    },
    resolve_sketch_id,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchSplineKind};
use oblikovati_api::{Error, types::SPLINE_FIT_SMOOTH, wire::*};
use oblikovati_foundation::{PlanarArc, PlanarCurve};

// tol:geometric — chord error (cm) of the points that a spline interpolates on an elliptic arc.
const ELLIPSE_ARC_CHORD_CM: f64 = 1.0e-3;

pub(super) fn project_silhouette(
    ctx: &mut SketchWireContext<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ProjectSilhouetteArgs = decode_args(METHOD_SKETCH_PROJECT_SILHOUETTE, request)?;
    let sketch = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    validate_silhouette_args(&args)?;
    let curves = host_outline(ctx, &args.face_ref)?;
    let created = apply_silhouette_curves(ctx, sketch, &curves)?;
    encode_reply(&ProjectGeometryResult {
        created: Some(created),
        healthy: true,
    })
}

fn apply_silhouette_curves(
    ctx: &mut SketchWireContext<'_>,
    sketch: crate::DocumentSketchId,
    curves: &[PlanarCurve],
) -> Result<Vec<u64>, Error> {
    let mut geometry = ctx
        .sketches
        .get(sketch)
        .map_err(api_error)?
        .geometry()
        .clone();
    let created = insert_silhouette_curves(ctx, &mut geometry, curves)?;
    ctx.sketches
        .replace_geometry(sketch, geometry)
        .map_err(api_error)?;
    Ok(created)
}

fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}

fn insert_silhouette_curves(
    ctx: &mut SketchWireContext<'_>,
    geometry: &mut Sketch2D,
    curves: &[PlanarCurve],
) -> Result<Vec<u64>, Error> {
    let mut created = Vec::with_capacity(curves.len());
    for curve in curves {
        created.extend(insert_curve(ctx, geometry, curve)?);
    }
    mark_construction(geometry, &created)?;
    Ok(created)
}

fn validate_silhouette_args(args: &ProjectSilhouetteArgs) -> Result<(), Error> {
    if args.face_ref.trim().is_empty() {
        return Err(Error(format!(
            "faceRef {:?}: expected non-empty B-Rep face or body reference",
            args.face_ref
        )));
    }
    match args.proximity_point.as_deref() {
        None | Some([]) => Ok(()),
        Some(point @ ([_, _] | [_, _, _])) if point.iter().all(|v| v.is_finite()) => Ok(()),
        other => Err(Error(format!(
            "proximityPoint {other:?}: expected finite [x, y] or [x, y, z]"
        ))),
    }
}

fn host_outline(
    ctx: &mut SketchWireContext<'_>,
    face_ref: &str,
) -> Result<Vec<PlanarCurve>, Error> {
    let outline = ctx.host.silhouette.take().ok_or_else(|| {
        Error(format!(
            "faceRef {face_ref:?}: expected a host that evaluates the B-Rep of the part"
        ))
    })?;
    let curves = outline.map_err(Error)?;
    if curves.is_empty() {
        return Err(Error(format!(
            "faceRef {face_ref:?}: expected curved or angled B-Rep face/body with a silhouette on the sketch plane"
        )));
    }
    Ok(curves)
}

fn insert_curve(
    ctx: &mut SketchWireContext<'_>,
    geometry: &mut Sketch2D,
    curve: &PlanarCurve,
) -> Result<Vec<u64>, Error> {
    match curve {
        PlanarCurve::Segment { start, end } => insert_line_or_point(ctx, geometry, *start, *end),
        PlanarCurve::Arc(arc) => insert_conic(ctx, geometry, arc),
        PlanarCurve::Path(points) => insert_fit(ctx, geometry, points),
    }
}

fn insert_conic(
    ctx: &mut SketchWireContext<'_>,
    geometry: &mut Sketch2D,
    arc: &PlanarArc,
) -> Result<Vec<u64>, Error> {
    match (arc.is_circular(), arc.is_closed()) {
        (true, true) => insert_circle(ctx, geometry, arc.center, arc.radii[0]),
        (true, false) => {
            let ends = [arc.point_at(arc.start), arc.point_at(arc.end())];
            insert_arc(ctx, geometry, arc.center, ends[0], ends[1], arc.sweep > 0.0)
        }
        (false, true) => insert_ellipse(ctx, geometry, arc.center, arc.axis, arc.radii),
        // A sketch has no elliptic arc, thus a spline goes through exact points of the arc.
        (false, false) => {
            let points = PlanarCurve::Arc(*arc).display_points(ELLIPSE_ARC_CHORD_CM);
            insert_fit(ctx, geometry, &points)
        }
    }
}

fn insert_fit(
    ctx: &mut SketchWireContext<'_>,
    geometry: &mut Sketch2D,
    points: &[[f64; 2]],
) -> Result<Vec<u64>, Error> {
    let kind = SketchSplineKind::Fit {
        method: SPLINE_FIT_SMOOTH,
    };
    match points {
        [first, open @ .., last]
            if open.len() >= 2 && dist2(*first, *last) < PROJ_COLLINEAR_TOL_CM =>
        {
            insert_spline(ctx, geometry, &points[..points.len() - 1], true, kind)
        }
        _ => insert_spline(ctx, geometry, points, false, kind),
    }
}

fn mark_construction(geometry: &mut Sketch2D, created: &[u64]) -> Result<(), Error> {
    let ids: Vec<_> = created.iter().copied().map(SketchEntityId).collect();
    geometry
        .set_curve_construction(&ids, true)
        .map(|_| ())
        .map_err(|e| {
            Error(format!(
                "silhouette curves {created:?}: set construction: {e}"
            ))
        })
}
