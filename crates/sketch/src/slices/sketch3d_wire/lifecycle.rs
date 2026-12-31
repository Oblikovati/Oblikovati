// SPDX-License-Identifier: GPL-2.0-only
//! Lifecycle, inspection, property, solve, and reference-key handlers for `sketch3d.*`.

use super::*;
use crate::spatial_sketch::solve_spatial_recipe;
use oblikovati_api::json::EmptyObject;

pub(super) fn create(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    request: CreateSketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch_id = alloc_sketch_id(ids)?;
    let index = sketches.spatial_sketches().len();
    let name = if request.name.trim().is_empty() {
        format!("3D Sketch{}", index + 1)
    } else {
        request.name
    };
    let sketch =
        SpatialSketch::new(sketch_id, Some(name), Vec::new(), Vec::new()).map_err(Error)?;
    sketches.add_spatial(sketch).map_err(api_err)?;
    encode_reply(&CreateSketch3DResult {
        sketch_index: wire_count(index)?,
    })
}

pub(super) fn list(sketches: &DocumentSketches, request: &[u8]) -> Result<Vec<u8>, Error> {
    if !request.is_empty() {
        let _: EmptyObject = decode_args(METHOD_SKETCH3_D_LIST, request)?;
    }
    let items = sketches
        .spatial_sketches()
        .iter()
        .enumerate()
        .map(|(i, s)| sketch_info(sketches, i, s))
        .collect::<Result<Vec<_>, _>>()?;
    encode_reply(&ListSketches3DResult {
        sketches: Some(items),
    })
}

pub(super) fn get(sketches: &DocumentSketches, request: Sketch3DArgs) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let idx = usize::try_from(request.sketch_index).map_err(|_| {
        Error(format!(
            "3D sketch index {} out of range (expected >= 0)",
            request.sketch_index
        ))
    })?;
    encode_reply(&sketch_info(sketches, idx, sketch)?)
}

pub(super) fn delete(
    sketches: &mut DocumentSketches,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let id = spatial_at(sketches, request.sketch_index)?.id();
    sketches.remove_spatial(id).map_err(api_err)?;
    encode_reply(&OKResult { ok: true })
}

pub(super) fn set_edit(
    sketches: &mut DocumentSketches,
    request: Sketch3DArgs,
    editing: bool,
) -> Result<Vec<u8>, Error> {
    let target = spatial_at(sketches, request.sketch_index)?.clone();
    if editing {
        clear_other_spatial_edits(sketches, target.id())?;
    }
    sketches
        .replace_spatial(target.with_editing(editing))
        .map_err(api_err)?;
    encode_reply(&EditSketch3DResult {
        sketch_index: request.sketch_index,
        editing,
    })
}

fn clear_other_spatial_edits(
    sketches: &mut DocumentSketches,
    keep_id: DocumentSketchId,
) -> Result<(), Error> {
    let others: Vec<SpatialSketch> = sketches
        .spatial_sketches()
        .iter()
        .filter(|s| s.id() != keep_id && s.editing())
        .cloned()
        .collect();
    for s in others {
        sketches
            .replace_spatial(s.with_editing(false))
            .map_err(api_err)?;
    }
    Ok(())
}

pub(super) fn set_property(
    sketches: &mut DocumentSketches,
    request: SetSketch3DPropertyArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?.clone();
    if request.property == "shared" {
        let shared = parse_bool("shared", &request.value)?;
        sketches.set_shared(sketch.id(), shared).map_err(api_err)?;
    } else {
        let updated = apply_property(sketch, &request.property, &request.value)?;
        sketches.replace_spatial(updated).map_err(api_err)?;
    }
    let refreshed = spatial_at(sketches, request.sketch_index)?;
    let index = usize::try_from(request.sketch_index).map_err(|cause| Error(cause.to_string()))?;
    encode_reply(&sketch_info(sketches, index, refreshed)?)
}

fn apply_property(
    sketch: SpatialSketch,
    property: &str,
    value: &str,
) -> Result<SpatialSketch, Error> {
    match property {
        "name" => Ok(sketch.with_name(Some(value.to_owned()))),
        "visible" => Ok(sketch.with_visible(parse_bool(property, value)?)),
        "dimensionsVisible" => Ok(sketch.with_dimensions_visible(parse_bool(property, value)?)),
        "deferUpdates" => Ok(sketch.with_defer_updates(parse_bool(property, value)?)),
        "color" => Ok(sketch.with_color(value.to_owned())),
        other => Err(Error(format!(
            "sketch3d.setProperty: unknown property {other:?} (want name|visible|shared|dimensionsVisible|color|deferUpdates)"
        ))),
    }
}

fn parse_bool(property: &str, value: &str) -> Result<bool, Error> {
    value.parse::<bool>().map_err(|_| {
        Error(format!(
            "sketch3d.setProperty: {property} value {value:?} is not a bool (expected true|false)"
        ))
    })
}

pub(super) fn solve(
    sketches: &mut DocumentSketches,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let outcome = solve_spatial_recipe(&mut recipe);
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    let dof = analyze_dof(&updated)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&SolveSketch3DResult {
        sketch_index: request.sketch_index,
        dof: dof.dof,
        status: dof.status.to_owned(),
        converged: outcome.converged,
        healthy: outcome.healthy,
    })
}

pub(super) fn constraint_status(
    sketches: &DocumentSketches,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let dof = analyze_dof(sketch)?;
    encode_reply(&ConstraintStatusResult {
        status: dof.status.to_owned(),
        dof: dof.dof,
        variables: dof.variables,
        equations: dof.equations,
        redundant: dof.redundant,
    })
}

pub(super) fn reference_key(
    sketches: &DocumentSketches,
    doc_guid: &str,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    encode_reply(&SketchReferenceKeyResult {
        reference_key: format!("{doc_guid}:sketch3d:{}", sketch.id().0),
    })
}

pub(super) fn eval_length_cm(
    params: &ParameterSheet,
    field: &str,
    expr: &str,
) -> Result<f64, Error> {
    if expr.trim().is_empty() {
        return Ok(0.0);
    }
    params
        .evaluate_scalar_expression(expr, Dimension::Length)
        .map(|q| q.value)
        .map_err(|e| Error(format!("sketch3d {field} {expr:?}: {e}")))
}

pub(super) fn eval_angle_rad(
    params: &ParameterSheet,
    field: &str,
    expr: &str,
) -> Result<f64, Error> {
    if expr.trim().is_empty() {
        return Ok(0.0);
    }
    params
        .evaluate_scalar_expression(expr, Dimension::Angle)
        .map(|q| q.value)
        .map_err(|e| Error(format!("sketch3d {field} {expr:?}: {e}")))
}

pub(super) fn point3_at(
    points: &Option<Vec<Option<Vec<f64>>>>,
    index: usize,
) -> Result<[f64; 3], Error> {
    let list = points.as_deref().ok_or_else(|| {
        Error(format!(
            "sketch3d: missing point {index} (expected [x,y,z])"
        ))
    })?;
    let coords = list
        .get(index)
        .and_then(|item| item.as_deref())
        .ok_or_else(|| Error(format!("sketch3d: point {index} must be [x,y,z]")))?;
    parse_finite_vec3(coords, &format!("point {index}"))
}

pub(super) fn vec3_opt(
    values: &Option<Vec<f64>>,
    field: &str,
    default: [f64; 3],
) -> Result<[f64; 3], Error> {
    let Some(coords) = values.as_deref().filter(|s| !s.is_empty()) else {
        return Ok(default);
    };
    parse_finite_vec3(coords, field)
}

pub(super) fn parse_finite_vec3(coords: &[f64], field: &str) -> Result<[f64; 3], Error> {
    let [x, y, z] = <[f64; 3]>::try_from(coords).map_err(|_| {
        Error(format!(
            "sketch3d: {field} must be [x,y,z], got {} components",
            coords.len()
        ))
    })?;
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return Err(Error(format!(
            "sketch3d: {field} [{x}, {y}, {z}] must be finite"
        )));
    }
    Ok([x, y, z])
}
