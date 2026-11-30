// SPDX-License-Identifier: GPL-2.0-only
//! Transform (`sketch3d.transform`), path (`sketch3d.paths`), and profile (`sketch3d.profiles`) handlers.

use super::*;
use oblikovati_model::{
    history::RecipeReservations,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchArc, SpatialSketchHelix, SpatialSketchLine, SpatialSketchPoint,
        SpatialSketchRecipe,
    },
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: Transform3DArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Transform 3D Sketch Geometry",
            |snapshot, ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let selection = request.entities.as_deref().unwrap_or(&[]);
                validate_selection(&recipe, selection)?;
                let created = match request.op.as_str() {
                    "move" => {
                        let v = require_vec3(&request.vector, "vector")?;
                        translate_selection(&mut recipe, selection, v);
                        Vec::new()
                    }
                    "copy" => {
                        let v = require_vec3(&request.vector, "vector")?;
                        copy_selection(&mut recipe, ids, selection, v)?
                    }
                    "rotate" => {
                        let center = require_vec3(&request.center, "center")?;
                        let axis = vec3_opt(&request.axis, "axis", [0.0, 0.0, 1.0])?;
                        let angle = eval_angle_rad(snapshot, "angle", &request.angle)?;
                        rotate_selection(&mut recipe, selection, center, axis, angle)?;
                        Vec::new()
                    }
                    "delete" => {
                        delete_selection(&mut recipe, selection);
                        Vec::new()
                    }
                    other => {
                        return Err(Error(format!(
                            "sketch3d.transform: unknown op {other:?} (want move|copy|rotate|delete)"
                        )));
                    }
                };
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                let count = wire_count(entity_count(&updated))?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(Transform3DResult {
                    created: if created.is_empty() {
                        None
                    } else {
                        Some(created)
                    },
                    entity_count: count,
                })
            },
            |_snapshot, result| encode(&result),
        )
        .map_err(api_error)
}

fn require_vec3(values: &Option<Vec<f64>>, field: &str) -> Result<[f64; 3], Error> {
    let coords = values.as_deref().unwrap_or(&[]);
    let [x, y, z] = <[f64; 3]>::try_from(coords).map_err(|_| {
        Error(format!(
            "sketch3d.transform: {field} must be [x,y,z], got {} components",
            coords.len()
        ))
    })?;
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return Err(Error(format!("sketch3d.transform: {field} must be finite")));
    }
    Ok([x, y, z])
}

fn validate_selection(recipe: &SpatialSketchRecipe, selection: &[u64]) -> Result<(), Error> {
    for &id in selection {
        let eid = SketchEntityId(id);
        let exists = recipe.points.iter().any(|p| p.id == eid)
            || recipe.lines.iter().any(|l| l.id == eid)
            || recipe.arcs.iter().any(|a| a.id == eid)
            || recipe.splines.iter().any(|s| s.id == eid)
            || recipe.helices.iter().any(|h| h.id == eid)
            || recipe.equation_curves.iter().any(|e| e.id == eid);
        if !exists {
            return Err(Error(format!("sketch3d.transform: no entity with id {id}")));
        }
    }
    Ok(())
}

fn collect_point_ids(recipe: &SpatialSketchRecipe, selection: &[u64]) -> BTreeSet<SketchEntityId> {
    let mut pts = BTreeSet::new();
    for &raw in selection {
        let id = SketchEntityId(raw);
        if recipe.points.iter().any(|p| p.id == id) {
            pts.insert(id);
        }
        if let Some(l) = recipe.lines.iter().find(|l| l.id == id) {
            pts.insert(l.endpoints[0]);
            pts.insert(l.endpoints[1]);
        }
        if let Some(a) = recipe.arcs.iter().find(|a| a.id == id) {
            pts.insert(a.center);
            pts.insert(a.start);
            pts.insert(a.end);
        }
        if let Some(s) = recipe.splines.iter().find(|s| s.id == id) {
            pts.extend(s.control_vertices.iter().copied());
        }
    }
    pts
}

fn translate_selection(recipe: &mut SpatialSketchRecipe, selection: &[u64], delta: [f64; 3]) {
    let pts = collect_point_ids(recipe, selection);
    for pt in &mut recipe.points {
        if pts.contains(&pt.id) {
            pt.position[0] += delta[0];
            pt.position[1] += delta[1];
            pt.position[2] += delta[2];
        }
    }
    for helix in &mut recipe.helices {
        if selection.contains(&helix.id.0) {
            for p in [
                &mut helix.axis_start,
                &mut helix.axis_end,
                &mut helix.start_point,
            ] {
                p[0] += delta[0];
                p[1] += delta[1];
                p[2] += delta[2];
            }
        }
    }
}

fn copy_selection(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
    selection: &[u64],
    delta: [f64; 3],
) -> Result<Vec<u64>, Error> {
    let mut created = Vec::new();
    let mut pt_map: BTreeMap<SketchEntityId, SketchEntityId> = BTreeMap::new();
    let src_pts = collect_point_ids(recipe, selection);
    let existing_pts = recipe.points.clone();
    for pid in src_pts {
        if let Some(src) = existing_pts.iter().find(|p| p.id == pid) {
            let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
            recipe.points.push(SpatialSketchPoint {
                id: new_id,
                position: [
                    src.position[0] + delta[0],
                    src.position[1] + delta[1],
                    src.position[2] + delta[2],
                ],
            });
            pt_map.insert(pid, new_id);
            if selection.contains(&pid.0) {
                created.push(new_id.0);
            }
        }
    }
    let existing_lines = recipe.lines.clone();
    for line in &existing_lines {
        if selection.contains(&line.id.0)
            && let (Some(&a), Some(&b)) = (
                pt_map.get(&line.endpoints[0]),
                pt_map.get(&line.endpoints[1]),
            )
        {
            let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
            recipe.lines.push(SpatialSketchLine {
                id: new_id,
                endpoints: [a, b],
                construction: line.construction,
            });
            created.push(new_id.0);
        }
    }
    let existing_arcs = recipe.arcs.clone();
    for arc in &existing_arcs {
        if selection.contains(&arc.id.0)
            && let (Some(&c), Some(&s), Some(&e)) = (
                pt_map.get(&arc.center),
                pt_map.get(&arc.start),
                pt_map.get(&arc.end),
            )
        {
            let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
            recipe.arcs.push(SpatialSketchArc {
                id: new_id,
                center: c,
                start: s,
                end: e,
                ..*arc
            });
            created.push(new_id.0);
        }
    }
    let existing_helices = recipe.helices.clone();
    for helix in &existing_helices {
        if selection.contains(&helix.id.0) {
            let new_id = ids.allocate_sketch_entity().map_err(api_error)?;
            let shift = |p: [f64; 3]| [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]];
            recipe.helices.push(SpatialSketchHelix {
                id: new_id,
                axis_start: shift(helix.axis_start),
                axis_end: shift(helix.axis_end),
                start_point: shift(helix.start_point),
                endpoints: None,
                ..*helix
            });
            created.push(new_id.0);
        }
    }
    Ok(created)
}

fn rotate_selection(
    recipe: &mut SpatialSketchRecipe,
    selection: &[u64],
    center: [f64; 3],
    axis: [f64; 3],
    angle: f64,
) -> Result<(), Error> {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len <= 1e-9 {
        return Err(Error(
            "sketch3d.transform: rotation axis must be nonzero".into(),
        ));
    }
    let u = [axis[0] / len, axis[1] / len, axis[2] / len];
    let rot_pt = |p: [f64; 3]| {
        let rel = [p[0] - center[0], p[1] - center[1], p[2] - center[2]];
        let r = rodrigues(rel, u, angle);
        [r[0] + center[0], r[1] + center[1], r[2] + center[2]]
    };
    let pts = collect_point_ids(recipe, selection);
    for pt in &mut recipe.points {
        if pts.contains(&pt.id) {
            pt.position = rot_pt(pt.position);
        }
    }
    for arc in &mut recipe.arcs {
        if selection.contains(&arc.id.0) {
            arc.normal = rodrigues(arc.normal, u, angle);
        }
    }
    for helix in &mut recipe.helices {
        if selection.contains(&helix.id.0) {
            helix.axis_start = rot_pt(helix.axis_start);
            helix.axis_end = rot_pt(helix.axis_end);
            helix.start_point = rot_pt(helix.start_point);
        }
    }
    Ok(())
}

fn rodrigues(v: [f64; 3], k: [f64; 3], theta: f64) -> [f64; 3] {
    let (s, c) = theta.sin_cos();
    let cross = [
        k[1] * v[2] - k[2] * v[1],
        k[2] * v[0] - k[0] * v[2],
        k[0] * v[1] - k[1] * v[0],
    ];
    let dot = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
    [
        v[0] * c + cross[0] * s + k[0] * dot * (1.0 - c),
        v[1] * c + cross[1] * s + k[1] * dot * (1.0 - c),
        v[2] * c + cross[2] * s + k[2] * dot * (1.0 - c),
    ]
}

fn delete_selection(recipe: &mut SpatialSketchRecipe, selection: &[u64]) {
    let mut removed: BTreeSet<SketchEntityId> =
        selection.iter().map(|&id| SketchEntityId(id)).collect();
    recipe.lines.retain(|l| {
        !removed.contains(&l.id)
            && !removed.contains(&l.endpoints[0])
            && !removed.contains(&l.endpoints[1])
    });
    recipe.arcs.retain(|a| {
        !removed.contains(&a.id)
            && !removed.contains(&a.center)
            && !removed.contains(&a.start)
            && !removed.contains(&a.end)
    });
    recipe.splines.retain(|s| {
        !removed.contains(&s.id) && !s.control_vertices.iter().any(|v| removed.contains(v))
    });
    recipe.helices.retain(|h| !removed.contains(&h.id));
    recipe.equation_curves.retain(|e| {
        !removed.contains(&e.id)
            && !removed.contains(&e.start_point)
            && !removed.contains(&e.end_point)
    });
    recipe.points.retain(|p| !removed.contains(&p.id));
    let alive: BTreeSet<SketchEntityId> = recipe
        .points
        .iter()
        .map(|p| p.id)
        .chain(recipe.lines.iter().map(|l| l.id))
        .chain(recipe.arcs.iter().map(|a| a.id))
        .chain(recipe.splines.iter().map(|s| s.id))
        .chain(recipe.helices.iter().map(|h| h.id))
        .chain(recipe.equation_curves.iter().map(|e| e.id))
        .collect();
    removed.clear();
    recipe.center_points.retain(|id| alive.contains(id));
    recipe
        .constraints
        .retain(|c| alive.contains(&c.point) && alive.contains(&c.curve));
    recipe.axis_constraints.retain(|c| alive.contains(&c.line));
    recipe.fix_constraints.retain(|c| alive.contains(&c.entity));
    recipe
        .colinear_constraints
        .retain(|c| alive.contains(&c.first_line) && alive.contains(&c.second_line));
    recipe
        .equal_constraints
        .retain(|c| alive.contains(&c.first_entity) && alive.contains(&c.second_entity));
    recipe
        .parallel_constraints
        .retain(|c| alive.contains(&c.first_line) && alive.contains(&c.second_line));
    recipe
        .perpendicular_constraints
        .retain(|c| alive.contains(&c.first_line) && alive.contains(&c.second_line));
    recipe
        .tangent_constraints
        .retain(|c| alive.contains(&c.spline) && alive.contains(&c.connected_curve));
    recipe
        .on_face_constraints
        .retain(|c| alive.contains(&c.point));
    recipe
        .smooth_constraints
        .retain(|c| alive.contains(&c.spline) && alive.contains(&c.connected_curve));
    recipe
        .length_annotations
        .retain(|a| alive.contains(&a.line));
    recipe.radius_annotations.retain(|a| alive.contains(&a.arc));
    recipe.dimensions.retain(|d| match d.kind {
        oblikovati_model::spatial_sketch::SpatialSketchDimensionKind::Length { line } => {
            alive.contains(&line)
        }
        oblikovati_model::spatial_sketch::SpatialSketchDimensionKind::Radius { arc } => {
            alive.contains(&arc)
        }
        oblikovati_model::spatial_sketch::SpatialSketchDimensionKind::Angle {
            first_line,
            second_line,
        } => alive.contains(&first_line) && alive.contains(&second_line),
    });
}
