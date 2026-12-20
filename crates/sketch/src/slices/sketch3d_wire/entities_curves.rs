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
    let lines = request.lines.as_deref().unwrap_or(&[]);
    if lines.len() != 2 {
        return Err(Error(format!(
            "sketch3d.addEntity: bend needs 2 line ids, got {}",
            lines.len()
        )));
    }
    let radius = eval_length_cm(params, "radius", &request.radius)?;
    let (l1_idx, l2_idx) = (
        find_line_idx(recipe, lines[0])?,
        find_line_idx(recipe, lines[1])?,
    );
    let corner = find_shared_corner(recipe, lines[0], lines[1], l1_idx, l2_idx)?;
    let bend = compute_corner_bend(corner.corner, corner.other_a, corner.other_b, radius)
        .map_err(Error)?;
    commit_bend_arc(recipe, ids, l1_idx, l2_idx, &corner, &bend, radius, request)
}

#[allow(clippy::too_many_arguments)]
fn commit_bend_arc(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    l1_idx: usize,
    l2_idx: usize,
    corner: &SharedCorner,
    bend: &crate::spatial_sketch::ComputedBend,
    radius: f64,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let [cid, sid, eid] = push_bend_points(recipe, ids, bend)?;
    let aid = alloc_entity_id(ids)?;
    recipe.lines[l1_idx].endpoints[corner.l1_slot] = sid;
    recipe.lines[l2_idx].endpoints[corner.l2_slot] = eid;
    recipe.arcs.push(build_bend_arc(
        aid,
        [cid, sid, eid],
        bend,
        radius,
        request.construction,
    ));
    Ok(AddSketch3DEntityResult {
        entity_id: aid.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![cid.0, sid.0, eid.0]),
    })
}

fn push_bend_points(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    bend: &crate::spatial_sketch::ComputedBend,
) -> Result<[SketchEntityId; 3], Error> {
    let [cid, sid, eid] = [
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
        alloc_entity_id(ids)?,
    ];
    for (id, position) in [
        (cid, bend.center),
        (sid, bend.tangent_a),
        (eid, bend.tangent_b),
    ] {
        recipe.points.push(SpatialSketchPoint { id, position });
    }
    Ok([cid, sid, eid])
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
    l1_id: u64,
    l2_id: u64,
    l1_idx: usize,
    l2_idx: usize,
) -> Result<SharedCorner, Error> {
    let (l1_ep, p1) = line_endpoints_and_coords(recipe, l1_idx)?;
    let (l2_ep, p2) = line_endpoints_and_coords(recipe, l2_idx)?;
    for (i, &a) in p1.iter().enumerate() {
        if let Some(j) = matching_corner_slot(l1_ep[i], a, l2_ep, p2) {
            return Ok(SharedCorner {
                corner: a,
                other_a: p1[1 - i],
                other_b: p2[1 - j],
                l1_slot: i,
                l2_slot: j,
            });
        }
    }
    Err(Error(format!(
        "sketch3d.addEntity: bend lines [{l1_id}, {l2_id}] do not share an endpoint (expected two connected lines)"
    )))
}

fn line_endpoints_and_coords(
    recipe: &SpatialSketchRecipe,
    line_idx: usize,
) -> Result<([SketchEntityId; 2], [[f64; 3]; 2]), Error> {
    let ep = recipe.lines[line_idx].endpoints;
    Ok((
        ep,
        [
            recipe_point_pos(recipe, ep[0])?,
            recipe_point_pos(recipe, ep[1])?,
        ],
    ))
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
    let vertex_ids = push_spline_vertices(recipe, ids, &request.points, count)?;
    let spline_id = alloc_entity_id(ids)?;
    let wire_ids = vertex_ids.iter().map(|id| id.0).collect();
    recipe.splines.push(SpatialSketchControlVertexSpline {
        id: spline_id,
        control_vertices: vertex_ids,
        construction: request.construction,
        polygon_visible: true,
        kind: spline_kind_for(&request.kind),
    });
    Ok(AddSketch3DEntityResult {
        entity_id: spline_id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(wire_ids),
    })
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
    let existing = recipe.points.len();
    let mut vertex_ids = Vec::with_capacity(count);
    for i in 0..count {
        let pos = point3_at(points, i)?;
        let pid = if i == 0 || i + 1 == count {
            super::entities::push_or_reuse_point(recipe, ids, existing, pos)?
        } else {
            super::entities::push_new_point(recipe, ids, pos)?
        };
        vertex_ids.push(pid);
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
        other => {
            return Err(Error(format!(
                "sketch3d.addEntity: unsupported helix mode {other:?} (expected pitchRevolution|pitchHeight|revolutionHeight)"
            )));
        }
    };
    if !turns.is_finite() || turns <= 0.0 {
        return Err(Error(format!(
            "sketch3d.addEntity: helix needs revolutions > 0, got {turns}"
        )));
    }
    Ok((pitch, turns))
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
        1.0,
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
    let start_id = push_new_point(recipe, ids, start_pos)?;
    let end_id = push_new_point(recipe, ids, end_pos)?;
    let eq_id = alloc_entity_id(ids)?;
    recipe.equation_curves.push(SpatialSketchEquationCurve {
        id: eq_id,
        coordinate_system: cs,
        expr_1: request.x_expr.clone(),
        expr_2: request.y_expr.clone(),
        expr_3: request.z_expr.clone(),
        t_min: request.t0,
        t_max: request.t1,
        start_point: start_id,
        end_point: end_id,
        construction: request.construction,
    });
    Ok(AddSketch3DEntityResult {
        entity_id: eq_id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![start_id.0, end_id.0]),
    })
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
