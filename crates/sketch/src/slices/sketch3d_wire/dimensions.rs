// SPDX-License-Identifier: GPL-2.0-only
//! Dimensional constraint handlers (`sketch3d.dimensions`, `sketch3d.addDimension`, `sketch3d.driveDimension`).

use super::*;
use crate::spatial_sketch::{
    SpatialSketchDimension, SpatialSketchDimensionKind, SpatialSketchRecipe,
    connected_lines_shared_vertex_in, resize_arc_to_radius, resize_segment_to_length,
    rotate_connected_endpoint_to_angle,
};
use oblikovati_api::types::*;

pub(super) fn list(sketches: &DocumentSketches, request: Sketch3DArgs) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let dimensions = sketch
        .dimensions()
        .iter()
        .enumerate()
        .map(|(i, d)| dimension_info(i, d))
        .collect::<Result<Vec<_>, _>>()?;
    encode_reply(&ListDimensions3DResult {
        dimensions: Some(dimensions),
    })
}

fn dimension_info(index: usize, dim: &SpatialSketchDimension) -> Result<Dimension3DInfo, Error> {
    let (kind, expression, value) = format_dimension_value(dim);
    Ok(Dimension3DInfo {
        index: wire_count(index)?,
        kind: kind.to_owned(),
        name: dim.name.clone(),
        expression,
        value,
        driven: dim.driven,
    })
}

fn format_dimension_value(dim: &SpatialSketchDimension) -> (&'static str, String, f64) {
    match dim.kind {
        SpatialSketchDimensionKind::Length { .. } => (
            DIM3_D_LINE_LENGTH.0.as_ref(),
            format!("{} mm", dim.value),
            dim.value / 10.0,
        ),
        SpatialSketchDimensionKind::Radius { .. } => (
            DIM3_D_RADIUS.0.as_ref(),
            format!("{} mm", dim.value),
            dim.value / 10.0,
        ),
        SpatialSketchDimensionKind::Angle { .. } => (
            DIM3_D_TWO_LINE_ANGLE.0.as_ref(),
            format!("{} deg", dim.value),
            dim.value.to_radians(),
        ),
    }
}

pub(super) fn add(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    request: AddSketch3DDimensionArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let dim_id = alloc_entity_id(ids)?;
    let name = format!("d{}", recipe.dimensions.len());
    let (dim, wire_value) = build_dimension(params, &mut recipe, dim_id, name.clone(), &request)?;
    recipe.dimensions.push(dim);
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    let reply = added_dimension_reply(&updated, request.kind, name, wire_value)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&reply)
}

fn added_dimension_reply(
    updated: &SpatialSketch,
    kind: String,
    parameter: String,
    value: f64,
) -> Result<AddSketch3DDimensionResult, Error> {
    Ok(AddSketch3DDimensionResult {
        index: wire_count(updated.dimensions().len().saturating_sub(1))?,
        kind,
        parameter,
        value,
        dof: analyze_dof(updated)?.dof,
    })
}

fn build_dimension(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    name: String,
    request: &AddSketch3DDimensionArgs,
) -> Result<(SpatialSketchDimension, f64), Error> {
    let refs = request.entities.as_deref().unwrap_or(&[]);
    let (expr, driven) = unwrap_driven_expr(&request.expression);
    let (mut dim, wire_val) =
        dispatch_dimension(params, recipe, (id, name, &request.kind), (refs, expr))?;
    dim.driven = driven;
    Ok((dim, wire_val))
}

fn unwrap_driven_expr(raw: &str) -> (&str, bool) {
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .map_or((trimmed, false), |inner| (inner.trim(), true))
}

fn dispatch_dimension(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    (id, name, kind): (SketchEntityId, String, &str),
    (refs, expr): (&[u64], &str),
) -> Result<(SpatialSketchDimension, f64), Error> {
    let is_arc = refs.len() == 1 && recipe.arcs.iter().any(|a| a.id == SketchEntityId(refs[0]));
    if kind == DIM3_D_RADIUS.0.as_ref() || (kind == DIM3_D_LINE_LENGTH.0.as_ref() && is_arc) {
        build_radius_dim(params, recipe, id, name, refs, expr)
    } else if kind == DIM3_D_LINE_LENGTH.0.as_ref() {
        build_length_dim(params, recipe, id, name, refs, expr)
    } else if kind == DIM3_D_TWO_LINE_ANGLE.0.as_ref() {
        build_angle_dim(params, recipe, id, name, refs, expr)
    } else {
        Err(unsupported_dim_kind(kind))
    }
}

fn unsupported_dim_kind(kind: &str) -> Error {
    Error(format!(
        "sketch3d.addDimension: unsupported kind {kind:?} (expected lineLength|radius|twoLineAngle)"
    ))
}

fn new_dimension(
    id: SketchEntityId,
    name: String,
    kind: SpatialSketchDimensionKind,
    value: f64,
    text_position: [f64; 3],
) -> SpatialSketchDimension {
    SpatialSketchDimension {
        id,
        name,
        kind,
        value,
        driven: false,
        text_position,
    }
}

fn eval_positive_length(params: &ParameterSheet, kind: &str, expr: &str) -> Result<f64, Error> {
    let cm = eval_length_cm(params, "expression", expr)?;
    if !cm.is_finite() || cm <= 0.0 {
        return Err(Error(format!(
            "sketch3d.addDimension: {kind} must be positive, got {cm}"
        )));
    }
    Ok(cm)
}

fn require_dim_refs(kind: &str, refs: &[u64], expected: usize) -> Result<(), Error> {
    if refs.len() != expected {
        return Err(Error(format!(
            "sketch3d.addDimension: {kind} needs {expected} entity id(s), got {}",
            refs.len()
        )));
    }
    Ok(())
}

fn build_length_dim(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    name: String,
    refs: &[u64],
    expr: &str,
) -> Result<(SpatialSketchDimension, f64), Error> {
    require_dim_refs("lineLength", refs, 1)?;
    let cm = eval_positive_length(params, "length", expr)?;
    let line = SketchEntityId(refs[0]);
    let pos = apply_line_length(recipe, line, cm)?;
    let kind = SpatialSketchDimensionKind::Length { line };
    Ok((new_dimension(id, name, kind, cm * 10.0, pos), cm))
}

fn build_radius_dim(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    name: String,
    refs: &[u64],
    expr: &str,
) -> Result<(SpatialSketchDimension, f64), Error> {
    require_dim_refs("radius", refs, 1)?;
    let cm = eval_positive_length(params, "radius", expr)?;
    let arc = SketchEntityId(refs[0]);
    let pos = apply_arc_radius(recipe, arc, cm)?;
    let kind = SpatialSketchDimensionKind::Radius { arc };
    Ok((new_dimension(id, name, kind, cm * 10.0, pos), cm))
}

fn build_angle_dim(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    name: String,
    refs: &[u64],
    expr: &str,
) -> Result<(SpatialSketchDimension, f64), Error> {
    require_dim_refs("twoLineAngle", refs, 2)?;
    let (rad, deg) = eval_open_angle(params, expr)?;
    let (first_line, second_line) = (SketchEntityId(refs[0]), SketchEntityId(refs[1]));
    let pos = apply_two_line_angle(recipe, first_line, second_line, deg)?;
    let kind = SpatialSketchDimensionKind::Angle {
        first_line,
        second_line,
    };
    Ok((new_dimension(id, name, kind, deg, pos), rad))
}

fn eval_open_angle(params: &ParameterSheet, expr: &str) -> Result<(f64, f64), Error> {
    let rad = eval_angle_rad(params, "expression", expr)?;
    let deg = rad.to_degrees();
    if !deg.is_finite() || deg <= 0.0 || deg >= 180.0 {
        return Err(Error(format!(
            "sketch3d.addDimension: angle must be in (0, 180) deg, got {deg}"
        )));
    }
    Ok((rad, deg))
}

pub(super) fn drive(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    request: DriveSketch3DDimensionArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let idx = resolve_dimension_index(request.dimension_index, recipe.dimensions.len())?;
    if request.set_driven {
        recipe.dimensions[idx].driven = request.driven;
    }
    if !request.expression.trim().is_empty() {
        apply_driven_expression(params, &mut recipe, idx, &request.expression)?;
    }
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&OKResult { ok: true })
}

fn resolve_dimension_index(raw: i64, len: usize) -> Result<usize, Error> {
    usize::try_from(raw)
        .ok()
        .filter(|&i| i < len)
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.driveDimension: index {raw} out of range ({len} dimensions)"
            ))
        })
}

fn apply_driven_expression(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    idx: usize,
    expr: &str,
) -> Result<(), Error> {
    use SpatialSketchDimensionKind as K;
    let (kind, driven) = (recipe.dimensions[idx].kind, recipe.dimensions[idx].driven);
    recipe.dimensions[idx].value = match kind {
        K::Length { line } => drive_length_value(params, recipe, line, expr, driven)?,
        K::Radius { arc } => drive_radius_value(params, recipe, arc, expr, driven)?,
        K::Angle {
            first_line,
            second_line,
        } => drive_angle_value(params, recipe, first_line, second_line, expr, driven)?,
    };
    Ok(())
}

fn drive_length_value(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    line: SketchEntityId,
    expr: &str,
    is_driven: bool,
) -> Result<f64, Error> {
    let cm = eval_length_cm(params, "expression", expr)?;
    if !is_driven {
        let _ = apply_line_length(recipe, line, cm)?;
    }
    Ok(cm * 10.0)
}

fn drive_radius_value(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    arc: SketchEntityId,
    expr: &str,
    is_driven: bool,
) -> Result<f64, Error> {
    let cm = eval_length_cm(params, "expression", expr)?;
    if !is_driven {
        let _ = apply_arc_radius(recipe, arc, cm)?;
    }
    Ok(cm * 10.0)
}

fn drive_angle_value(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    first_line: SketchEntityId,
    second_line: SketchEntityId,
    expr: &str,
    is_driven: bool,
) -> Result<f64, Error> {
    let deg = eval_angle_rad(params, "expression", expr)?.to_degrees();
    if !is_driven {
        let _ = apply_two_line_angle(recipe, first_line, second_line, deg)?;
    }
    Ok(deg)
}

fn apply_line_length(
    recipe: &mut SpatialSketchRecipe,
    line_id: SketchEntityId,
    length_cm: f64,
) -> Result<[f64; 3], Error> {
    let line = find_line(recipe, line_id)?;
    let (a, b) = (
        point_pos(recipe, line.endpoints[0])?,
        point_pos(recipe, line.endpoints[1])?,
    );
    let (new_a, new_b) = resize_segment_to_length(a, b, length_cm, false).map_err(Error)?;
    set_point_pos(recipe, line.endpoints[0], new_a)?;
    set_point_pos(recipe, line.endpoints[1], new_b)?;
    Ok([
        (new_a[0] + new_b[0]) * 0.5,
        (new_a[1] + new_b[1]) * 0.5,
        (new_a[2] + new_b[2]) * 0.5,
    ])
}

fn apply_arc_radius(
    recipe: &mut SpatialSketchRecipe,
    arc_id: SketchEntityId,
    radius_cm: f64,
) -> Result<[f64; 3], Error> {
    if let Some(circle) = recipe.circles.iter_mut().find(|c| c.id == arc_id) {
        circle.radius = radius_cm;
        return Ok(circle.center);
    }
    let idx = recipe
        .arcs
        .iter()
        .position(|a| a.id == arc_id)
        .ok_or_else(|| Error(format!("sketch3d: no arc or circle with id {}", arc_id.0)))?;
    resize_arc_at(recipe, idx, radius_cm)
}

fn resize_arc_at(
    recipe: &mut SpatialSketchRecipe,
    idx: usize,
    radius_cm: f64,
) -> Result<[f64; 3], Error> {
    let arc = recipe.arcs[idx];
    let (center, start) = (
        point_pos(recipe, arc.center)?,
        point_pos(recipe, arc.start)?,
    );
    let (new_arc, new_start, new_end) =
        resize_arc_to_radius(arc, center, start, radius_cm).map_err(Error)?;
    set_point_pos(recipe, arc.start, new_start)?;
    set_point_pos(recipe, arc.end, new_end)?;
    recipe.arcs[idx] = new_arc;
    Ok(center)
}

fn apply_two_line_angle(
    recipe: &mut SpatialSketchRecipe,
    l1_id: SketchEntityId,
    l2_id: SketchEntityId,
    angle_deg: f64,
) -> Result<[f64; 3], Error> {
    let (l1, l2) = (find_line(recipe, l1_id)?, find_line(recipe, l2_id)?);
    let (shared, other1, other2) = shared_line_vertex(recipe, l1, l2, l1_id, l2_id)?;
    let (vertex, p1, p2) = (
        point_pos(recipe, shared)?,
        point_pos(recipe, other1)?,
        point_pos(recipe, other2)?,
    );
    let new_p2 = rotate_connected_endpoint_to_angle(vertex, p1, p2, angle_deg).map_err(Error)?;
    set_point_pos(recipe, other2, new_p2)?;
    Ok(vertex)
}

fn shared_line_vertex(
    recipe: &SpatialSketchRecipe,
    l1: crate::spatial_sketch::SpatialSketchLine,
    l2: crate::spatial_sketch::SpatialSketchLine,
    l1_id: SketchEntityId,
    l2_id: SketchEntityId,
) -> Result<(SketchEntityId, SketchEntityId, SketchEntityId), Error> {
    connected_lines_shared_vertex_in(recipe, l1, l2).ok_or_else(|| {
        Error(format!(
            "sketch3d: twoLineAngle lines [{}, {}] do not share a vertex (expected two connected lines)",
            l1_id.0, l2_id.0
        ))
    })
}

fn find_line(
    recipe: &SpatialSketchRecipe,
    line_id: SketchEntityId,
) -> Result<crate::spatial_sketch::SpatialSketchLine, Error> {
    recipe
        .lines
        .iter()
        .find(|l| l.id == line_id)
        .copied()
        .ok_or_else(|| Error(format!("sketch3d: no line with id {}", line_id.0)))
}

fn point_pos(recipe: &SpatialSketchRecipe, id: SketchEntityId) -> Result<[f64; 3], Error> {
    recipe
        .points
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.position)
        .ok_or_else(|| Error(format!("sketch3d: missing point {}", id.0)))
}

fn set_point_pos(
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    pos: [f64; 3],
) -> Result<(), Error> {
    let pt = recipe
        .points
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| Error(format!("sketch3d: missing point {}", id.0)))?;
    pt.position = pos;
    Ok(())
}
