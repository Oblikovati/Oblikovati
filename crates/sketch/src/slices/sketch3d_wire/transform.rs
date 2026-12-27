// SPDX-License-Identifier: GPL-2.0-only
//! Transform (`sketch3d.transform`) handler for 3D sketches (`move`, `copy`, `rotate`, `delete`).

use super::*;
use crate::{
    spatial_sketch::{SpatialSketchLine, SpatialSketchPoint, SpatialSketchRecipe},
    tolerances::PARAMETRIC_TOL,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn apply(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    request: Transform3DArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let selection = request.entities.as_deref().unwrap_or(&[]);
    validate_selection(&recipe, selection)?;
    let created = apply_transform_op(params, &mut recipe, ids, selection, &request)?;
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    let count = wire_count(entity_count(&updated))?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&Transform3DResult {
        created: (!created.is_empty()).then_some(created),
        entity_count: count,
    })
}

fn apply_transform_op(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    selection: &[u64],
    request: &Transform3DArgs,
) -> Result<Vec<u64>, Error> {
    match request.op.as_str() {
        "move" => run_move_op(recipe, selection, request),
        "copy" => run_copy_op(recipe, ids, selection, request),
        "rotate" => run_rotate_op(params, recipe, selection, request),
        "delete" => run_delete_op(recipe, selection),
        other => Err(Error(format!(
            "sketch3d.transform: unknown op {other:?} (want move|copy|rotate|delete)"
        ))),
    }
}

fn run_copy_op(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    selection: &[u64],
    request: &Transform3DArgs,
) -> Result<Vec<u64>, Error> {
    let v = require_vec3(&request.vector, "vector")?;
    copy_selection(recipe, ids, selection, v)
}

fn run_delete_op(recipe: &mut SpatialSketchRecipe, selection: &[u64]) -> Result<Vec<u64>, Error> {
    delete_selection(recipe, selection);
    Ok(Vec::new())
}

fn run_move_op(
    recipe: &mut SpatialSketchRecipe,
    selection: &[u64],
    request: &Transform3DArgs,
) -> Result<Vec<u64>, Error> {
    translate_selection(recipe, selection, require_vec3(&request.vector, "vector")?);
    Ok(Vec::new())
}

fn run_rotate_op(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    selection: &[u64],
    request: &Transform3DArgs,
) -> Result<Vec<u64>, Error> {
    let center = require_vec3(&request.center, "center")?;
    let axis = vec3_opt(&request.axis, "axis", [0.0, 0.0, 1.0])?;
    let angle = eval_angle_rad(params, "angle", &request.angle)?;
    rotate_selection(recipe, selection, center, axis, angle)?;
    Ok(Vec::new())
}

fn require_vec3(values: &Option<Vec<f64>>, field: &str) -> Result<[f64; 3], Error> {
    let coords = values.as_deref().unwrap_or(&[]);
    parse_finite_vec3(coords, field)
}

fn validate_selection(recipe: &SpatialSketchRecipe, selection: &[u64]) -> Result<(), Error> {
    for &id in selection {
        let eid = SketchEntityId(id);
        let exists = recipe.points.iter().any(|p| p.id == eid)
            || recipe.lines.iter().any(|l| l.id == eid)
            || recipe.arcs.iter().any(|a| a.id == eid)
            || recipe.circles.iter().any(|c| c.id == eid)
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
    let sel: BTreeSet<SketchEntityId> = selection.iter().map(|&id| SketchEntityId(id)).collect();
    let mut pts: BTreeSet<SketchEntityId> = recipe
        .points
        .iter()
        .filter(|p| sel.contains(&p.id))
        .map(|p| p.id)
        .collect();
    for l in recipe.lines.iter().filter(|l| sel.contains(&l.id)) {
        pts.extend(l.endpoints);
    }
    for a in recipe.arcs.iter().filter(|a| sel.contains(&a.id)) {
        pts.extend([a.center, a.start, a.end]);
    }
    for s in recipe.splines.iter().filter(|s| sel.contains(&s.id)) {
        pts.extend(&s.control_vertices);
    }
    pts
}

fn translate_selection(recipe: &mut SpatialSketchRecipe, selection: &[u64], v: [f64; 3]) {
    let pts = collect_point_ids(recipe, selection);
    for p in recipe.points.iter_mut().filter(|p| pts.contains(&p.id)) {
        p.position = add3(p.position, v);
    }
    let sel: BTreeSet<SketchEntityId> = selection.iter().map(|&id| SketchEntityId(id)).collect();
    for c in recipe.circles.iter_mut().filter(|c| sel.contains(&c.id)) {
        c.center = add3(c.center, v);
    }
    for h in recipe.helices.iter_mut().filter(|h| sel.contains(&h.id)) {
        h.axis_start = add3(h.axis_start, v);
        h.axis_end = add3(h.axis_end, v);
        h.start_point = add3(h.start_point, v);
    }
}

fn copy_selection(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    selection: &[u64],
    v: [f64; 3],
) -> Result<Vec<u64>, Error> {
    let pts = collect_point_ids(recipe, selection);
    let (pt_map, mut created) = copy_selected_points(recipe, ids, &pts, selection, v)?;
    copy_selected_lines(recipe, ids, &pt_map, selection, &mut created)?;
    copy_selected_circles(recipe, ids, selection, v, &mut created)?;
    Ok(created)
}

fn copy_selected_circles(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    selection: &[u64],
    v: [f64; 3],
    created: &mut Vec<u64>,
) -> Result<(), Error> {
    let orig = selected_circles(&recipe.circles, selection);
    for mut circle in orig {
        circle.id = alloc_entity_id(ids)?;
        circle.center = add3(circle.center, v);
        created.push(circle.id.0);
        recipe.circles.push(circle);
    }
    Ok(())
}

fn selected_circles(
    circles: &[crate::spatial_sketch::SpatialSketchCircle],
    selection: &[u64],
) -> Vec<crate::spatial_sketch::SpatialSketchCircle> {
    circles
        .iter()
        .copied()
        .filter(|c| selection.contains(&c.id.0))
        .collect()
}

fn copy_selected_points(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    pts: &BTreeSet<SketchEntityId>,
    selection: &[u64],
    v: [f64; 3],
) -> Result<(BTreeMap<SketchEntityId, SketchEntityId>, Vec<u64>), Error> {
    let (mut pt_map, mut created) = (BTreeMap::new(), Vec::new());
    for p in selected_points(&recipe.points, pts) {
        let nid = push_translated_point(recipe, ids, p.position, v)?;
        pt_map.insert(p.id, nid);
        if selection.contains(&p.id.0) {
            created.push(nid.0);
        }
    }
    Ok((pt_map, created))
}

fn selected_points(
    points: &[SpatialSketchPoint],
    pts: &BTreeSet<SketchEntityId>,
) -> Vec<SpatialSketchPoint> {
    points
        .iter()
        .copied()
        .filter(|p| pts.contains(&p.id))
        .collect()
}

fn push_translated_point(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    pos: [f64; 3],
    v: [f64; 3],
) -> Result<SketchEntityId, Error> {
    let id = alloc_entity_id(ids)?;
    recipe.points.push(SpatialSketchPoint {
        id,
        position: add3(pos, v),
    });
    Ok(id)
}

fn copy_selected_lines(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    pt_map: &BTreeMap<SketchEntityId, SketchEntityId>,
    selection: &[u64],
    created: &mut Vec<u64>,
) -> Result<(), Error> {
    let orig: Vec<SpatialSketchLine> = recipe
        .lines
        .iter()
        .filter(|l| selection.contains(&l.id.0))
        .copied()
        .collect();
    for l in orig {
        let lid = push_copied_line(recipe, ids, pt_map, l)?;
        created.push(lid.0);
    }
    Ok(())
}

fn push_copied_line(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    pt_map: &BTreeMap<SketchEntityId, SketchEntityId>,
    line: SpatialSketchLine,
) -> Result<SketchEntityId, Error> {
    let lid = alloc_entity_id(ids)?;
    let endpoints = line
        .endpoints
        .map(|id| pt_map.get(&id).copied().unwrap_or(id));
    recipe.lines.push(SpatialSketchLine {
        id: lid,
        endpoints,
        construction: line.construction,
    });
    Ok(lid)
}

fn rotate_selection(
    recipe: &mut SpatialSketchRecipe,
    selection: &[u64],
    center: [f64; 3],
    axis: [f64; 3],
    angle: f64,
) -> Result<(), Error> {
    let k = normalize_rotate_axis(axis)?;
    let pts = collect_point_ids(recipe, selection);
    for p in recipe.points.iter_mut().filter(|p| pts.contains(&p.id)) {
        p.position = rodrigues_rotate(p.position, center, k, angle);
    }
    let sel: BTreeSet<_> = selection.iter().map(|&id| SketchEntityId(id)).collect();
    for c in recipe.circles.iter_mut().filter(|c| sel.contains(&c.id)) {
        c.center = rodrigues_rotate(c.center, center, k, angle);
        c.normal = rodrigues_rotate(c.normal, [0.0; 3], k, angle);
        c.x_axis = rodrigues_rotate(c.x_axis, [0.0; 3], k, angle);
    }
    Ok(())
}

fn normalize_rotate_axis(axis: [f64; 3]) -> Result<[f64; 3], Error> {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len <= PARAMETRIC_TOL {
        return Err(Error(format!(
            "sketch3d.transform: rotate axis {axis:?} has length {len} (expected nonzero [x,y,z])"
        )));
    }
    Ok([axis[0] / len, axis[1] / len, axis[2] / len])
}

fn rodrigues_rotate(p: [f64; 3], c: [f64; 3], k: [f64; 3], theta: f64) -> [f64; 3] {
    let v = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
    let (ct, st) = (theta.cos(), theta.sin());
    let dot = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
    let cross = [
        k[1] * v[2] - k[2] * v[1],
        k[2] * v[0] - k[0] * v[2],
        k[0] * v[1] - k[1] * v[0],
    ];
    [
        c[0] + v[0] * ct + cross[0] * st + k[0] * dot * (1.0 - ct),
        c[1] + v[1] * ct + cross[1] * st + k[1] * dot * (1.0 - ct),
        c[2] + v[2] * ct + cross[2] * st + k[2] * dot * (1.0 - ct),
    ]
}

fn delete_selection(recipe: &mut SpatialSketchRecipe, selection: &[u64]) {
    let sel: BTreeSet<SketchEntityId> = selection.iter().map(|&id| SketchEntityId(id)).collect();
    recipe.lines.retain(|l| {
        !sel.contains(&l.id) && !sel.contains(&l.endpoints[0]) && !sel.contains(&l.endpoints[1])
    });
    recipe.arcs.retain(|a| {
        !sel.contains(&a.id)
            && !sel.contains(&a.center)
            && !sel.contains(&a.start)
            && !sel.contains(&a.end)
    });
    recipe
        .splines
        .retain(|s| !sel.contains(&s.id) && !s.control_vertices.iter().any(|v| sel.contains(v)));
    recipe.circles.retain(|c| !sel.contains(&c.id));
    recipe.helices.retain(|h| !sel.contains(&h.id));
    recipe.equation_curves.retain(|e| !sel.contains(&e.id));
    recipe.points.retain(|p| !sel.contains(&p.id));
    retain_valid_constraints(recipe, &sel);
}

fn retain_valid_constraints(recipe: &mut SpatialSketchRecipe, sel: &BTreeSet<SketchEntityId>) {
    retain_basic_constraints(recipe, sel);
    retain_pair_constraints(recipe, sel);
    retain_valid_dimensions(recipe, sel);
}

fn retain_valid_dimensions(recipe: &mut SpatialSketchRecipe, sel: &BTreeSet<SketchEntityId>) {
    use crate::spatial_sketch::SpatialSketchDimensionKind as K;
    recipe.dimensions.retain(|d| match d.kind {
        K::Length { line } => !sel.contains(&line),
        K::Radius { arc } => !sel.contains(&arc),
        K::Angle {
            first_line,
            second_line,
        } => !sel.contains(&first_line) && !sel.contains(&second_line),
    });
}

fn retain_basic_constraints(recipe: &mut SpatialSketchRecipe, sel: &BTreeSet<SketchEntityId>) {
    recipe
        .constraints
        .retain(|c| !sel.contains(&c.point) && !sel.contains(&c.curve));
    recipe.axis_constraints.retain(|c| !sel.contains(&c.line));
    recipe.fix_constraints.retain(|c| !sel.contains(&c.entity));
    recipe
        .colinear_constraints
        .retain(|c| !sel.contains(&c.first_line) && !sel.contains(&c.second_line));
    recipe
        .equal_constraints
        .retain(|c| !sel.contains(&c.first_entity) && !sel.contains(&c.second_entity));
}

fn retain_pair_constraints(recipe: &mut SpatialSketchRecipe, sel: &BTreeSet<SketchEntityId>) {
    recipe
        .parallel_constraints
        .retain(|c| !sel.contains(&c.first_line) && !sel.contains(&c.second_line));
    recipe
        .perpendicular_constraints
        .retain(|c| !sel.contains(&c.first_line) && !sel.contains(&c.second_line));
    recipe
        .tangent_constraints
        .retain(|c| !sel.contains(&c.spline) && !sel.contains(&c.connected_curve));
    recipe
        .smooth_constraints
        .retain(|c| !sel.contains(&c.spline) && !sel.contains(&c.connected_curve));
    recipe
        .on_face_constraints
        .retain(|c| !sel.contains(&c.point));
    recipe.spline_handles.retain(|h| !sel.contains(&h.spline));
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
