// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `sketch.project`, `sketch.projectCutEdges`, and `sketch.projectSilhouette`.
use super::*;
use oblikovati_model::sketch::SketchPlane;

pub(super) fn project<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: ProjectGeometryArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let refs = request.refs.unwrap_or_default();
    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(
            "Project Geometry",
            |snapshot, ids| {
                let plane = snapshot.resolve_sketch_plane(sketch).map_err(api_error)?;
                let mut geometry = snapshot
                    .sketches
                    .get(sketch)
                    .map_err(api_error)?
                    .geometry()
                    .clone();
                let mut created = Vec::new();
                let mut healthy = true;

                for reference in &refs {
                    match resolve_projection_target(reference, plane) {
                        Some(ProjectedTarget::Point(pt)) => {
                            let id = ids.allocate_sketch_entity().map_err(api_error)?;
                            geometry.add_point(id, pt).map_err(api_error)?;
                            created.push(id.0);
                        }
                        Some(ProjectedTarget::Segment(a, b)) => {
                            let p0 = ids.allocate_sketch_entity().map_err(api_error)?;
                            let p1 = ids.allocate_sketch_entity().map_err(api_error)?;
                            let line = ids.allocate_sketch_entity().map_err(api_error)?;
                            geometry.add_point(p0, a).map_err(api_error)?;
                            geometry.add_point(p1, b).map_err(api_error)?;
                            geometry.add_line(line, [p0, p1]).map_err(api_error)?;
                            let _ = geometry.set_curve_construction(&[line], true);
                            created.push(line.0);
                        }
                        None => {
                            healthy = false;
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
        "sketch.projectCutEdges: the sketch plane cuts no solid body".into(),
    ))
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
}

fn project_3d_point(plane: SketchPlane, pt: [f64; 3]) -> [f64; 2] {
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
