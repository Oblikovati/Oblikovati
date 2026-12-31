// SPDX-License-Identifier: GPL-2.0-only
//! Curve entity builders for `sketch3d.addEntity` (bend, spline, helix, equationCurve).

#[path = "entities_bend.rs"]
mod bend;
#[path = "helix_preview.rs"]
mod helix_preview;

pub(super) use bend::add_bend;

use super::*;
use crate::{
    spatial_sketch::{
        SpatialEquationCoordinateSystem, SpatialSketchControlVertexSpline,
        SpatialSketchEquationCurve, SpatialSketchHelix, SpatialSketchRecipe, SpatialSplineKind,
        sample_equation_curve,
    },
    tolerances::DIRECTION_TOL,
};
use oblikovati_api::types::SKETCH3_D_ENTITY_SPLINE;

pub(super) fn add_spline(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let count = require_spline_point_count(&request.points)?;
    let control_vertices = push_spline_vertices(recipe, ids, &request.points, count)?;
    let id = alloc_entity_id(ids)?;
    let point_i_ds = Some(control_vertices.iter().map(|v| v.0).collect());
    let spline = build_spline(id, control_vertices, request);
    recipe.splines.push(spline);
    Ok(entities::entity_reply(id.0, &request.kind, point_i_ds))
}

fn build_spline(
    id: SketchEntityId,
    control_vertices: Vec<SketchEntityId>,
    request: &AddSketch3DEntityArgs,
) -> SpatialSketchControlVertexSpline {
    SpatialSketchControlVertexSpline {
        id,
        control_vertices,
        construction: request.construction,
        polygon_visible: true,
        kind: spline_kind_for(&request.kind),
    }
}

fn require_spline_point_count(points: &Option<Vec<Option<Vec<f64>>>>) -> Result<usize, Error> {
    let count = points.as_deref().map_or(0, <[Option<Vec<f64>>]>::len);
    if count < 3 {
        return Err(Error(format!(
            "sketch3d.addEntity: spline needs >= 3 points, got {count}"
        )));
    }
    Ok(count)
}

fn spline_kind_for(kind: &str) -> SpatialSplineKind {
    if kind == SKETCH3_D_ENTITY_SPLINE.0.as_ref() {
        SpatialSplineKind::Interpolation
    } else {
        SpatialSplineKind::ControlVertex
    }
}

fn push_spline_vertices(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    points: &Option<Vec<Option<Vec<f64>>>>,
    count: usize,
) -> Result<Vec<SketchEntityId>, Error> {
    let mut vertex_ids = Vec::with_capacity(count);
    for i in 0..count {
        let pos = point3_at(points, i)?;
        vertex_ids.push(super::entities::push_new_point(recipe, ids, pos)?);
    }
    Ok(vertex_ids)
}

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
    diameter: f64,
    pitch: f64,
    revolutions: f64,
    taper_radians: f64,
    start_angle_radians: f64,
}

fn helix_shape(
    params: &ParameterSheet,
    request: &AddSketch3DEntityArgs,
) -> Result<HelixShape, Error> {
    let origin = point3_at(&request.points, 0)?;
    let unit_axis = normalized_helix_axis(&request.axis)?;
    let diameter = positive_helix_radius(params, &request.radius)? * 2.0;
    let (pitch, revolutions) = resolve_helix_shape(params, request)?;
    let axis_end = helix_axis_end(origin, unit_axis, pitch, revolutions);
    Ok(HelixShape {
        origin,
        axis_end,
        start_point: helix_start(request, [origin, axis_end], diameter)?,
        diameter,
        pitch,
        revolutions,
        taper_radians: eval_helix_taper(params, &request.taper, pitch)?,
        start_angle_radians: eval_angle_rad(params, "startAngle", &request.start_angle)?,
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

fn helix_axis_end(origin: [f64; 3], unit_axis: [f64; 3], pitch: f64, revolutions: f64) -> [f64; 3] {
    let height = (pitch * revolutions).abs().max(1.0);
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
    SpatialSketchHelix {
        id,
        axis_start: shape.origin,
        axis_end: shape.axis_end,
        start_point: shape.start_point,
        diameter: shape.diameter,
        pitch: shape.pitch.abs().max(DIRECTION_TOL),
        revolutions: shape.revolutions,
        taper_radians: shape.taper_radians,
        clockwise: request.clockwise,
        start_angle_radians: shape.start_angle_radians,
        construction: request.construction,
        endpoints: None,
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

pub(super) fn add_equation_curve(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let cs = parse_equation_cs(&request.coordinate_system)?;
    let samples = sample_equation_curve(
        cs,
        &request.x_expr,
        &request.y_expr,
        &request.z_expr,
        request.t0,
        request.t1,
        4,
        0.1,
    )
    .map_err(Error)?;
    let (start_pos, end_pos) = equation_endpoints(&samples, request.t0, request.t1)?;
    commit_equation_curve(recipe, ids, cs, start_pos, end_pos, request)
}

fn equation_endpoints(
    samples: &[[f64; 3]],
    t0: f64,
    t1: f64,
) -> Result<([f64; 3], [f64; 3]), Error> {
    let (Some(&first), Some(&last)) = (samples.first(), samples.last()) else {
        return Err(Error(format!(
            "sketch3d.addEntity: equation curve domain [{t0}, {t1}] produced 0 samples (expected >= 2)"
        )));
    };
    Ok((first, last))
}

fn commit_equation_curve(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    cs: SpatialEquationCoordinateSystem,
    start_pos: [f64; 3],
    end_pos: [f64; 3],
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let s = push_new_point(recipe, ids, start_pos)?;
    let e = push_new_point(recipe, ids, end_pos)?;
    let id = alloc_entity_id(ids)?;
    recipe
        .equation_curves
        .push(build_equation_curve(id, cs, s, e, request));
    let pts = Some(vec![s.0, e.0]);
    Ok(entities::entity_reply(id.0, &request.kind, pts))
}

fn build_equation_curve(
    id: SketchEntityId,
    coordinate_system: SpatialEquationCoordinateSystem,
    start_point: SketchEntityId,
    end_point: SketchEntityId,
    request: &AddSketch3DEntityArgs,
) -> SpatialSketchEquationCurve {
    SpatialSketchEquationCurve {
        id,
        coordinate_system,
        expr_1: request.x_expr.clone(),
        expr_2: request.y_expr.clone(),
        expr_3: request.z_expr.clone(),
        t_min: request.t0,
        t_max: request.t1,
        start_point,
        end_point,
        construction: request.construction,
    }
}

fn parse_equation_cs(raw: &str) -> Result<SpatialEquationCoordinateSystem, Error> {
    match raw {
        "" | "cartesian" => Ok(SpatialEquationCoordinateSystem::Cartesian),
        "cylindrical" => Ok(SpatialEquationCoordinateSystem::Cylindrical),
        "spherical" => Ok(SpatialEquationCoordinateSystem::Spherical),
        other => Err(Error(format!(
            "sketch3d.addEntity: unknown coordinate system {other:?} (expected cartesian|cylindrical|spherical)"
        ))),
    }
}
