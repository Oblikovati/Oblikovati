// SPDX-License-Identifier: GPL-2.0-only
//! `sketch.projectSilhouette`: the exact outline of a body or a face as sketch curves (#4397).
//!
//! The host computes the outline from the B-rep on the plane of the sketch. This module only makes
//! the sketch curves, thus a line stays a line and a circle stays a circle.

use super::{
    SketchWireContext, decode_args, encode_reply, geometry_ops::ground_projected_batch,
    projection_curves::insert_shape, resolve_sketch_id,
};
use crate::{
    DocumentSketchId,
    document_sketch::{
        SketchGeometryProjection, SketchProjectionSource, projected_shape::ProjectedShape,
    },
    sketch::Sketch2D,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::PlanarCurve;

pub(super) fn project_silhouette(
    ctx: &mut SketchWireContext<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ProjectSilhouetteArgs = decode_args(METHOD_SKETCH_PROJECT_SILHOUETTE, request)?;
    let sketch = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    validate_silhouette_args(&args)?;
    let curves = host_outline(ctx, &args.face_ref)?;
    let created = apply_silhouette_curves(ctx, sketch, (&args, &curves))?;
    encode_reply(&ProjectGeometryResult {
        created: Some(created),
        healthy: true,
    })
}

fn apply_silhouette_curves(
    ctx: &mut SketchWireContext<'_>,
    sketch: DocumentSketchId,
    (args, curves): (&ProjectSilhouetteArgs, &[PlanarCurve]),
) -> Result<Vec<u64>, Error> {
    let placed = ctx.sketches.get(sketch).map_err(api_error)?;
    let mut geometry = placed.geometry().clone();
    let request = serde_json::to_string(args).map_err(api_error)?;
    let links = insert_silhouette_curves(ctx, &mut geometry, (&request, curves))?;
    let created = links.iter().map(|link| link.entity.0).collect();
    ctx.sketches
        .replace_geometry(sketch, geometry)
        .and_then(|()| ctx.sketches.append_geometry_projections(sketch, links))
        .map_err(api_error)?;
    Ok(created)
}

fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}

/// Each curve has the request and its position in the outline, thus it can follow the model.
fn insert_silhouette_curves(
    ctx: &mut SketchWireContext<'_>,
    geometry: &mut Sketch2D,
    (request, curves): (&str, &[PlanarCurve]),
) -> Result<Vec<SketchGeometryProjection>, Error> {
    let mut links = Vec::with_capacity(curves.len());
    for (index, curve) in (0_u32..).zip(curves) {
        let source = SketchProjectionSource::Silhouette {
            request: request.to_owned(),
            index,
            count: curves.len() as u32,
        };
        let made = insert_shape(ctx, geometry, ProjectedShape::of_outline(curve))?;
        ground_projected_batch(ctx.allocator, geometry, &made, &source, &mut links)?;
    }
    mark_construction(geometry, &links)?;
    Ok(links)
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

fn mark_construction(
    geometry: &mut Sketch2D,
    links: &[SketchGeometryProjection],
) -> Result<(), Error> {
    let ids: Vec<_> = links.iter().map(|link| link.entity).collect();
    let marked = geometry.set_curve_construction(&ids, true);
    marked.map(drop).map_err(|cause| {
        Error(format!(
            "silhouette curves {ids:?}: set construction: {cause}"
        ))
    })
}
