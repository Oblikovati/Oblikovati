// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `sketch3d.addSurfaceCurve` (`intersection`, `silhouette`, `onFace`,
//! `projectToSurface`, and `offset`).
use super::*;
use oblikovati_model::spatial_sketch::{SpatialSketch, SpatialSketchLine, SpatialSketchPoint};

pub(super) fn add<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    match request.kind.as_str() {
        "offset" => add_offset(files, document, request),
        "onFace" => {
            let _ = spatial_at(
                files
                    .workspace()
                    .session(document)
                    .map_err(api_error)?
                    .snapshot(),
                request.sketch_index,
            )?;
            let faces = request.face_refs.as_deref().unwrap_or_default();
            if faces.len() != 1 {
                return Err(Error(format!(
                    "sketch3d.addSurfaceCurve: onFace needs 1 face ref, got {}",
                    faces.len()
                )));
            }
            let uv = request.uv.as_deref().unwrap_or_default();
            if uv.len() < 4 || !uv.len().is_multiple_of(2) || !uv.iter().all(|v| v.is_finite()) {
                return Err(Error(format!(
                    "sketch3d.addSurfaceCurve: onFace uv needs an even count >= 4, got {}",
                    uv.len()
                )));
            }
            encode(&AddSketch3DSurfaceCurveResult {
                entity_id: 0,
                kind: request.kind,
                healthy: false,
            })
        }
        "projectToSurface" => {
            let snapshot = files
                .workspace()
                .session(document)
                .map_err(api_error)?
                .snapshot();
            let sketch = spatial_at(snapshot, request.sketch_index)?;
            let faces = request.face_refs.as_deref().unwrap_or_default();
            if faces.len() != 1 {
                return Err(Error(format!(
                    "sketch3d.addSurfaceCurve: projectToSurface needs 1 face ref, got {}",
                    faces.len()
                )));
            }
            require_source_curve(sketch, request.source_entity_id)?;
            match request.projection_type.as_str() {
                "" | "closestPoint" => {}
                "alongVector" => {
                    let _ = require_nonzero_vec3(
                        request.project_direction.as_deref(),
                        "projectDirection",
                    )?;
                }
                "wrap" => {
                    if request.wrap_plane_ref.trim().is_empty() {
                        return Err(Error(
                            "sketch3d.addSurfaceCurve: wrap projection needs wrapPlaneRef".into(),
                        ));
                    }
                }
                other => {
                    return Err(Error(format!(
                        "sketch3d.addSurfaceCurve: unknown projectionType {other:?} (want closestPoint|alongVector|wrap)"
                    )));
                }
            }
            encode(&AddSketch3DSurfaceCurveResult {
                entity_id: 0,
                kind: request.kind,
                healthy: false,
            })
        }
        "intersection" => {
            let _ = spatial_at(
                files
                    .workspace()
                    .session(document)
                    .map_err(api_error)?
                    .snapshot(),
                request.sketch_index,
            )?;
            let faces = request.face_refs.as_deref().unwrap_or_default();
            let works = request.work_refs.as_deref().unwrap_or_default();
            if faces.len() + works.len() < 2 {
                return Err(Error(format!(
                    "sketch3d.addSurfaceCurve: intersection needs at least 2 surface/plane refs, got {}",
                    faces.len() + works.len()
                )));
            }
            encode(&AddSketch3DSurfaceCurveResult {
                entity_id: 0,
                kind: request.kind,
                healthy: false,
            })
        }
        "silhouette" => {
            let _ = spatial_at(
                files
                    .workspace()
                    .session(document)
                    .map_err(api_error)?
                    .snapshot(),
                request.sketch_index,
            )?;
            let faces = request.face_refs.as_deref().unwrap_or_default();
            if faces.len() != 1 {
                return Err(Error(format!(
                    "sketch3d.addSurfaceCurve: silhouette needs 1 face ref, got {}",
                    faces.len()
                )));
            }
            let _ = require_nonzero_vec3(request.view_dir.as_deref(), "viewDir")?;
            encode(&AddSketch3DSurfaceCurveResult {
                entity_id: 0,
                kind: request.kind,
                healthy: false,
            })
        }
        other => Err(Error(format!(
            "sketch3d.addSurfaceCurve: unsupported kind {other:?} (want intersection|silhouette|onFace|projectToSurface|offset)"
        ))),
    }
}

fn add_offset<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let normal = require_nonzero_vec3(request.normal.as_deref(), "normal")?;
    let dist = request.offset_distance;
    if !dist.is_finite() {
        return Err(Error(
            "sketch3d.addSurfaceCurve: offsetDistance must be finite".into(),
        ));
    }
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Offset 3D Curve",
            |snapshot, ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let line = recipe
                    .lines
                    .iter()
                    .find(|l| l.id.0 == request.source_entity_id)
                    .copied()
                    .ok_or_else(|| {
                        Error(format!(
                            "sketch3d.addSurfaceCurve: source entity {} is not a 3D line in sketch {}",
                            request.source_entity_id, request.sketch_index
                        ))
                    })?;
                let p0 = recipe
                    .points
                    .iter()
                    .find(|p| p.id == line.endpoints[0])
                    .map(|p| p.position)
                    .ok_or_else(|| Error("sketch3d.addSurfaceCurve: missing line start".into()))?;
                let p1 = recipe
                    .points
                    .iter()
                    .find(|p| p.id == line.endpoints[1])
                    .map(|p| p.position)
                    .ok_or_else(|| Error("sketch3d.addSurfaceCurve: missing line end".into()))?;
                let dir = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
                let side = [
                    normal[1] * dir[2] - normal[2] * dir[1],
                    normal[2] * dir[0] - normal[0] * dir[2],
                    normal[0] * dir[1] - normal[1] * dir[0],
                ];
                let side_len = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
                if side_len <= 1e-12 {
                    return Err(Error(
                        "sketch3d.addSurfaceCurve: offset normal is parallel to source line".into(),
                    ));
                }
                let shift = [
                    side[0] / side_len * dist,
                    side[1] / side_len * dist,
                    side[2] / side_len * dist,
                ];
                let a_id = ids.allocate_sketch_entity().map_err(api_error)?;
                let b_id = ids.allocate_sketch_entity().map_err(api_error)?;
                let l_id = ids.allocate_sketch_entity().map_err(api_error)?;
                recipe.points.push(SpatialSketchPoint {
                    id: a_id,
                    position: [p0[0] + shift[0], p0[1] + shift[1], p0[2] + shift[2]],
                });
                recipe.points.push(SpatialSketchPoint {
                    id: b_id,
                    position: [p1[0] + shift[0], p1[1] + shift[1], p1[2] + shift[2]],
                });
                recipe.lines.push(SpatialSketchLine {
                    id: l_id,
                    endpoints: [a_id, b_id],
                    construction: line.construction,
                });
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(l_id.0)
            },
            |_, entity_id| {
                encode(&AddSketch3DSurfaceCurveResult {
                    entity_id,
                    kind: request.kind.clone(),
                    healthy: true,
                })
            },
        )
        .map_err(api_error)
}

fn require_source_curve(sketch: &SpatialSketch, entity_id: u64) -> Result<(), Error> {
    let found = sketch.lines().iter().any(|l| l.id.0 == entity_id)
        || sketch.arcs().iter().any(|a| a.id.0 == entity_id)
        || sketch.splines().iter().any(|s| s.id.0 == entity_id)
        || sketch.helices().iter().any(|h| h.id.0 == entity_id)
        || sketch.included_curves().iter().any(|c| c.id.0 == entity_id);
    if !found {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: source entity {entity_id} not found in 3D sketch"
        )));
    }
    Ok(())
}

fn require_nonzero_vec3(raw: Option<&[f64]>, label: &str) -> Result<[f64; 3], Error> {
    let coords = raw.ok_or_else(|| {
        Error(format!(
            "sketch3d.addSurfaceCurve: {label} must be [x, y, z]"
        ))
    })?;
    let [x, y, z] = <[f64; 3]>::try_from(coords).map_err(|_| {
        Error(format!(
            "sketch3d.addSurfaceCurve: {label} must be [x, y, z], got {}",
            coords.len()
        ))
    })?;
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: {label} must be finite"
        )));
    }
    let len = (x * x + y * y + z * z).sqrt();
    if len <= 1e-12 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: {label} must be nonzero"
        )));
    }
    Ok([x / len, y / len, z / len])
}
