// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for `sketch3d.addSurfaceCurve` (`intersection`, `silhouette`, `onFace`,
//! `projectToSurface`, and `offset`) backed by real geometric evaluation against any
//! Part `SurfaceBody`, `SolidBody`, or `WorkPlane`.

use super::surface_contour::{
    chain_segments, extract_boundary_fallback_segments, extract_silhouette_segments,
    extract_surface_intersection_segments, is_collinear, nearest_axis_direction, next_ordinal,
    point_pos, push_interpolation_spline, require_nonzero_vec3, sample_source_curve,
};
use super::surface_resolve::{resolve_face_target, resolve_plane_target};
use super::*;
use crate::{PartTopologyAccess, PartUpdateAccess};
use oblikovati_model::{
    spatial_sketch::{
        SpatialProjectFacePlane, SpatialProjectOutputMode, SpatialSketch, SpatialSketchCurveOnFace,
        SpatialSketchIntersectionCurve, SpatialSketchLine, SpatialSketchPoint,
        SpatialSketchProjectedCurve, SpatialSketchSilhouetteCurve,
    },
    vec3::{dot as dot3, sub as sub3},
};

pub(super) fn add<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    match request.kind.as_str() {
        "offset" => add_offset(files, document, request),
        "onFace" => add_on_face(files, part_update, part_topology, document, request),
        "projectToSurface" => {
            add_project_to_surface(files, part_update, part_topology, document, request)
        }
        "intersection" => add_intersection(files, part_update, part_topology, document, request),
        "silhouette" => add_silhouette(files, part_update, part_topology, document, request),
        other => Err(Error(format!(
            "sketch3d.addSurfaceCurve: unsupported kind {other:?} (want intersection|silhouette|onFace|projectToSurface|offset)"
        ))),
    }
}

fn add_on_face<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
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
    let surface = resolve_face_target(files, part_update, part_topology, document, &faces[0])?;
    let face_index = surface.face_index();
    let pts: Vec<[f64; 3]> = uv
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[u, v]| surface.eval_uv(u, v).0)
        .collect();
    commit_surface_curve(
        files,
        document,
        "Add 3D Curve On Face",
        &request.kind,
        |snapshot, ids| {
            let sketch = spatial_at(snapshot, request.sketch_index)?;
            let mut recipe = sketch.recipe();
            let mut fit_points = Vec::with_capacity(pts.len());
            for &position in &pts {
                let pid = ids.allocate_sketch_entity().map_err(api_error)?;
                recipe.points.push(SpatialSketchPoint { id: pid, position });
                fit_points.push(pid);
            }
            let cid = ids.allocate_sketch_entity().map_err(api_error)?;
            let ordinal = next_ordinal(recipe.curves_on_face.iter().map(|c| c.ordinal));
            recipe.curves_on_face.push(SpatialSketchCurveOnFace {
                id: cid,
                ordinal,
                face_index,
                fit_points,
                closed: false,
                link_broken: false,
                construction: false,
            });
            replace_spatial_recipe(snapshot, &recipe, cid)
        },
    )
}

fn replace_spatial_recipe(
    snapshot: &mut oblikovati_model::history::DocumentSnapshot,
    recipe: &oblikovati_model::spatial_sketch::SpatialSketchRecipe,
    cid: oblikovati_model::sketch::SketchEntityId,
) -> Result<u64, Error> {
    super::replace_spatial_recipe(snapshot, recipe)?;
    Ok(cid.0)
}

fn commit_surface_curve<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    label: &str,
    kind: &str,
    mutate: impl FnOnce(
        &mut oblikovati_model::history::DocumentSnapshot,
        &mut oblikovati_model::history::RecipeReservations<'_>,
    ) -> Result<u64, Error>,
) -> Result<Vec<u8>, Error> {
    let kind_owned = kind.to_owned();
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(label, mutate, move |_, entity_id| {
            encode(&AddSketch3DSurfaceCurveResult {
                entity_id,
                kind: kind_owned.clone(),
                healthy: true,
            })
        })
        .map_err(api_error)
}

fn add_project_to_surface<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let faces = request.face_refs.as_deref().unwrap_or_default();
    if faces.len() != 1 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: projectToSurface needs 1 face ref, got {}",
            faces.len()
        )));
    }
    let (mode, direction_vec, dir_enum) = match request.projection_type.as_str() {
        "" | "closestPoint" => (SpatialProjectOutputMode::ClosestPoint, None, None),
        "alongVector" => {
            let v = require_nonzero_vec3(request.project_direction.as_deref(), "projectDirection")?;
            (
                SpatialProjectOutputMode::AlongVector,
                Some(v),
                Some(nearest_axis_direction(v)),
            )
        }
        "wrap" => {
            if request.wrap_plane_ref.trim().is_empty() {
                return Err(Error(
                    "sketch3d.addSurfaceCurve: wrap projection needs wrapPlaneRef".into(),
                ));
            }
            (SpatialProjectOutputMode::WrapToSurface, None, None)
        }
        other => {
            return Err(Error(format!(
                "sketch3d.addSurfaceCurve: unknown projectionType {other:?} (want closestPoint|alongVector|wrap)"
            )));
        }
    };

    let (source_pts, source_is_line) = {
        let snapshot = files
            .workspace()
            .session(document)
            .map_err(api_error)?
            .snapshot();
        let sketch = spatial_at(snapshot, request.sketch_index)?;
        let is_line = sketch
            .lines()
            .iter()
            .any(|l| l.id.0 == request.source_entity_id);
        let sampled = sample_source_curve(sketch, request.source_entity_id, 16)?;
        (sampled, is_line)
    };
    let surface = resolve_face_target(files, part_update, part_topology, document, &faces[0])?;
    let mut projected = Vec::with_capacity(source_pts.len());
    for pt in source_pts {
        let proj_pt = if let Some(dir) = direction_vec {
            surface.project_along(pt, dir)?
        } else {
            surface.closest_point(pt).0
        };
        projected.push(proj_pt);
    }
    let (origin, x_axis, y_axis, normal) = surface.representative_frame();
    let face_plane = SpatialProjectFacePlane {
        face_index: surface.face_index(),
        origin,
        x_axis,
        y_axis,
        normal,
    };

    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Project 3D Curve To Surface",
            |snapshot, ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let entity_id = if source_is_line {
                    let cid = ids.allocate_sketch_entity().map_err(api_error)?;
                    let ordinal = next_ordinal(recipe.projected_curves.iter().map(|c| c.ordinal));
                    recipe.projected_curves.push(SpatialSketchProjectedCurve {
                        id: cid,
                        ordinal,
                        face: face_plane,
                        source_line: oblikovati_model::sketch::SketchEntityId(
                            request.source_entity_id,
                        ),
                        output_mode: mode,
                        direction: dir_enum,
                        projected_points: projected.clone(),
                    });
                    cid
                } else {
                    push_interpolation_spline(&mut recipe, ids, &projected)?
                };
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(entity_id.0)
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

fn add_intersection<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let faces = request.face_refs.as_deref().unwrap_or_default();
    let works = request.work_refs.as_deref().unwrap_or_default();
    if faces.len() + works.len() < 2 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: intersection needs at least 2 surface/plane refs, got {}",
            faces.len() + works.len()
        )));
    }
    let mut surfaces = Vec::with_capacity(faces.len() + works.len());
    for fref in faces {
        surfaces.push(resolve_face_target(
            files,
            part_update,
            part_topology,
            document,
            fref,
        )?);
    }
    if !works.is_empty() {
        let snapshot = files
            .workspace()
            .session(document)
            .map_err(api_error)?
            .snapshot()
            .clone();
        for wref in works {
            surfaces.push(resolve_plane_target(&snapshot, wref)?);
        }
    }
    let segments = extract_surface_intersection_segments(&surfaces[0], &surfaces[1]);
    let chain = chain_segments(&segments);
    if chain.len() < 2 {
        return Err(Error(
            "sketch3d.addSurfaceCurve: intersection produced no crossing between the two surfaces"
                .into(),
        ));
    }
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Add 3D Intersection Curve",
            |snapshot, ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let cid = if chain.len() == 2 || is_collinear(&chain) {
                    let a_id = ids.allocate_sketch_entity().map_err(api_error)?;
                    let b_id = ids.allocate_sketch_entity().map_err(api_error)?;
                    let c_id = ids.allocate_sketch_entity().map_err(api_error)?;
                    recipe.points.push(SpatialSketchPoint {
                        id: a_id,
                        position: chain[0],
                    });
                    recipe.points.push(SpatialSketchPoint {
                        id: b_id,
                        position: chain[chain.len() - 1],
                    });
                    recipe
                        .intersection_curves
                        .push(SpatialSketchIntersectionCurve {
                            id: c_id,
                            endpoints: [a_id, b_id],
                            construction: false,
                        });
                    c_id
                } else {
                    push_interpolation_spline(&mut recipe, ids, &chain)?
                };
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(cid.0)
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

fn add_silhouette<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
    request: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let faces = request.face_refs.as_deref().unwrap_or_default();
    if faces.len() != 1 {
        return Err(Error(format!(
            "sketch3d.addSurfaceCurve: silhouette needs 1 face ref, got {}",
            faces.len()
        )));
    }
    let view_dir = require_nonzero_vec3(request.view_dir.as_deref(), "viewDir")?;
    let surface = resolve_face_target(files, part_update, part_topology, document, &faces[0])?;
    let mut segments = extract_silhouette_segments(&surface, view_dir);
    if segments.is_empty() {
        segments = extract_boundary_fallback_segments(&surface);
    }
    if segments.is_empty() {
        return Err(Error(
            "sketch3d.addSurfaceCurve: silhouette found no silhouette curve for viewDir".into(),
        ));
    }
    let body_name = surface.body_name().to_string();
    let dir_label = format!(
        "[{:.3}, {:.3}, {:.3}]",
        view_dir[0], view_dir[1], view_dir[2]
    );
    commit_surface_curve(
        files,
        document,
        "Add 3D Silhouette Curve",
        &request.kind,
        |snapshot, ids| {
            let sketch = spatial_at(snapshot, request.sketch_index)?;
            let mut recipe = sketch.recipe();
            let cid = ids.allocate_sketch_entity().map_err(api_error)?;
            let ordinal = next_ordinal(recipe.silhouette_curves.iter().map(|c| c.ordinal));
            recipe.silhouette_curves.push(SpatialSketchSilhouetteCurve {
                id: cid,
                ordinal,
                body_name: body_name.clone(),
                direction_label: dir_label.clone(),
                direction: view_dir,
                exclude_straight_faces: false,
                exclude_internal_faces: false,
                excluded_faces: Vec::new(),
                segments: segments.clone(),
                construction: false,
            });
            replace_spatial_recipe(snapshot, &recipe, cid)
        },
    )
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
                let p0 = point_pos(&recipe.points, line.endpoints[0])?;
                let p1 = point_pos(&recipe.points, line.endpoints[1])?;
                let dir = sub3(p1, p0);
                let side = [
                    normal[1] * dir[2] - normal[2] * dir[1],
                    normal[2] * dir[0] - normal[0] * dir[2],
                    normal[0] * dir[1] - normal[1] * dir[0],
                ];
                let side_len = dot3(side, side).sqrt();
                const PARALLEL_CROSS_EPS: f64 = 1e-12; // tol:numeric cross-product norm threshold for parallel normal
                if side_len <= PARALLEL_CROSS_EPS {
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
