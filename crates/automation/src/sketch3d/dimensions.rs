// SPDX-License-Identifier: GPL-2.0-only
//! Dimensional constraint handlers (`sketch3d.dimensions`, `sketch3d.addDimension`, `sketch3d.driveDimension`).

use super::*;
use oblikovati_api::types::*;
use oblikovati_model::{
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchDimension, SpatialSketchDimensionKind, SpatialSketchRecipe,
        connected_lines_shared_vertex, resize_arc_to_radius, resize_segment_to_length,
        rotate_connected_endpoint_to_angle,
    },
};

pub(super) fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let sketch = spatial_at(snapshot, request.sketch_index)?;
    let dimensions = sketch
        .dimensions()
        .iter()
        .enumerate()
        .map(|(i, dim)| dimension_info(i, dim))
        .collect::<Result<Vec<_>, _>>()?;
    encode(&ListDimensions3DResult {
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

pub(super) fn add<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: AddSketch3DDimensionArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Add 3D Sketch Dimension",
            |snapshot, ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let dim_id = ids.allocate_sketch_entity().map_err(api_error)?;
                let name = format!("d{}", recipe.dimensions.len());
                let (dim, wire_value) =
                    build_dimension(snapshot, &mut recipe, dim_id, name.clone(), &request)?;
                recipe.dimensions.push(dim);
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                let index = wire_count(updated.dimensions().len().saturating_sub(1))?;
                let dof = analyze_dof(&updated)?.dof;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(AddSketch3DDimensionResult {
                    index,
                    kind: request.kind.clone(),
                    parameter: name,
                    value: wire_value,
                    dof,
                })
            },
            |_snapshot, result| encode(&result),
        )
        .map_err(api_error)
}

fn build_dimension(
    snapshot: &DocumentSnapshot,
    recipe: &mut SpatialSketchRecipe,
    id: SketchEntityId,
    name: String,
    request: &AddSketch3DDimensionArgs,
) -> Result<(SpatialSketchDimension, f64), Error> {
    let refs = request.entities.as_deref().unwrap_or(&[]);
    let kind = request.kind.as_str();
    if kind == DIM3_D_LINE_LENGTH.0.as_ref() {
        if refs.len() != 1 {
            return Err(Error(format!(
                "sketch3d.addDimension: lineLength needs 1 line id, got {}",
                refs.len()
            )));
        }
        let line_id = SketchEntityId(refs[0]);
        let length_cm = eval_length_cm(snapshot, "expression", &request.expression)?;
        if !length_cm.is_finite() || length_cm <= 0.0 {
            return Err(Error(format!(
                "sketch3d.addDimension: length must be positive, got {length_cm}"
            )));
        }
        let text_pos = apply_line_length(recipe, line_id, length_cm)?;
        Ok((
            SpatialSketchDimension {
                id,
                name,
                kind: SpatialSketchDimensionKind::Length { line: line_id },
                value: length_cm * 10.0,
                driven: false,
                text_position: text_pos,
            },
            length_cm,
        ))
    } else if kind == DIM3_D_RADIUS.0.as_ref() {
        if refs.len() != 1 {
            return Err(Error(format!(
                "sketch3d.addDimension: radius needs 1 arc id, got {}",
                refs.len()
            )));
        }
        let arc_id = SketchEntityId(refs[0]);
        let radius_cm = eval_length_cm(snapshot, "expression", &request.expression)?;
        if !radius_cm.is_finite() || radius_cm <= 0.0 {
            return Err(Error(format!(
                "sketch3d.addDimension: radius must be positive, got {radius_cm}"
            )));
        }
        let text_pos = apply_arc_radius(recipe, arc_id, radius_cm)?;
        Ok((
            SpatialSketchDimension {
                id,
                name,
                kind: SpatialSketchDimensionKind::Radius { arc: arc_id },
                value: radius_cm * 10.0,
                driven: false,
                text_position: text_pos,
            },
            radius_cm,
        ))
    } else if kind == DIM3_D_TWO_LINE_ANGLE.0.as_ref() {
        if refs.len() != 2 {
            return Err(Error(format!(
                "sketch3d.addDimension: twoLineAngle needs 2 line ids, got {}",
                refs.len()
            )));
        }
        let l1 = SketchEntityId(refs[0]);
        let l2 = SketchEntityId(refs[1]);
        let angle_rad = eval_angle_rad(snapshot, "expression", &request.expression)?;
        let angle_deg = angle_rad.to_degrees();
        if !angle_deg.is_finite() || angle_deg <= 0.0 || angle_deg >= 180.0 {
            return Err(Error(format!(
                "sketch3d.addDimension: angle must be in (0, 180) deg, got {angle_deg}"
            )));
        }
        let text_pos = apply_two_line_angle(recipe, l1, l2, angle_deg)?;
        Ok((
            SpatialSketchDimension {
                id,
                name,
                kind: SpatialSketchDimensionKind::Angle {
                    first_line: l1,
                    second_line: l2,
                },
                value: angle_deg,
                driven: false,
                text_position: text_pos,
            },
            angle_rad,
        ))
    } else {
        Err(Error(format!(
            "sketch3d.addDimension: unsupported kind {kind:?}"
        )))
    }
}

pub(super) fn drive<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    request: DriveSketch3DDimensionArgs,
) -> Result<Vec<u8>, Error> {
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            "Drive 3D Sketch Dimension",
            |snapshot, _ids| {
                let sketch = spatial_at(snapshot, request.sketch_index)?;
                let mut recipe = sketch.recipe();
                let idx = usize::try_from(request.dimension_index).map_err(|_| {
                    Error(format!(
                        "sketch3d.driveDimension: index {} out of range",
                        request.dimension_index
                    ))
                })?;
                if idx >= recipe.dimensions.len() {
                    return Err(Error(format!(
                        "sketch3d.driveDimension: index {} out of range ({} dimensions)",
                        request.dimension_index,
                        recipe.dimensions.len()
                    )));
                }
                if request.set_driven {
                    recipe.dimensions[idx].driven = request.driven;
                }
                if !request.expression.trim().is_empty() {
                    let kind = recipe.dimensions[idx].kind;
                    let is_driven = recipe.dimensions[idx].driven;
                    match kind {
                        SpatialSketchDimensionKind::Length { line } => {
                            let cm = eval_length_cm(snapshot, "expression", &request.expression)?;
                            if !is_driven {
                                let _ = apply_line_length(&mut recipe, line, cm)?;
                            }
                            recipe.dimensions[idx].value = cm * 10.0;
                        }
                        SpatialSketchDimensionKind::Radius { arc } => {
                            let cm = eval_length_cm(snapshot, "expression", &request.expression)?;
                            if !is_driven {
                                let _ = apply_arc_radius(&mut recipe, arc, cm)?;
                            }
                            recipe.dimensions[idx].value = cm * 10.0;
                        }
                        SpatialSketchDimensionKind::Angle {
                            first_line,
                            second_line,
                        } => {
                            let rad = eval_angle_rad(snapshot, "expression", &request.expression)?;
                            let deg = rad.to_degrees();
                            if !is_driven {
                                let _ = apply_two_line_angle(
                                    &mut recipe,
                                    first_line,
                                    second_line,
                                    deg,
                                )?;
                            }
                            recipe.dimensions[idx].value = deg;
                        }
                    }
                }
                let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(api_error)?;
                Ok(())
            },
            |_snapshot, ()| encode(&OKResult { ok: true }),
        )
        .map_err(api_error)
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
    let arc_idx = recipe
        .arcs
        .iter()
        .position(|a| a.id == arc_id)
        .ok_or_else(|| Error(format!("sketch3d: no arc with id {}", arc_id.0)))?;
    let arc = recipe.arcs[arc_idx];
    let center = point_pos(recipe, arc.center)?;
    let start = point_pos(recipe, arc.start)?;
    let (new_arc, new_start, new_end) =
        resize_arc_to_radius(arc, center, start, radius_cm).map_err(Error)?;
    set_point_pos(recipe, arc.start, new_start)?;
    set_point_pos(recipe, arc.end, new_end)?;
    recipe.arcs[arc_idx] = new_arc;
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
    let vertex = point_pos(recipe, shared)?;
    let p1 = point_pos(recipe, other1)?;
    let p2 = point_pos(recipe, other2)?;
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
