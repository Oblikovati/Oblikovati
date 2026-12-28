// SPDX-License-Identifier: GPL-2.0-only
//! Curve entity builders for `sketch3d.addEntity` (bend, spline, helix, equationCurve).

use super::*;
use crate::{
    spatial_sketch::{
        SpatialEquationCoordinateSystem, SpatialSketchArc, SpatialSketchControlVertexSpline,
        SpatialSketchEquationCurve, SpatialSketchHelix, SpatialSketchPoint, SpatialSketchRecipe,
        SpatialSplineKind, compute_corner_bend, sample_equation_curve,
    },
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
};
use oblikovati_api::types::SKETCH3_D_ENTITY_SPLINE;

pub(super) fn add_bend(
    params: &ParameterSheet,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let [id1, id2] = require_two_bend_lines(request)?;
    let radius = eval_length_cm(params, "radius", &request.radius)?;
    let (l1, l2) = (find_line_idx(recipe, id1)?, find_line_idx(recipe, id2)?);
    let c = find_shared_corner(recipe, (id1, id2), (l1, l2))?;
    let bend = compute_corner_bend(c.corner, c.other_a, c.other_b, radius).map_err(Error)?;
    commit_bend_arc(recipe, ids, [l1, l2], &c, &bend, radius, request)
}

fn require_two_bend_lines(request: &AddSketch3DEntityArgs) -> Result<[u64; 2], Error> {
    let lines = request.lines.as_deref().unwrap_or(&[]);
    if lines.len() != 2 {
        return Err(Error(format!(
            "sketch3d.addEntity: bend needs 2 line ids, got {}",
            lines.len()
        )));
    }
    Ok([lines[0], lines[1]])
}

fn commit_bend_arc(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    lines: [usize; 2],
    corner: &SharedCorner,
    bend: &crate::spatial_sketch::ComputedBend,
    radius: f64,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let [cid, sid, eid] = push_bend_points(recipe, ids, bend)?;
    let aid = alloc_entity_id(ids)?;
    recipe.lines[lines[0]].endpoints[corner.l1_slot] = sid;
    recipe.lines[lines[1]].endpoints[corner.l2_slot] = eid;
    let arc = build_bend_arc(aid, [cid, sid, eid], bend, radius, request.construction);
    recipe.arcs.push(arc);
    let pts = Some(vec![cid.0, sid.0, eid.0]);
    Ok(entities::entity_reply(aid.0, &request.kind, pts))
}

fn push_bend_points(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    bend: &crate::spatial_sketch::ComputedBend,
) -> Result<[SketchEntityId; 3], Error> {
    let mut out = [SketchEntityId(0); 3];
    for (slot, position) in out
        .iter_mut()
        .zip([bend.center, bend.tangent_a, bend.tangent_b])
    {
        *slot = alloc_entity_id(ids)?;
        recipe.points.push(SpatialSketchPoint {
            id: *slot,
            position,
        });
    }
    Ok(out)
}

fn build_bend_arc(
    id: SketchEntityId,
    pts: [SketchEntityId; 3],
    bend: &crate::spatial_sketch::ComputedBend,
    radius: f64,
    construction: bool,
) -> SpatialSketchArc {
    SpatialSketchArc {
        id,
        center: pts[0],
        start: pts[1],
        end: pts[2],
        normal: bend.normal,
        radius,
        sweep_radians: bend.sweep_radians,
        construction,
    }
}

fn find_line_idx(recipe: &SpatialSketchRecipe, id: u64) -> Result<usize, Error> {
    recipe
        .lines
        .iter()
        .position(|l| l.id.0 == id)
        .ok_or_else(|| Error(format!("sketch3d.addEntity: no line with id {id}")))
}

struct SharedCorner {
    corner: [f64; 3],
    other_a: [f64; 3],
    other_b: [f64; 3],
    l1_slot: usize,
    l2_slot: usize,
}

fn recipe_point_pos(recipe: &SpatialSketchRecipe, id: SketchEntityId) -> Result<[f64; 3], Error> {
    recipe
        .points
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.position)
        .ok_or_else(|| Error(format!("sketch3d.addEntity: missing point {}", id.0)))
}

fn find_shared_corner(
    recipe: &SpatialSketchRecipe,
    (l1_id, l2_id): (u64, u64),
    (l1_idx, l2_idx): (usize, usize),
) -> Result<SharedCorner, Error> {
    let (l1_ep, p1) = line_endpoints_and_coords(recipe, l1_idx)?;
    let (l2_ep, p2) = line_endpoints_and_coords(recipe, l2_idx)?;
    for (i, &corner) in p1.iter().enumerate() {
        if let Some(j) = matching_corner_slot(l1_ep[i], corner, l2_ep, p2) {
            return Ok(shared_corner(corner, (p1[1 - i], p2[1 - j]), (i, j)));
        }
    }
    Err(Error(format!(
        "sketch3d.addEntity: bend lines [{l1_id}, {l2_id}] do not share an endpoint (expected two connected lines)"
    )))
}

fn shared_corner(
    corner: [f64; 3],
    (other_a, other_b): ([f64; 3], [f64; 3]),
    (l1_slot, l2_slot): (usize, usize),
) -> SharedCorner {
    SharedCorner {
        corner,
        other_a,
        other_b,
        l1_slot,
        l2_slot,
    }
}

fn line_endpoints_and_coords(
    recipe: &SpatialSketchRecipe,
    line_idx: usize,
) -> Result<([SketchEntityId; 2], [[f64; 3]; 2]), Error> {
    let ep = recipe.lines[line_idx].endpoints;
    let pts = [
        recipe_point_pos(recipe, ep[0])?,
        recipe_point_pos(recipe, ep[1])?,
    ];
    Ok((ep, pts))
}

fn matching_corner_slot(
    id_a: SketchEntityId,
    pos_a: [f64; 3],
    l2_ep: [SketchEntityId; 2],
    p2: [[f64; 3]; 2],
) -> Option<usize> {
    let tol2 = GEOMETRIC_COINCIDENCE_TOL * GEOMETRIC_COINCIDENCE_TOL;
    p2.iter().enumerate().find_map(|(j, &b)| {
        let d2 = (pos_a[0] - b[0]).powi(2) + (pos_a[1] - b[1]).powi(2) + (pos_a[2] - b[2]).powi(2);
        (id_a == l2_ep[j] || d2 < tol2).then_some(j)
    })
}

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
    recipe.helices.push(helix_entity(helix_id, &shape, request));
    Ok(AddSketch3DEntityResult {
        entity_id: helix_id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![origin_id.0]),
    })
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
        start_point: helix_start_point(origin, axis_end, diameter)?,
        diameter,
        pitch,
        revolutions,
        taper_radians: eval_helix_taper(params, &request.taper, pitch)?,
        start_angle_radians: eval_angle_rad(params, "startAngle", &request.start_angle)?,
    })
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
