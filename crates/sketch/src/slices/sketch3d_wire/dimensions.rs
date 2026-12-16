// SPDX-License-Identifier: GPL-2.0-only
//! Dimensional constraint handlers (`sketch3d.dimensions`, `sketch3d.addDimension`, `sketch3d.driveDimension`).

use super::*;
use crate::spatial_sketch::{
    SpatialSketchDimension, SpatialSketchDimensionKind, SpatialSketchRecipe,
    connected_lines_shared_vertex, resize_arc_to_radius, resize_segment_to_length,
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
    let (kind, expression, value) = match dim.kind {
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
    };
    Ok(Dimension3DInfo {
        index: wire_count(index)?,
        kind: kind.to_owned(),
        name: dim.name.clone(),
        expression,
        value,
        driven: dim.driven,
    })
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
    let index = wire_count(updated.dimensions().len().saturating_sub(1))?;
    let dof = analyze_dof(&updated)?.dof;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&AddSketch3DDimensionResult {
        index,
        kind: request.kind,
        parameter: name,
        value: wire_value,
        dof,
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
    let kind = request.kind.as_str();
    if kind == DIM3_D_LINE_LENGTH.0.as_ref() {
        build_length_dim(params, recipe, id, name, refs, &request.expression)
    } else if kind == DIM3_D_RADIUS.0.as_ref() {
        build_radius_dim(params, recipe, id, name, refs, &request.expression)
    } else if kind == DIM3_D_TWO_LINE_ANGLE.0.as_ref() {
        build_angle_dim(params, recipe, id, name, refs, &request.expression)
    } else {
        Err(Error(format!(
            "sketch3d.addDimension: unsupported kind {kind:?}"
        )))
    }
}

fn build_length_dim(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    name: String,
    refs: &[u64],
    expr: &str,
) -> Result<(SpatialSketchDimension, f64), Error> {
    if refs.len() != 1 {
        return Err(Error(format!(
            "sketch3d.addDimension: lineLength needs 1 line id, got {}",
            refs.len()
        )));
    }
    let cm = eval_length_cm(params, "expression", expr)?;
    if !cm.is_finite() || cm <= 0.0 {
        return Err(Error(format!(
            "sketch3d.addDimension: length must be positive, got {cm}"
        )));
    }
    let line = SketchEntityId(refs[0]);
    let text_position = apply_line_length(recipe, line, cm)?;
    let dim = SpatialSketchDimension {
        id,
        name,
        kind: SpatialSketchDimensionKind::Length { line },
        value: cm * 10.0,
        driven: false,
        text_position,
    };
    Ok((dim, cm))
}

fn build_radius_dim(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    name: String,
    refs: &[u64],
    expr: &str,
) -> Result<(SpatialSketchDimension, f64), Error> {
    if refs.len() != 1 {
        return Err(Error(format!(
            "sketch3d.addDimension: radius needs 1 arc id, got {}",
            refs.len()
        )));
    }
    let cm = eval_length_cm(params, "expression", expr)?;
    if !cm.is_finite() || cm <= 0.0 {
        return Err(Error(format!(
            "sketch3d.addDimension: radius must be positive, got {cm}"
        )));
    }
    let arc = SketchEntityId(refs[0]);
    let text_position = apply_arc_radius(recipe, arc, cm)?;
    let dim = SpatialSketchDimension {
        id,
        name,
        kind: SpatialSketchDimensionKind::Radius { arc },
        value: cm * 10.0,
        driven: false,
        text_position,
    };
    Ok((dim, cm))
}

fn build_angle_dim(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    name: String,
    refs: &[u64],
    expr: &str,
) -> Result<(SpatialSketchDimension, f64), Error> {
    if refs.len() != 2 {
        return Err(Error(format!(
            "sketch3d.addDimension: twoLineAngle needs 2 line ids, got {}",
            refs.len()
        )));
    }
    let rad = eval_angle_rad(params, "expression", expr)?;
    let deg = rad.to_degrees();
    if !deg.is_finite() || deg <= 0.0 || deg >= 180.0 {
        return Err(Error(format!(
            "sketch3d.addDimension: angle must be in (0, 180) deg, got {deg}"
        )));
    }
    let (first_line, second_line) = (SketchEntityId(refs[0]), SketchEntityId(refs[1]));
    let text_position = apply_two_line_angle(recipe, first_line, second_line, deg)?;
    let dim = SpatialSketchDimension {
        id,
        name,
        kind: SpatialSketchDimensionKind::Angle {
            first_line,
            second_line,
        },
        value: deg,
        driven: false,
        text_position,
    };
    Ok((dim, rad))
}

pub(super) fn drive(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    request: DriveSketch3DDimensionArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let idx = usize::try_from(request.dimension_index)
        .ok()
        .filter(|&i| i < recipe.dimensions.len())
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.driveDimension: index {} out of range ({} dimensions)",
                request.dimension_index,
                recipe.dimensions.len()
            ))
        })?;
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

fn apply_driven_expression(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    idx: usize,
    expr: &str,
) -> Result<(), Error> {
    let kind = recipe.dimensions[idx].kind;
    let is_driven = recipe.dimensions[idx].driven;
    match kind {
        SpatialSketchDimensionKind::Length { line } => {
            let cm = eval_length_cm(params, "expression", expr)?;
            if !is_driven {
                let _ = apply_line_length(recipe, line, cm)?;
            }
            recipe.dimensions[idx].value = cm * 10.0;
        }
        SpatialSketchDimensionKind::Radius { arc } => {
            let cm = eval_length_cm(params, "expression", expr)?;
            if !is_driven {
                let _ = apply_arc_radius(recipe, arc, cm)?;
            }
            recipe.dimensions[idx].value = cm * 10.0;
        }
        SpatialSketchDimensionKind::Angle {
            first_line,
            second_line,
        } => {
            let deg = eval_angle_rad(params, "expression", expr)?.to_degrees();
            if !is_driven {
                let _ = apply_two_line_angle(recipe, first_line, second_line, deg)?;
            }
            recipe.dimensions[idx].value = deg;
        }
    }
    Ok(())
}

fn apply_line_length(
    recipe: &mut SpatialSketchRecipe,
    line_id: SketchEntityId,
    length_cm: f64,
) -> Result<[f64; 3], Error> {
    let line = recipe
        .lines
        .iter()
        .find(|l| l.id == line_id)
        .copied()
        .ok_or_else(|| Error(format!("sketch3d: no line with id {}", line_id.0)))?;
    let a = point_pos(recipe, line.endpoints[0])?;
    let b = point_pos(recipe, line.endpoints[1])?;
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
    let idx = recipe
        .arcs
        .iter()
        .position(|a| a.id == arc_id)
        .ok_or_else(|| Error(format!("sketch3d: no arc with id {}", arc_id.0)))?;
    let arc = recipe.arcs[idx];
    let center = point_pos(recipe, arc.center)?;
    let start = point_pos(recipe, arc.start)?;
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
    let l1 = recipe
        .lines
        .iter()
        .find(|l| l.id == l1_id)
        .copied()
        .ok_or_else(|| Error(format!("sketch3d: no line with id {}", l1_id.0)))?;
    let l2 = recipe
        .lines
        .iter()
        .find(|l| l.id == l2_id)
        .copied()
        .ok_or_else(|| Error(format!("sketch3d: no line with id {}", l2_id.0)))?;
    let (shared, other1, other2) = connected_lines_shared_vertex(l1, l2).ok_or_else(|| {
        Error("sketch3d: twoLineAngle requires two lines sharing a vertex".into())
    })?;
    let (vertex, p1, p2) = (
        point_pos(recipe, shared)?,
        point_pos(recipe, other1)?,
        point_pos(recipe, other2)?,
    );
    let new_p2 = rotate_connected_endpoint_to_angle(vertex, p1, p2, angle_deg).map_err(Error)?;
    set_point_pos(recipe, other2, new_p2)?;
    Ok(vertex)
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
