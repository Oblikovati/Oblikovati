// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `sketch.edit`, `sketch.exitEdit`, `sketch.dependents`,
//! `sketch.setTextFont`, and `sketch.copyTo`.
use super::*;
use oblikovati_model::sketch::{SketchEllipse2D, SketchEntityId, SketchSpline2D};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(super) fn set_edit<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: SketchArgs,
    editing: bool,
) -> Result<Vec<u8>, Error> {
    let _ = active_sketch(files, request.sketch_index)?;
    encode(&EditSketchResult {
        sketch_index: request.sketch_index,
        editing,
    })
}

pub(super) fn dependents<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: SketchArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let mut out = Vec::new();
    for feature in snapshot.work_geometry.sketch_consumers(sketch) {
        out.push(SketchDependent {
            id: feature.id().0,
            name: feature.name().into(),
            kind: feature.definition().kind().into(),
        });
    }
    encode(&SketchDependentsResult {
        dependents: Some(out),
    })
}

pub(super) fn set_text_font<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: SetTextFontArgs,
) -> Result<Vec<u8>, Error> {
    let (document, sketch) = active_sketch(files, request.sketch_index)?;
    let entity = SketchEntityId(request.entity_id);
    let (resource, resolved_family) = if !request.path.trim().is_empty() {
        let path = Path::new(request.path.trim());
        let bytes = std::fs::read(path)
            .map_err(|cause| Error(format!("sketch.setTextFont: read {:?}: {cause}", path)))?;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("font")
            .to_string();
        let family = if request.family.trim().is_empty() {
            stem.clone()
        } else {
            request.family.trim().to_string()
        };
        let resource = format!("font:{stem}:{}", bytes.len());
        (resource, family)
    } else if !request.family.trim().is_empty() {
        let family = request.family.trim().to_string();
        let resource = format!("embedded:{family}");
        (resource, family)
    } else {
        return Err(Error(
            "sketch.setTextFont: need a font path (system) or family (embedded)".into(),
        ));
    };

    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(
            "Edit Text",
            |snapshot, _| {
                let placed = snapshot.sketches.get(sketch).map_err(api_error)?;
                let mut style = placed
                    .geometry()
                    .text(entity)
                    .map_err(api_error)?
                    .current_text_style(&snapshot.parameters);
                if !resolved_family.is_empty() {
                    style.family = resolved_family.clone();
                }
                snapshot
                    .edit_sketch_text(sketch, entity, style)
                    .map_err(api_error)?;
                Ok(())
            },
            |_, ()| {
                encode(&SetTextFontResult {
                    resource: resource.clone(),
                    family: resolved_family.clone(),
                })
            },
        )
        .map_err(api_error)
}

pub(super) fn copy_to<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: CopySketchArgs,
) -> Result<Vec<u8>, Error> {
    if request.source_index == request.target_index {
        return Err(Error(format!(
            "sketch.copyTo: source and target are the same sketch ({}) — use sketch.transform to copy within a sketch",
            request.source_index
        )));
    }
    let document = owner::active_sketch_host(files)?;
    let (source_id, target_id, offset) = {
        let session = files.workspace().session(document).map_err(api_error)?;
        let snapshot = session.snapshot();
        let source_id = sketch_at(snapshot, request.source_index)?;
        let target_id = sketch_at(snapshot, request.target_index)?;
        let offset = match request.position.as_deref() {
            None | Some([]) => [0.0, 0.0],
            Some(pos) => coordinates::working_pair(
                pos,
                snapshot.parameters.units().working_scale(),
                "sketch.copyTo position",
            )?,
        };
        (source_id, target_id, offset)
    };
    let requested_ids: Option<BTreeSet<u64>> = request
        .entity_i_ds
        .filter(|ids| !ids.is_empty())
        .map(|ids| ids.into_iter().collect());

    files
        .commands(document)
        .map_err(api_error)?
        .run_projected(
            "Copy Sketch Entities",
            |snapshot, ids| {
                let source_geom = snapshot
                    .sketches
                    .get(source_id)
                    .map_err(api_error)?
                    .geometry()
                    .clone();
                let mut target_geom = snapshot
                    .sketches
                    .get(target_id)
                    .map_err(api_error)?
                    .geometry()
                    .clone();
                if let Some(ref filter) = requested_ids {
                    for &id in filter {
                        let sid = SketchEntityId(id);
                        let exists = source_geom.points().iter().any(|p| p.id == sid)
                            || source_geom.lines().iter().any(|l| l.id == sid)
                            || source_geom.circles().iter().any(|c| c.id == sid)
                            || source_geom.arcs().iter().any(|a| a.id == sid)
                            || source_geom.ellipses().iter().any(|e| e.id() == sid)
                            || source_geom.splines().iter().any(|s| s.id() == sid);
                        if !exists {
                            return Err(Error(format!(
                                "sketch.copyTo: entity {id} is not in the source sketch"
                            )));
                        }
                    }
                }
                let wanted = |id: SketchEntityId| -> bool {
                    requested_ids.as_ref().is_none_or(|set| set.contains(&id.0))
                };
                let mut point_map: BTreeMap<SketchEntityId, SketchEntityId> = BTreeMap::new();
                let mut created: Vec<u64> = Vec::new();

                let mut ensure_point =
                    |src_pt_id: SketchEntityId,
                     target: &mut oblikovati_model::sketch::Sketch2D,
                     ids: &mut oblikovati_model::history::RecipeReservations<'_>|
                     -> Result<(SketchEntityId, bool), Error> {
                        if let Some(&mapped) = point_map.get(&src_pt_id) {
                            return Ok((mapped, false));
                        }
                        let src_pt = source_geom.point(src_pt_id).map_err(api_error)?;
                        let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
                        let pos = [
                            src_pt.position[0] + offset[0],
                            src_pt.position[1] + offset[1],
                        ];
                        target.add_point(new_id, pos).map_err(api_error)?;
                        point_map.insert(src_pt_id, new_id);
                        Ok((new_id, true))
                    };

                for pt in source_geom.points() {
                    if wanted(pt.id) {
                        let (new_id, fresh) = ensure_point(pt.id, &mut target_geom, ids)?;
                        if fresh {
                            created.push(new_id.0);
                        }
                    }
                }
                for line in source_geom.lines() {
                    if !wanted(line.id) {
                        continue;
                    }
                    let (a, _) = ensure_point(line.endpoints[0], &mut target_geom, ids)?;
                    let (b, _) = ensure_point(line.endpoints[1], &mut target_geom, ids)?;
                    let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
                    target_geom.add_line(new_id, [a, b]).map_err(api_error)?;
                    if source_geom.is_construction(line.id).unwrap_or(false) {
                        let _ = target_geom.set_curve_construction(&[new_id], true);
                    }
                    created.push(new_id.0);
                }
                for circle in source_geom.circles() {
                    if !wanted(circle.id) {
                        continue;
                    }
                    let (c, _) = ensure_point(circle.center, &mut target_geom, ids)?;
                    let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
                    target_geom
                        .add_circle(new_id, c, circle.radius)
                        .map_err(api_error)?;
                    if source_geom.is_construction(circle.id).unwrap_or(false) {
                        let _ = target_geom.set_curve_construction(&[new_id], true);
                    }
                    created.push(new_id.0);
                }
                for arc in source_geom.arcs() {
                    if !wanted(arc.id) {
                        continue;
                    }
                    let (c, _) = ensure_point(arc.center, &mut target_geom, ids)?;
                    let (s, _) = ensure_point(arc.start, &mut target_geom, ids)?;
                    let (e, _) = ensure_point(arc.end, &mut target_geom, ids)?;
                    let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
                    target_geom
                        .add_arc(new_id, c, [s, e], arc.counter_clockwise)
                        .map_err(api_error)?;
                    if source_geom.is_construction(arc.id).unwrap_or(false) {
                        let _ = target_geom.set_curve_construction(&[new_id], true);
                    }
                    created.push(new_id.0);
                }
                for ellipse in source_geom.ellipses() {
                    if !wanted(ellipse.id()) {
                        continue;
                    }
                    let (c, _) = ensure_point(ellipse.center(), &mut target_geom, ids)?;
                    let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
                    let copy =
                        SketchEllipse2D::new(new_id, c, ellipse.major_axis(), ellipse.radii())
                            .map_err(api_error)?;
                    target_geom.add_ellipse(copy).map_err(api_error)?;
                    if source_geom.is_construction(ellipse.id()).unwrap_or(false) {
                        let _ = target_geom.set_curve_construction(&[new_id], true);
                    }
                    created.push(new_id.0);
                }
                for spline in source_geom.splines() {
                    if !wanted(spline.id()) {
                        continue;
                    }
                    let mut pts = Vec::with_capacity(spline.points().len());
                    for &pid in spline.points() {
                        let (mapped, _) = ensure_point(pid, &mut target_geom, ids)?;
                        pts.push(mapped);
                    }
                    let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
                    let copy = SketchSpline2D::new(new_id, pts, spline.closed(), spline.kind())
                        .map_err(api_error)?;
                    target_geom.add_spline(copy).map_err(api_error)?;
                    if source_geom.is_construction(spline.id()).unwrap_or(false) {
                        let _ = target_geom.set_curve_construction(&[new_id], true);
                    }
                    created.push(new_id.0);
                }

                snapshot
                    .sketches
                    .replace_geometry(target_id, target_geom)
                    .map_err(api_error)?;
                Ok(created)
            },
            |_, created| {
                let count = wire_count(created.len())?;
                encode(&CopySketchResult {
                    created: Some(created),
                    count,
                })
            },
        )
        .map_err(api_error)
}
