// SPDX-License-Identifier: GPL-2.0-only
//! Lifecycle, inspection, property, solve, and reference-key handlers for `sketch3d.*`.

use super::*;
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
        .map(|(i, s)| sketch_info(i, s))
        .collect::<Result<Vec<_>, _>>()?;
    encode_reply(&ListSketches3DResult {
        sketches: Some(items),
    })
}

pub(super) fn get(sketches: &DocumentSketches, request: Sketch3DArgs) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let idx = usize::try_from(request.sketch_index).map_err(|_| {
        Error(format!(
            "3D sketch index {} out of range",
            request.sketch_index
        ))
    })?;
    encode_reply(&sketch_info(idx, sketch)?)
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
    sketches: &DocumentSketches,
    request: Sketch3DArgs,
    editing: bool,
) -> Result<Vec<u8>, Error> {
    let _ = spatial_at(sketches, request.sketch_index)?;
    encode_reply(&EditSketch3DResult {
        sketch_index: request.sketch_index,
        editing,
    })
}

pub(super) fn set_property(
    sketches: &mut DocumentSketches,
    request: SetSketch3DPropertyArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?.clone();
    let updated = apply_property(sketch, &request.property, &request.value)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    let idx = usize::try_from(request.sketch_index).map_err(|_| {
        Error(format!(
            "3D sketch index {} out of range",
            request.sketch_index
        ))
    })?;
    let refreshed = spatial_at(sketches, request.sketch_index)?;
    encode_reply(&sketch_info(idx, refreshed)?)
}

fn apply_property(
    sketch: SpatialSketch,
    property: &str,
    value: &str,
) -> Result<SpatialSketch, Error> {
    match property {
        "name" => Ok(sketch.with_name(Some(value.to_owned()))),
        "visible" => Ok(sketch.with_visible(parse_bool(property, value)?)),
        "dimensionsVisible" | "deferUpdates" => {
            let _ = parse_bool(property, value)?;
            Ok(sketch)
        }
        "color" => Ok(sketch),
        other => Err(Error(format!(
            "sketch3d.setProperty: unknown property {other:?} (want name|visible|dimensionsVisible|color|deferUpdates)"
        ))),
    }
}

fn parse_bool(property: &str, value: &str) -> Result<bool, Error> {
    value.parse::<bool>().map_err(|_| {
        Error(format!(
            "sketch3d.setProperty: {property} value {value:?} is not a bool"
        ))
    })
}

pub(super) fn solve(sketches: &DocumentSketches, request: Sketch3DArgs) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let dof = analyze_dof(sketch)?;
    encode_reply(&SolveSketch3DResult {
        sketch_index: request.sketch_index,
        dof: dof.dof,
        status: dof.status.to_owned(),
        converged: true,
        healthy: true,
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
