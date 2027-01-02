// SPDX-License-Identifier: GPL-2.0-only
//! The helix of `sketch3d.addEntity`, with one pitch or with rows (#4430, #4405).

#[path = "edit_helix.rs"]
mod edit_helix;
#[path = "helix_preview.rs"]
mod helix_preview;
#[path = "helix_rows.rs"]
mod helix_rows;

pub(super) use edit_helix::edit_helix;

use super::{entities::push_new_point, *};
use crate::{
    spatial_sketch::{HelixVariation, SpatialSketchHelix, SpatialSketchRecipe},
    tolerances::DIRECTION_TOL,
};

pub(super) fn add_helix(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let shape = helix_shape(params, request)?;
    let origin_id = push_new_point(recipe, ids, shape.origin)?;
    let helix_id = alloc_entity_id(ids)?;
    let mut helix = helix_entity(helix_id, &shape, request);
    helix.validate().map_err(Error)?;
    attach_helix_endpoints(recipe, ids, &mut helix)?;
    recipe.helices.push(helix);
    Ok(entities::entity_reply(
        helix_id.0,
        &request.kind,
        Some(vec![origin_id.0]),
    ))
}

fn attach_helix_endpoints(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    helix: &mut SpatialSketchHelix,
) -> Result<(), Error> {
    if let (Ok((p0, _)), Ok((p1, _))) = (helix.endpoint(false), helix.endpoint(true)) {
        let start_id = push_new_point(recipe, ids, p0)?;
        let end_id = push_new_point(recipe, ids, p1)?;
        helix.endpoints = Some([start_id, end_id]);
    }
    Ok(())
}

/// Evaluated helix geometry, before the origin point and helix ids are allocated.
struct HelixShape {
    origin: [f64; 3],
    axis_end: [f64; 3],
    start_point: [f64; 3],
    start_angle_radians: f64,
    sizes: HelixSizes,
}

/// The sizes of a request, from its rows or from its constant fields.
struct HelixSizes {
    diameter: f64,
    pitch: f64,
    revolutions: f64,
    height: f64,
    taper_radians: f64,
    variation: HelixVariation,
}

fn helix_shape(
    params: &ParameterSheet,
    request: &AddSketch3DEntityArgs,
) -> Result<HelixShape, Error> {
    let origin = point3_at(&request.points, 0)?;
    let unit_axis = normalized_helix_axis(&request.axis)?;
    let sizes = helix_sizes(params, request)?;
    let axis_end = helix_axis_end(origin, unit_axis, sizes.height);
    Ok(HelixShape {
        origin,
        axis_end,
        start_point: helix_start(request, [origin, axis_end], sizes.diameter)?,
        start_angle_radians: eval_angle_rad(params, "startAngle", &request.start_angle)?,
        sizes,
    })
}

fn helix_sizes(
    params: &ParameterSheet,
    request: &AddSketch3DEntityArgs,
) -> Result<HelixSizes, Error> {
    let mut sizes = match request.rows.as_deref() {
        Some(rows) if !rows.is_empty() => row_sizes(params, request, rows)?,
        _ => constant_sizes(params, request)?,
    };
    if let Some(start) = &request.start {
        sizes.variation.start = helix_rows::read_end(params, "start", start)?;
    }
    if let Some(end) = &request.end {
        sizes.variation.end = helix_rows::read_end(params, "end", end)?;
    }
    Ok(sizes)
}

fn constant_sizes(
    params: &ParameterSheet,
    request: &AddSketch3DEntityArgs,
) -> Result<HelixSizes, Error> {
    let diameter = positive_helix_radius(params, &request.radius)? * 2.0;
    let (pitch, revolutions) = resolve_helix_shape(params, request)?;
    Ok(HelixSizes {
        diameter,
        pitch,
        revolutions,
        height: pitch * revolutions,
        taper_radians: eval_helix_taper(params, &request.taper, pitch)?,
        variation: HelixVariation::default(),
    })
}

fn row_sizes(
    params: &ParameterSheet,
    request: &AddSketch3DEntityArgs,
    rows: &[HelixShapeRow],
) -> Result<HelixSizes, Error> {
    helix_rows::refuse_constant_size("radius", &request.radius)?;
    let texts = [&request.pitch, &request.height, &request.taper];
    let constant = (texts, request.revolutions);
    let rows = helix_rows::read_rows(params, &request.mode, rows, constant)?;
    let (first, last) = (rows[0], rows[rows.len() - 1]);
    Ok(HelixSizes {
        diameter: first.diameter,
        pitch: first.pitch,
        revolutions: last.revolution,
        height: helix_rows::height_of_last(&rows),
        taper_radians: 0.0,
        variation: HelixVariation::of_rows(rows),
    })
}

/// The optional second point of the request: the curve starts on this side of the axis (#4430).
fn helix_start_side(request: &AddSketch3DEntityArgs) -> Result<Option<[f64; 3]>, Error> {
    let count = request.points.as_deref().map_or(0, <[_]>::len);
    (count > 1)
        .then(|| point3_at(&request.points, 1))
        .transpose()
}

fn helix_start(
    request: &AddSketch3DEntityArgs,
    [origin, axis_end]: [[f64; 3]; 2],
    diameter: f64,
) -> Result<[f64; 3], Error> {
    let toward = helix_start_side(request)?;
    let start = toward.and_then(|at| start_toward([origin, axis_end], diameter, at));
    start.map_or_else(|| helix_start_point(origin, axis_end, diameter), Ok)
}

/// The start of the curve at half the `diameter` from the axis, in the direction of `toward`.
/// A point on the axis has no direction.
fn start_toward(
    [origin, axis_end]: [[f64; 3]; 2],
    diameter: f64,
    toward: [f64; 3],
) -> Option<[f64; 3]> {
    let probe = SpatialSketchHelix {
        start_point: toward,
        ..helix_on_axis(origin, axis_end, diameter)
    };
    let side = probe.frame().ok()?.u;
    Some(std::array::from_fn(|at| {
        origin[at] + side[at] * diameter * 0.5
    }))
}

fn helix_on_axis(origin: [f64; 3], axis_end: [f64; 3], diameter: f64) -> SpatialSketchHelix {
    SpatialSketchHelix {
        id: SketchEntityId(0),
        axis_start: origin,
        axis_end,
        start_point: axis_end,
        diameter,
        pitch: 1.0,
        revolutions: 1.0,
        taper_radians: 0.0,
        clockwise: false,
        start_angle_radians: 0.0,
        construction: false,
        endpoints: None,
        variation: HelixVariation::default(),
    }
}

fn helix_start_point(
    origin: [f64; 3],
    axis_end: [f64; 3],
    diameter: f64,
) -> Result<[f64; 3], Error> {
    SpatialSketchHelix::default_start_point(origin, axis_end, diameter).ok_or_else(|| {
        Error(format!(
            "sketch3d.addEntity: helix origin {origin:?} axis_end {axis_end:?} diameter {diameter} failed start-point computation"
        ))
    })
}

fn helix_axis_end(origin: [f64; 3], unit_axis: [f64; 3], height: f64) -> [f64; 3] {
    let height = height.abs().max(1.0);
    [
        origin[0] + unit_axis[0] * height,
        origin[1] + unit_axis[1] * height,
        origin[2] + unit_axis[2] * height,
    ]
}

fn eval_helix_taper(params: &ParameterSheet, raw: &str, pitch: f64) -> Result<f64, Error> {
    let taper_cm = eval_length_cm(params, "taper", raw)?;
    Ok(if pitch.abs() > DIRECTION_TOL {
        (taper_cm / pitch).atan()
    } else {
        0.0
    })
}

fn helix_entity(
    id: SketchEntityId,
    shape: &HelixShape,
    request: &AddSketch3DEntityArgs,
) -> SpatialSketchHelix {
    let sizes = &shape.sizes;
    SpatialSketchHelix {
        id,
        start_point: shape.start_point,
        pitch: sizes.pitch.abs().max(DIRECTION_TOL),
        revolutions: sizes.revolutions,
        taper_radians: sizes.taper_radians,
        clockwise: request.clockwise,
        start_angle_radians: shape.start_angle_radians,
        construction: request.construction,
        variation: sizes.variation.clone(),
        ..helix_on_axis(shape.origin, shape.axis_end, sizes.diameter)
    }
}

fn normalized_helix_axis(raw: &Option<Vec<f64>>) -> Result<[f64; 3], Error> {
    let axis = vec3_opt(raw, "axis", [0.0, 0.0, 1.0])?;
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len <= DIRECTION_TOL {
        return Err(Error(format!(
            "sketch3d.addEntity: helix axis {axis:?} has length {len} (expected nonzero [x,y,z])"
        )));
    }
    Ok([axis[0] / len, axis[1] / len, axis[2] / len])
}

fn positive_helix_radius(params: &ParameterSheet, raw: &str) -> Result<f64, Error> {
    let radius = eval_length_cm(params, "radius", raw)?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(Error(format!(
            "sketch3d.addEntity: helix radius must be positive, got {radius}"
        )));
    }
    Ok(radius)
}

fn resolve_helix_shape(
    params: &ParameterSheet,
    request: &AddSketch3DEntityArgs,
) -> Result<(f64, f64), Error> {
    let (pitch, turns) = match request.mode.as_str() {
        "" | "pitchRevolution" => (
            eval_length_cm(params, "pitch", &request.pitch)?,
            request.revolutions,
        ),
        "pitchHeight" => helix_pitch_height(params, &request.pitch, &request.height)?,
        "revolutionHeight" => helix_rev_height(params, &request.height, request.revolutions)?,
        other => return Err(unsupported_helix_mode(other)),
    };
    if !turns.is_finite() || turns <= 0.0 {
        return Err(Error(format!(
            "sketch3d.addEntity: helix needs revolutions > 0, got {turns}"
        )));
    }
    Ok((pitch, turns))
}

fn unsupported_helix_mode(other: &str) -> Error {
    Error(format!(
        "sketch3d.addEntity: unsupported helix mode {other:?} (expected pitchRevolution|pitchHeight|revolutionHeight)"
    ))
}

fn helix_pitch_height(
    params: &ParameterSheet,
    pitch_s: &str,
    height_s: &str,
) -> Result<(f64, f64), Error> {
    let height = eval_length_cm(params, "height", height_s)?;
    let pitch = eval_length_cm(params, "pitch", pitch_s)?;
    if pitch.abs() <= DIRECTION_TOL {
        return Err(Error(format!(
            "sketch3d.addEntity: helix pitchHeight pitch {pitch} is zero (expected non-zero pitch)"
        )));
    }
    Ok((pitch, height / pitch))
}

fn helix_rev_height(
    params: &ParameterSheet,
    height_s: &str,
    revs: f64,
) -> Result<(f64, f64), Error> {
    let height = eval_length_cm(params, "height", height_s)?;
    if revs <= 0.0 {
        return Err(Error(format!(
            "sketch3d.addEntity: helix revolutionHeight needs revolutions > 0, got {revs}"
        )));
    }
    Ok((height / revs, revs))
}
