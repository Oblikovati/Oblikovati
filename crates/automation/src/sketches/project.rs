// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `sketch.project`, `sketch.projectCutEdges`, and `sketch.projectSilhouette`.
use super::project_body::{ProjectedCurve2D, resolve_body_projection_curves};
use super::*;
use oblikovati_api::types::SPLINE_FIT_SMOOTH;
use oblikovati_model::sketch::{SketchPlane, SketchSpline2D, SketchSplineKind};

pub(super) fn project<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: ProjectGeometryArgs,
) -> Result<Vec<u8>, Error> {
    project_with_owner(files, None, request)
}

/// Project origin references, model edges, surface body boundaries, faces, or curves-on-surface
/// onto the active 2D sketch plane, creating associative sketch points, lines, or splines (#4248, #4261).
pub(crate) fn project_with_owner<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    mut owner: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: ProjectGeometryArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let refs = request.refs.unwrap_or_default();
    let plane = {
        if let Some(owner) = owner.as_deref_mut() {
            let _ = owner.ensure_part(files, document);
            let eval = owner.current_part(files, document).ok();
            let datums = eval.as_ref().map(|e| e.datum_evaluation());
            let snap = files
                .workspace()
                .session(document)
                .map_err(api_error)?
                .snapshot();
            match datums {
                Some(ref d) => snap
                    .resolve_sketch_plane_with_datums(sketch, d)
                    .or_else(|_| snap.resolve_sketch_plane(sketch))
                    .map_err(api_error)?,
                None => snap.resolve_sketch_plane(sketch).map_err(api_error)?,
            }
        } else {
            files
                .workspace()
                .session(document)
                .map_err(api_error)?
                .snapshot()
                .resolve_sketch_plane(sketch)
                .map_err(api_error)?
        }
    };
    let owner_ref: Option<&dyn crate::PartUpdateAccess<O, W, F>> =
        owner.map(|o| &*o as &dyn crate::PartUpdateAccess<O, W, F>);
    let mut resolved_targets = Vec::with_capacity(refs.len());
    for reference in &refs {
        if let Some(origin_target) = resolve_projection_target(reference, plane) {
            resolved_targets.push(vec![origin_target]);
        } else {
            let curves =
                resolve_body_projection_curves(files, owner_ref, document, plane, reference)?;
            let mapped: Vec<ProjectedTarget> = curves
                .into_iter()
                .map(|c| match c {
                    ProjectedCurve2D::Segment(a, b) => ProjectedTarget::Segment(a, b),
                    ProjectedCurve2D::Spline(pts) => ProjectedTarget::Spline(pts),
                })
                .collect();
            resolved_targets.push(mapped);
        }
    }
    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(
            "Project Geometry",
            |snapshot, ids| {
                let mut geometry = snapshot
                    .sketches
                    .get(sketch)
                    .map_err(api_error)?
                    .geometry()
                    .clone();
                let mut created = Vec::new();
                let mut healthy = true;

                for targets in &resolved_targets {
                    if targets.is_empty() {
                        healthy = false;
                        continue;
                    }
                    for target in targets {
                        match target {
                            ProjectedTarget::Point(pt) => {
                                let id = ids.allocate_sketch_entity().map_err(api_error)?;
                                geometry.add_point(id, *pt).map_err(api_error)?;
                                created.push(id.0);
                            }
                            ProjectedTarget::Segment(a, b) => {
                                let p0 = ids.allocate_sketch_entity().map_err(api_error)?;
                                let p1 = ids.allocate_sketch_entity().map_err(api_error)?;
                                let line = ids.allocate_sketch_entity().map_err(api_error)?;
                                geometry.add_point(p0, *a).map_err(api_error)?;
                                geometry.add_point(p1, *b).map_err(api_error)?;
                                geometry.add_line(line, [p0, p1]).map_err(api_error)?;
                                let _ = geometry.set_curve_construction(&[line], true);
                                created.push(line.0);
                            }
                            ProjectedTarget::Spline(pts) => {
                                let mut pids = Vec::with_capacity(pts.len());
                                for &pt in pts {
                                    let pid = ids.allocate_sketch_entity().map_err(api_error)?;
                                    geometry.add_point(pid, pt).map_err(api_error)?;
                                    pids.push(pid);
                                }
                                let spline_id = ids.allocate_sketch_entity().map_err(api_error)?;
                                let spline = SketchSpline2D::new(
                                    spline_id,
                                    pids,
                                    false,
                                    SketchSplineKind::Fit {
                                        method: SPLINE_FIT_SMOOTH,
                                    },
                                )
                                .map_err(api_error)?;
                                geometry.add_spline(spline).map_err(api_error)?;
                                let _ = geometry.set_curve_construction(&[spline_id], true);
                                created.push(spline_id.0);
                            }
                        }
                    }
                }
                if !created.is_empty() {
                    snapshot
                        .sketches
                        .replace_geometry(sketch, geometry)
                        .map_err(api_error)?;
                }
                Ok((created, healthy))
            },
            |_, (created, healthy)| {
                encode(&ProjectGeometryResult {
                    created: Some(created),
                    healthy,
                })
            },
        )
        .map_err(api_error)
}

pub(super) fn project_cut_edges<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: ProjectCutEdgesArgs,
) -> Result<Vec<u8>, Error> {
    let _ = active_sketch(files, request.sketch_index)?;
    Err(Error(
        "sketch.projectCutEdges: the sketch plane cuts no solid or surface body".into(),
    ))
}

/// Project exact plane-body section curves (solid and surface bodies) into the sketch (#4253, #4261).
pub(crate) fn project_cut_edges_with_owner<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    owner: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: ProjectCutEdgesArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let Some(owner) = owner else {
        return Err(Error(
            "sketch.projectCutEdges: the sketch plane cuts no solid or surface body".into(),
        ));
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let curves = collect_cut_edges_for_sketch(files, owner, document, sketch)?;
    if curves.is_empty() {
        return Err(Error(
            "sketch.projectCutEdges: the sketch plane cuts no solid or surface body".into(),
        ));
    }
    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(
            "Project Cut Edges",
            |snapshot, ids| {
                snapshot
                    .project_cut_edges_into_sketch(sketch, &curves, ids)
                    .map_err(api_error)
            },
            |_, created| {
                encode(&ProjectGeometryResult {
                    created: Some(created.into_iter().map(|id| id.0).collect()),
                    healthy: true,
                })
            },
        )
        .map_err(api_error)
}

/// Synchronize all associative `CutEdge` projections in `document` against current evaluated bodies.
pub(crate) fn sync_document_cut_edges<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
) -> Result<bool, Error> {
    let has_cut_edges = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot()
        .has_cut_edge_projections();
    if !has_cut_edges {
        return Ok(false);
    }
    owner.ensure_part(files, document).map_err(Error)?;
    let (datums, curves_by_sketch) = {
        let workspace = files.workspace();
        let session = workspace.session(document).map_err(api_error)?;
        let guid = workspace
            .identity(document)
            .map_err(api_error)?
            .internal_name;
        let evaluation = owner.current_part(files, document).map_err(Error)?;
        let datums = evaluation.datum_evaluation();
        let snapshot = session.snapshot();
        let mut by_sketch = std::collections::BTreeMap::new();
        for sk in snapshot.sketches.sketches() {
            let has_cut = sk.geometry_projections().iter().any(|p| {
                matches!(
                    p.source,
                    oblikovati_model::document_sketch::SketchProjectionSource::CutEdge { .. }
                )
            });
            if !has_cut {
                continue;
            }
            let Ok(plane) = snapshot
                .resolve_sketch_plane_with_datums(sk.id(), &datums)
                .or_else(|_| snapshot.resolve_sketch_plane(sk.id()))
            else {
                continue;
            };
            let mut out = Vec::new();
            for (feature, body) in evaluation.ordered_body_outputs() {
                let Ok(raw) = body.body_reference_key(session.history(), guid) else {
                    continue;
                };
                if !session.body_visible(&encode_hex(raw)) {
                    continue;
                }
                for curve in body
                    .section_curves_on_plane(session.history(), guid, plane)
                    .map_err(Error)?
                {
                    out.push((feature, to_model_cut_edge(curve)));
                }
            }
            by_sketch.insert(sk.id().0, out);
        }
        (datums, by_sketch)
    };
    let changed = files
        .commands(document)
        .map_err(api_error)?
        .run("Sync Cut Edges", |snapshot, ids| {
            snapshot
                .sync_cut_edge_projections_with_ids(Some(&datums), ids, |_, sketch_id, _| {
                    Ok(curves_by_sketch
                        .get(&sketch_id.0)
                        .cloned()
                        .unwrap_or_default())
                })
                .map_err(api_error)
        })
        .map_err(api_error)?;
    if changed {
        owner.ensure_part(files, document).map_err(Error)?;
    }
    Ok(changed)
}

fn collect_cut_edges_for_sketch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    sketch: DocumentSketchId,
) -> Result<
    Vec<(
        oblikovati_model::feature::FeatureId,
        oblikovati_model::document_sketch::CutEdgeCurve2D,
    )>,
    Error,
> {
    let workspace = files.workspace();
    let session = workspace.session(document).map_err(api_error)?;
    let guid = workspace
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let datums = evaluation.datum_evaluation();
    let plane = session
        .snapshot()
        .resolve_sketch_plane_with_datums(sketch, &datums)
        .or_else(|_| session.snapshot().resolve_sketch_plane(sketch))
        .map_err(api_error)?;
    let mut curves = Vec::new();
    for (feature, body) in evaluation.ordered_body_outputs() {
        let raw_key = body
            .body_reference_key(session.history(), guid)
            .map_err(Error)?;
        let body_key = encode_hex(raw_key);
        if !session.body_visible(&body_key) {
            continue;
        }
        for curve in body
            .section_curves_on_plane(session.history(), guid, plane)
            .map_err(Error)?
        {
            curves.push((feature, to_model_cut_edge(curve)));
        }
    }
    Ok(curves)
}

fn to_model_cut_edge(
    curve: oblikovati_martensite::CutEdgeCurve2D,
) -> oblikovati_model::document_sketch::CutEdgeCurve2D {
    match curve {
        oblikovati_martensite::CutEdgeCurve2D::Line { start, end } => {
            oblikovati_model::document_sketch::CutEdgeCurve2D::Line { start, end }
        }
        oblikovati_martensite::CutEdgeCurve2D::Circle { center, radius } => {
            oblikovati_model::document_sketch::CutEdgeCurve2D::Circle { center, radius }
        }
        oblikovati_martensite::CutEdgeCurve2D::Arc {
            center,
            start,
            end,
            counter_clockwise,
        } => oblikovati_model::document_sketch::CutEdgeCurve2D::Arc {
            center,
            start,
            end,
            counter_clockwise,
        },
    }
}

pub(super) fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn project_silhouette<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: ProjectSilhouetteArgs,
) -> Result<Vec<u8>, Error> {
    let _ = active_sketch(files, request.sketch_index)?;
    let prox = request.proximity_point.as_deref().ok_or_else(|| {
        Error("sketch.projectSilhouette: proximityPoint must be [x, y, z]".into())
    })?;
    if prox.len() != 3 || !prox.iter().all(|v| v.is_finite()) {
        return Err(Error(format!(
            "sketch.projectSilhouette: proximityPoint must be 3 finite numbers, got {}",
            prox.len()
        )));
    }
    Err(Error(format!(
        "sketch.projectSilhouette: face {:?} has no silhouette on the sketch plane",
        request.face_ref
    )))
}

enum ProjectedTarget {
    Point([f64; 2]),
    Segment([f64; 2], [f64; 2]),
    Spline(Vec<[f64; 2]>),
}

pub(super) fn project_3d_point(plane: SketchPlane, pt: [f64; 3]) -> [f64; 2] {
    let r = plane.recipe();
    let d = [
        pt[0] - r.origin[0],
        pt[1] - r.origin[1],
        pt[2] - r.origin[2],
    ];
    [dot3(d, r.x_axis), dot3(d, r.y_axis)]
}

fn resolve_projection_target(reference: &str, plane: SketchPlane) -> Option<ProjectedTarget> {
    match reference {
        "origin/point/center" => Some(ProjectedTarget::Point(project_3d_point(plane, [0.0; 3]))),
        "origin/axis/x" => project_axis(plane, [0.0; 3], [1.0, 0.0, 0.0]),
        "origin/axis/y" => project_axis(plane, [0.0; 3], [0.0, 1.0, 0.0]),
        "origin/axis/z" => project_axis(plane, [0.0; 3], [0.0, 0.0, 1.0]),
        "origin/plane/xy" => project_plane_intersection(plane, [0.0; 3], [0.0, 0.0, 1.0]),
        "origin/plane/xz" => project_plane_intersection(plane, [0.0; 3], [0.0, 1.0, 0.0]),
        "origin/plane/yz" => project_plane_intersection(plane, [0.0; 3], [1.0, 0.0, 0.0]),
        _ => None,
    }
}

fn project_axis(plane: SketchPlane, origin: [f64; 3], dir: [f64; 3]) -> Option<ProjectedTarget> {
    let p0 = project_3d_point(plane, origin);
    let p1 = project_3d_point(
        plane,
        [origin[0] + dir[0], origin[1] + dir[1], origin[2] + dir[2]],
    );
    let dx = p1[0] - p0[0];
    let dy = p1[1] - p0[1];
    let len = dx.hypot(dy);
    if len < 1e-9 {
        return Some(ProjectedTarget::Point(p0));
    }
    let ux = dx / len;
    let uy = dy / len;
    Some(ProjectedTarget::Segment(
        [p0[0] - ux, p0[1] - uy],
        [p0[0] + ux, p0[1] + uy],
    ))
}

fn project_plane_intersection(
    sketch_plane: SketchPlane,
    other_origin: [f64; 3],
    other_normal: [f64; 3],
) -> Option<ProjectedTarget> {
    let n1 = sketch_plane.normal();
    let dir = cross3(n1, other_normal);
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if len < 1e-9 {
        return None;
    }
    let u = [dir[0] / len, dir[1] / len, dir[2] / len];
    // Find a point on both planes: solve n1·p = d1, n2·p = d2, u·p = 0
    let d1 = dot3(n1, sketch_plane.recipe().origin);
    let d2 = dot3(other_normal, other_origin);
    let n1xn2 = dir;
    let denom = dot3(n1xn2, n1xn2);
    if denom < 1e-12 {
        return None;
    }
    let term1 = cross3(other_normal, n1xn2);
    let term2 = cross3(n1xn2, n1);
    let p_on_line = [
        (d1 * term1[0] + d2 * term2[0]) / denom,
        (d1 * term1[1] + d2 * term2[1]) / denom,
        (d1 * term1[2] + d2 * term2[2]) / denom,
    ];
    let a = project_3d_point(
        sketch_plane,
        [
            p_on_line[0] - u[0],
            p_on_line[1] - u[1],
            p_on_line[2] - u[2],
        ],
    );
    let b = project_3d_point(
        sketch_plane,
        [
            p_on_line[0] + u[0],
            p_on_line[1] + u[1],
            p_on_line[2] + u[2],
        ],
    );
    Some(ProjectedTarget::Segment(a, b))
}

use oblikovati_model::vec3::dot as dot3;

use oblikovati_model::vec3::cross as cross3;
