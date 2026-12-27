// SPDX-License-Identifier: GPL-2.0-only
//! Spline handle wire command (`sketch3d.setSplineHandle`).

use super::*;
use crate::{
    spatial_sketch::{SpatialSketchRecipe, SpatialSplineHandle},
    tolerances::PARAMETRIC_TOL,
};

pub(super) fn set_spline_handle(
    sketches: &mut DocumentSketches,
    ids: &mut RecipeIdAllocator,
    request: SetSplineHandleArgs,
) -> Result<Vec<u8>, Error> {
    let mut recipe = spatial_at(sketches, request.sketch_index)?.recipe();
    let fit_idx = validate_spline_fit_index(&recipe, &request)?;
    let reply = if request.active {
        upsert_spline_handle(&mut recipe, ids, &request, fit_idx)?
    } else {
        recipe
            .spline_handles
            .retain(|h| !(h.spline.0 == request.spline && h.fit_point_index == fit_idx));
        SplineHandleInfo::default()
    };
    let updated = SpatialSketch::from_recipe(&recipe).map_err(Error)?;
    sketches.replace_spatial(updated).map_err(api_err)?;
    encode_reply(&reply)
}

fn validate_spline_fit_index(
    recipe: &SpatialSketchRecipe,
    request: &SetSplineHandleArgs,
) -> Result<usize, Error> {
    let spline = recipe
        .splines
        .iter()
        .find(|s| s.id.0 == request.spline)
        .ok_or_else(|| {
            Error(format!(
                "sketch3d.setSplineHandle: entity {} is not a spline in 3D sketch {}",
                request.spline, request.sketch_index
            ))
        })?;
    let len = spline.control_vertices.len();
    usize::try_from(request.fit_point_index)
        .ok()
        .filter(|&i| i < len)
        .ok_or_else(|| fit_index_error(request.fit_point_index, len))
}

fn fit_index_error(index: i64, len: usize) -> Error {
    Error(format!(
        "sketch3d.setSplineHandle: fitPointIndex {index} out of range (expected 0..{len})"
    ))
}

fn upsert_spline_handle(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &SetSplineHandleArgs,
    fit_idx: usize,
) -> Result<SplineHandleInfo, Error> {
    let tangent = normalize_handle_tangent(request.tangent.as_deref())?;
    let weight = if request.weight > 0.0 {
        request.weight
    } else {
        1.0
    };
    if let Some(id) = update_existing_handle(recipe, request.spline, fit_idx, tangent, weight) {
        return Ok(handle_info(id, tangent, weight));
    }
    let id = push_spline_handle(recipe, ids, request.spline, fit_idx, tangent, weight)?;
    Ok(handle_info(id.0, tangent, weight))
}

fn push_spline_handle(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    spline: u64,
    fit_point_index: usize,
    tangent: [f64; 3],
    weight: f64,
) -> Result<SketchEntityId, Error> {
    let id = alloc_entity_id(ids)?;
    recipe.spline_handles.push(SpatialSplineHandle {
        id,
        spline: SketchEntityId(spline),
        fit_point_index,
        tangent,
        weight,
    });
    Ok(id)
}

fn update_existing_handle(
    recipe: &mut SpatialSketchRecipe,
    spline_id: u64,
    fit_idx: usize,
    tangent: [f64; 3],
    weight: f64,
) -> Option<u64> {
    let h = recipe
        .spline_handles
        .iter_mut()
        .find(|h| h.spline.0 == spline_id && h.fit_point_index == fit_idx)?;
    h.tangent = tangent;
    h.weight = weight;
    Some(h.id.0)
}

fn handle_info(handle_id: u64, tangent: [f64; 3], weight: f64) -> SplineHandleInfo {
    SplineHandleInfo {
        handle_id,
        tangent: Some(tangent.to_vec()),
        weight,
    }
}

fn normalize_handle_tangent(raw: Option<&[f64]>) -> Result<[f64; 3], Error> {
    let Some(coords) = raw.filter(|s| !s.is_empty()) else {
        return Ok([1.0, 0.0, 0.0]);
    };
    let [x, y, z] = parse_finite_vec3(coords, "tangent")?;
    let len = (x * x + y * y + z * z).sqrt();
    if len <= PARAMETRIC_TOL {
        return Err(Error(format!(
            "sketch3d.setSplineHandle: tangent [{x}, {y}, {z}] has length {len} (expected nonzero [x,y,z])"
        )));
    }
    Ok([x / len, y / len, z / len])
}
