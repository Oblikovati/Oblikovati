// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `sketch3d.editHelix`, `sketch3d.include`, `sketch3d.includeSketch`,
//! and `sketch3d.setSplineHandle`.
use super::*;
use oblikovati_model::{
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchHelix, SpatialSketchIncludedCurve, SpatialSketchPoint,
    },
};

pub(super) struct EditHelixExtras {
    clockwise_present: bool,
    start_angle: Option<serde_json::Value>,
}

pub(super) fn parse_edit_helix_extras(raw: &[u8]) -> Result<EditHelixExtras, Error> {
    let value: serde_json::Value =
        serde_json::from_slice(raw).map_err(|e| Error(format!("sketch3d.editHelix: {e}")))?;
    Ok(EditHelixExtras {
        clockwise_present: value.get("clockwise").is_some(),
        start_angle: value.get("startAngle").cloned(),
    })
}

fn eval_start_angle_extra(
    snapshot: &DocumentSnapshot,
    raw: &serde_json::Value,
) -> Result<Option<f64>, Error> {
    match raw {
        serde_json::Value::Null => Ok(None),
        serde_json::Value::Number(n) => {
            n.as_f64()
                .filter(|v| v.is_finite())
                .map(Some)
                .ok_or_else(|| {
                    Error(format!(
                        "sketch3d.editHelix startAngle {raw}: expected finite radians"
                    ))
                })
        }
        serde_json::Value::String(s) if s.trim().is_empty() => Ok(None),
        serde_json::Value::String(s) => eval_angle_rad(snapshot, "startAngle", s).map(Some),
        other => Err(Error(format!(
            "sketch3d.editHelix startAngle {other}: expected angle expression or radians"
        ))),
    }
}

pub(super) fn edit_helix<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: EditHelixArgs,
    extras: EditHelixExtras,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Edit Helix",
            |snapshot, _ids| apply_edit_helix(snapshot, &request, &extras),
            |_snapshot, view| encode(&view),
        )
        .map_err(api_error)
}

fn apply_edit_helix(
    snapshot: &mut DocumentSnapshot,
    request: &EditHelixArgs,
    extras: &EditHelixExtras,
) -> Result<HelixDefinitionView, Error> {
    let sketch = spatial_at(snapshot, request.sketch_index)?;
    let mut recipe = sketch.recipe();
    let mode = validate_helix_mode(&request.mode)?;
    let helix = find_helix_mut(&mut recipe.helices, request)?;
    apply_helix_dimensions(snapshot, helix, request, mode)?;
    apply_helix_orientation(snapshot, helix, request, extras)?;
    helix.validate().map_err(Error)?;
    let view = build_helix_view(helix, request, mode);
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    snapshot
        .sketches
        .replace_spatial(updated)
        .map_err(api_error)?;
    Ok(view)
}

fn find_helix_mut<'a>(
    helices: &'a mut [SpatialSketchHelix],
    request: &EditHelixArgs,
) -> Result<&'a mut SpatialSketchHelix, Error> {
    helices
        .iter_mut()
        .find(|h| h.id.0 == request.entity)
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.editHelix: entity {} is not a helix in 3D sketch {}",
                request.entity, request.sketch_index
            ))
        })
}

fn validate_helix_mode(raw: &str) -> Result<&str, Error> {
    match raw {
        "" => Ok("pitchRevolution"),
        "pitchRevolution" | "pitchHeight" | "revolutionHeight" | "spiral" => Ok(raw),
        other => Err(Error(format!(
            "sketch3d.editHelix: unknown helix mode {other:?} (want pitchRevolution|pitchHeight|revolutionHeight|spiral)"
        ))),
    }
}

fn apply_helix_dimensions(
    snapshot: &DocumentSnapshot,
    helix: &mut SpatialSketchHelix,
    request: &EditHelixArgs,
    mode: &str,
) -> Result<(), Error> {
    if !request.pitch.trim().is_empty() {
        helix.pitch = eval_length_cm(snapshot, "pitch", &request.pitch)?;
    }
    if request.revolutions > 0.0 {
        helix.revolutions = request.revolutions;
    }
    if !request.height.trim().is_empty() {
        let h = eval_length_cm(snapshot, "height", &request.height)?;
        apply_helix_height(helix, h, mode, request.revolutions)?;
    }
    Ok(())
}

fn apply_helix_height(
    helix: &mut SpatialSketchHelix,
    height_cm: f64,
    mode: &str,
    requested_revs: f64,
) -> Result<(), Error> {
    if height_cm <= 0.0 {
        return Err(Error("sketch3d.editHelix: height must be positive".into()));
    }
    match mode {
        "pitchHeight" => helix.revolutions = height_cm / helix.pitch.max(1e-9),
        "revolutionHeight" => helix.pitch = height_cm / helix.revolutions.max(1e-9),
        _ if requested_revs == 0.0 && helix.pitch > 0.0 => {
            helix.revolutions = height_cm / helix.pitch;
        }
        _ => {}
    }
    Ok(())
}

fn apply_helix_orientation(
    snapshot: &DocumentSnapshot,
    helix: &mut SpatialSketchHelix,
    request: &EditHelixArgs,
    extras: &EditHelixExtras,
) -> Result<(), Error> {
    if !request.taper.trim().is_empty() {
        helix.taper_radians = eval_angle_rad(snapshot, "taper", &request.taper)?;
    }
    if extras.clockwise_present || request.clockwise {
        helix.clockwise = request.clockwise;
    }
    if let Some(ref raw_angle) = extras.start_angle
        && let Some(rad) = eval_start_angle_extra(snapshot, raw_angle)?
    {
        helix.start_angle_radians = rad;
    }
    Ok(())
}

fn build_helix_view(
    helix: &SpatialSketchHelix,
    request: &EditHelixArgs,
    mode: &str,
) -> HelixDefinitionView {
    HelixDefinitionView {
        shape_kind: mode.into(),
        variable: request.rows.as_ref().is_some_and(|rows| !rows.is_empty()),
        pitch: helix.pitch,
        height: helix.pitch * helix.revolutions,
        revolutions: helix.revolutions,
        taper: helix.taper_radians,
        clockwise: helix.clockwise,
        rows: request.rows.clone(),
        start: request.start.clone(),
        end: request.end.clone(),
    }
}

pub(super) fn include<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn crate::PartTopologyAccess<O, W, F>>,
    request: IncludeSketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let brep_edges = super::surface_resolve::collect_brep_edge_segments(
        files,
        part_update,
        part_topology,
        document,
    );
    let refs = request.refs.unwrap_or_default();
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Include 3D Geometry",
            |snapshot, ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let mut created = Vec::new();
                let mut healthy = true;
                for reference in &refs {
                    match resolve_3d_ref(reference, &brep_edges) {
                        Some(Ref3D::Point(pos)) => {
                            let id = ids.allocate_sketch_entity().map_err(api_error)?;
                            recipe.points.push(SpatialSketchPoint { id, position: pos });
                            created.push(id.0);
                        }
                        Some(Ref3D::Segment(a, b)) => {
                            let p0 = ids.allocate_sketch_entity().map_err(api_error)?;
                            let p1 = ids.allocate_sketch_entity().map_err(api_error)?;
                            let cid = ids.allocate_sketch_entity().map_err(api_error)?;
                            recipe.points.push(SpatialSketchPoint {
                                id: p0,
                                position: a,
                            });
                            recipe.points.push(SpatialSketchPoint {
                                id: p1,
                                position: b,
                            });
                            recipe.included_curves.push(SpatialSketchIncludedCurve {
                                id: cid,
                                endpoints: [p0, p1],
                                samples: vec![a, b],
                                source_edge_key: reference.as_bytes().to_vec(),
                                link_broken: false,
                                construction: true,
                            });
                            created.push(cid.0);
                        }
                        None => {
                            healthy = false;
                        }
                    }
                }
                commit_included_curves(snapshot, &recipe, &created)?;
                Ok((created, healthy))
            },
            |_, result| encode_include_result(result),
        )
        .map_err(api_error)
}

fn commit_included_curves(
    snapshot: &mut oblikovati_model::history::DocumentSnapshot,
    recipe: &oblikovati_model::spatial_sketch::SpatialSketchRecipe,
    created: &[u64],
) -> Result<(), Error> {
    if !created.is_empty() {
        let updated = SpatialSketch::from_recipe(recipe).map_err(Error)?;
        snapshot
            .sketches
            .replace_spatial(updated)
            .map_err(api_error)?;
    }
    Ok(())
}

fn encode_include_result((created, healthy): (Vec<u64>, bool)) -> Result<Vec<u8>, Error> {
    encode(&IncludeSketch3DResult {
        created: if created.is_empty() {
            None
        } else {
            Some(created)
        },
        healthy,
    })
}

pub(super) fn include_sketch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: IncludeSketch2DArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let entity_ids = request.entity_i_ds.unwrap_or_default();
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Include 2D Sketch Into 3D Sketch",
            |snapshot, ids| {
                let target = spatial_at(snapshot, request.sketch_index)?;
                let source_id = crate::sketches::sketch_at(snapshot, request.source_sketch_index)?;
                let plane = snapshot
                    .resolve_sketch_plane(source_id)
                    .map_err(api_error)?;
                let source_geom = snapshot
                    .sketches
                    .get(source_id)
                    .map_err(api_error)?
                    .geometry()
                    .clone();
                let mut recipe = target.recipe();
                let mut created = Vec::new();
                let mut healthy = true;

                for raw_id in entity_ids {
                    let sid = SketchEntityId(raw_id);
                    if let Ok(pt) = source_geom.point(sid) {
                        let p3 = plane.to_model(pt.position).map_err(api_error)?;
                        let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
                        recipe.points.push(SpatialSketchPoint {
                            id: new_id,
                            position: p3,
                        });
                        created.push(new_id.0);
                    } else if let Some(line) = source_geom.lines().iter().find(|l| l.id == sid) {
                        let a2 = source_geom.point(line.endpoints[0]).map_err(api_error)?;
                        let b2 = source_geom.point(line.endpoints[1]).map_err(api_error)?;
                        let a3 = plane.to_model(a2.position).map_err(api_error)?;
                        let b3 = plane.to_model(b2.position).map_err(api_error)?;
                        let p0 = ids.allocate_sketch_entity().map_err(api_error)?;
                        let p1 = ids.allocate_sketch_entity().map_err(api_error)?;
                        let cid = ids.allocate_sketch_entity().map_err(api_error)?;
                        recipe.points.push(SpatialSketchPoint {
                            id: p0,
                            position: a3,
                        });
                        recipe.points.push(SpatialSketchPoint {
                            id: p1,
                            position: b3,
                        });
                        recipe.included_curves.push(SpatialSketchIncludedCurve {
                            id: cid,
                            endpoints: [p0, p1],
                            samples: vec![a3, b3],
                            source_edge_key: format!("sketch2d:{}:{}", source_id.0, raw_id)
                                .into_bytes(),
                            link_broken: false,
                            construction: source_geom.is_construction(sid).unwrap_or(false),
                        });
                        created.push(cid.0);
                    } else if let Some(circle) = source_geom.circles().iter().find(|c| c.id == sid)
                    {
                        let c2 = source_geom.point(circle.center).map_err(api_error)?;
                        let mut samples = Vec::with_capacity(33);
                        for i in 0..=32 {
                            let theta = std::f64::consts::TAU * (i as f64) / 32.0;
                            let p2 = [
                                c2.position[0] + circle.radius * theta.cos(),
                                c2.position[1] + circle.radius * theta.sin(),
                            ];
                            samples.push(plane.to_model(p2).map_err(api_error)?);
                        }
                        let p0 = ids.allocate_sketch_entity().map_err(api_error)?;
                        let p1 = ids.allocate_sketch_entity().map_err(api_error)?;
                        let cid = ids.allocate_sketch_entity().map_err(api_error)?;
                        recipe.points.push(SpatialSketchPoint {
                            id: p0,
                            position: samples[0],
                        });
                        recipe.points.push(SpatialSketchPoint {
                            id: p1,
                            position: samples[16],
                        });
                        recipe.included_curves.push(SpatialSketchIncludedCurve {
                            id: cid,
                            endpoints: [p0, p1],
                            samples,
                            source_edge_key: format!("sketch2d:{}:{}", source_id.0, raw_id)
                                .into_bytes(),
                            link_broken: false,
                            construction: source_geom.is_construction(sid).unwrap_or(false),
                        });
                        created.push(cid.0);
                    } else {
                        healthy = false;
                    }
                }
                commit_included_curves(snapshot, &recipe, &created)?;
                Ok((created, healthy))
            },
            |_, result| encode_include_result(result),
        )
        .map_err(api_error)
}

pub(super) fn set_spline_handle<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: SetSplineHandleArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = active_spatial_sketch(files, request.sketch_index)?;
    let spline = sketch
        .splines()
        .iter()
        .find(|s| s.id.0 == request.spline)
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.setSplineHandle: entity {} is not a spline in 3D sketch {}",
                request.spline, request.sketch_index
            ))
        })?;
    let fit_idx = usize::try_from(request.fit_point_index).ok();
    if fit_idx.is_none_or(|i| i >= spline.control_vertices.len()) {
        return Err(Error(format!(
            "sketch3d.setSplineHandle: fitPointIndex {} out of range (0..{})",
            request.fit_point_index,
            spline.control_vertices.len()
        )));
    }
    if !request.active {
        return encode(&SplineHandleInfo::default());
    }
    let tangent = match request.tangent.as_deref() {
        None | Some([]) => vec![1.0, 0.0, 0.0],
        Some(coords) if coords.len() == 3 && coords.iter().all(|v| v.is_finite()) => {
            let len =
                (coords[0] * coords[0] + coords[1] * coords[1] + coords[2] * coords[2]).sqrt();
            if len <= 1e-12 {
                return Err(Error(
                    "sketch3d.setSplineHandle: tangent vector must be nonzero".into(),
                ));
            }
            vec![coords[0] / len, coords[1] / len, coords[2] / len]
        }
        Some(coords) => {
            return Err(Error(format!(
                "a 3D spline handle tangent needs [x, y, z], got {} components",
                coords.len()
            )));
        }
    };
    let weight = if request.weight > 0.0 {
        request.weight
    } else {
        1.0
    };
    encode(&SplineHandleInfo {
        handle_id: request
            .spline
            .saturating_mul(1000)
            .saturating_add(request.fit_point_index as u64 + 1),
        tangent: Some(tangent),
        weight,
    })
}

enum Ref3D {
    Point([f64; 3]),
    Segment([f64; 3], [f64; 3]),
}

fn resolve_3d_ref(reference: &str, brep_edges: &[([f64; 3], [f64; 3])]) -> Option<Ref3D> {
    let trimmed = reference.trim();
    match trimmed {
        "origin/point/center" => return Some(Ref3D::Point([0.0, 0.0, 0.0])),
        "origin/axis/x" => return Some(Ref3D::Segment([0.0, 0.0, 0.0], [1.0, 0.0, 0.0])),
        "origin/axis/y" => return Some(Ref3D::Segment([0.0, 0.0, 0.0], [0.0, 1.0, 0.0])),
        "origin/axis/z" => return Some(Ref3D::Segment([0.0, 0.0, 0.0], [0.0, 0.0, 1.0])),
        _ => {}
    }
    if let Some(rest) = trimmed
        .strip_prefix("edge:")
        .or_else(|| trimmed.strip_prefix("edge/"))
    {
        let idx: usize = rest.parse().ok()?;
        let (a, b) = *brep_edges.get(idx)?;
        return Some(Ref3D::Segment(a, b));
    }
    let rest = trimmed
        .strip_prefix("vertex:")
        .or_else(|| trimmed.strip_prefix("vertex/"))?;
    let idx: usize = rest.parse().ok()?;
    let (a, b) = *brep_edges.get(idx / 2)?;
    Some(Ref3D::Point(if idx.is_multiple_of(2) { a } else { b }))
}
