// SPDX-License-Identifier: GPL-2.0-only
//! Curve entity builders for `sketch3d.addEntity` (bend, spline, helix, equationCurve).

use super::*;
use oblikovati_api::types::SKETCH3_D_ENTITY_SPLINE;
use oblikovati_model::{
    history::RecipeReservations,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialEquationCoordinateSystem, SpatialSketchArc, SpatialSketchControlVertexSpline,
        SpatialSketchEquationCurve, SpatialSketchHelix, SpatialSketchPoint, SpatialSketchRecipe,
        SpatialSplineKind, compute_corner_bend, sample_equation_curve,
    },
};

pub(super) fn add_bend(
    snapshot: &DocumentSnapshot,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let lines = request.lines.as_deref().unwrap_or(&[]);
    if lines.len() != 2 {
        return Err(Error(format!(
            "sketch3d.addEntity: bend needs lines:[l1,l2] (2 line ids), got {}",
            lines.len()
        )));
    }
    let radius = eval_length_cm(snapshot, "radius", &request.radius)?;
    let l1_idx = recipe
        .lines
        .iter()
        .position(|l| l.id.0 == lines[0])
        .ok_or_else(|| Error(format!("sketch3d.addEntity: no line with id {}", lines[0])))?;
    let l2_idx = recipe
        .lines
        .iter()
        .position(|l| l.id.0 == lines[1])
        .ok_or_else(|| Error(format!("sketch3d.addEntity: no line with id {}", lines[1])))?;
    let l1_ep = recipe.lines[l1_idx].endpoints;
    let l2_ep = recipe.lines[l2_idx].endpoints;
    let point_pos = |pid: SketchEntityId| -> Result<[f64; 3], Error> {
        recipe
            .points
            .iter()
            .find(|p| p.id == pid)
            .map(|p| p.position)
            .ok_or_else(|| Error(format!("sketch3d.addEntity: missing point {}", pid.0)))
    };
    let corner = find_shared_corner(l1_ep, l2_ep, &point_pos)?;
    let bend = compute_corner_bend(corner.corner, corner.other_a, corner.other_b, radius)
        .map_err(Error)?;
    let center_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let start_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let end_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let arc_id = ids.allocate_sketch_entity().map_err(api_error)?;
    recipe.points.push(SpatialSketchPoint {
        id: center_id,
        position: bend.center,
    });
    recipe.points.push(SpatialSketchPoint {
        id: start_id,
        position: bend.tangent_a,
    });
    recipe.points.push(SpatialSketchPoint {
        id: end_id,
        position: bend.tangent_b,
    });
    recipe.lines[l1_idx].endpoints[corner.l1_slot] = start_id;
    recipe.lines[l2_idx].endpoints[corner.l2_slot] = end_id;
    recipe.arcs.push(SpatialSketchArc {
        id: arc_id,
        center: center_id,
        start: start_id,
        end: end_id,
        normal: bend.normal,
        radius,
        sweep_radians: bend.sweep_radians,
        construction: request.construction,
    });
    Ok(AddSketch3DEntityResult {
        entity_id: arc_id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![center_id.0, start_id.0, end_id.0]),
    })
}

struct SharedCorner {
    corner: [f64; 3],
    other_a: [f64; 3],
    other_b: [f64; 3],
    l1_slot: usize,
    l2_slot: usize,
}

fn find_shared_corner(
    l1_ep: [SketchEntityId; 2],
    l2_ep: [SketchEntityId; 2],
    point_pos: &impl Fn(SketchEntityId) -> Result<[f64; 3], Error>,
) -> Result<SharedCorner, Error> {
    let p1 = [point_pos(l1_ep[0])?, point_pos(l1_ep[1])?];
    let p2 = [point_pos(l2_ep[0])?, point_pos(l2_ep[1])?];
    for (i, &a) in p1.iter().enumerate() {
        for (j, &b) in p2.iter().enumerate() {
            let d2 = (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
            if l1_ep[i] == l2_ep[j] || d2 < 1e-10 {
                return Ok(SharedCorner {
                    corner: a,
                    other_a: p1[1 - i],
                    other_b: p2[1 - j],
                    l1_slot: i,
                    l2_slot: j,
                });
            }
        }
    }
    Err(Error(
        "sketch3d.addEntity: bend requires two connected lines sharing an endpoint".into(),
    ))
}

pub(super) fn add_spline(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let count = request
        .points
        .as_deref()
        .map_or(0, <[Option<Vec<f64>>]>::len);
    if count < 3 {
        return Err(Error(format!(
            "sketch3d.addEntity: spline needs at least 3 points, got {count}"
        )));
    }
    let mut vertex_ids = Vec::with_capacity(count);
    for i in 0..count {
        let position = point3_at(&request.points, i)?;
        let pid = ids.allocate_sketch_entity().map_err(api_error)?;
        recipe.points.push(SpatialSketchPoint { id: pid, position });
        vertex_ids.push(pid);
    }
    let spline_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let kind = if request.kind == SKETCH3_D_ENTITY_SPLINE.0.as_ref() {
        SpatialSplineKind::Interpolation
    } else {
        SpatialSplineKind::ControlVertex
    };
    let wire_ids: Vec<u64> = vertex_ids.iter().map(|id| id.0).collect();
    recipe.splines.push(SpatialSketchControlVertexSpline {
        id: spline_id,
        control_vertices: vertex_ids,
        construction: request.construction,
        polygon_visible: true,
        kind,
    });
    Ok(AddSketch3DEntityResult {
        entity_id: spline_id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(wire_ids),
    })
}

pub(super) fn add_helix(
    snapshot: &DocumentSnapshot,
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let origin = point3_at(&request.points, 0)?;
    let axis = vec3_opt(&request.axis, "axis", [0.0, 0.0, 1.0])?;
    let axis_len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if axis_len <= 1e-9 {
        return Err(Error(
            "sketch3d.addEntity: helix axis must be nonzero".into(),
        ));
    }
    let unit_axis = [axis[0] / axis_len, axis[1] / axis_len, axis[2] / axis_len];
    let radius = eval_length_cm(snapshot, "radius", &request.radius)?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(Error(format!(
            "sketch3d.addEntity: helix radius must be positive, got {radius}"
        )));
    }
    let (pitch, revolutions) = resolve_helix_shape(snapshot, request)?;
    let height = (pitch * revolutions).abs().max(1.0);
    let axis_end = [
        origin[0] + unit_axis[0] * height,
        origin[1] + unit_axis[1] * height,
        origin[2] + unit_axis[2] * height,
    ];
    let diameter = radius * 2.0;
    let start_point = SpatialSketchHelix::default_start_point(origin, axis_end, diameter)
        .ok_or_else(|| Error("sketch3d.addEntity: could not compute helix start point".into()))?;
    let taper_cm = eval_length_cm(snapshot, "taper", &request.taper)?;
    let taper_radians = if pitch.abs() > 1e-9 {
        (taper_cm / pitch).atan()
    } else {
        0.0
    };
    let start_angle_radians = eval_angle_rad(snapshot, "startAngle", &request.start_angle)?;
    let origin_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let helix_id = ids.allocate_sketch_entity().map_err(api_error)?;
    recipe.points.push(SpatialSketchPoint {
        id: origin_id,
        position: origin,
    });
    recipe.helices.push(SpatialSketchHelix {
        id: helix_id,
        axis_start: origin,
        axis_end,
        start_point,
        diameter,
        pitch: pitch.abs().max(1e-6),
        revolutions,
        taper_radians,
        clockwise: request.clockwise,
        start_angle_radians,
        construction: request.construction,
        endpoints: None,
    });
    Ok(AddSketch3DEntityResult {
        entity_id: helix_id.0,
        kind: request.kind.clone(),
        point_i_ds: Some(vec![origin_id.0]),
    })
}

fn resolve_helix_shape(
    snapshot: &DocumentSnapshot,
    request: &AddSketch3DEntityArgs,
) -> Result<(f64, f64), Error> {
    let (pitch, turns) = match request.mode.as_str() {
        "" | "pitchRevolution" => (
            eval_length_cm(snapshot, "pitch", &request.pitch)?,
            request.revolutions,
        ),
        "pitchHeight" => {
            let height = eval_length_cm(snapshot, "height", &request.height)?;
            let pitch = eval_length_cm(snapshot, "pitch", &request.pitch)?;
            if pitch.abs() <= 1e-9 {
                return Err(Error(
                    "sketch3d.addEntity: helix pitchHeight needs a non-zero pitch".into(),
                ));
            }
            (pitch, height / pitch)
        }
        "revolutionHeight" => {
            let height = eval_length_cm(snapshot, "height", &request.height)?;
            if request.revolutions <= 0.0 {
                return Err(Error(format!(
                    "sketch3d.addEntity: helix revolutionHeight needs revolutions > 0, got {}",
                    request.revolutions
                )));
            }
            (height / request.revolutions, request.revolutions)
        }
        other => {
            return Err(Error(format!(
                "sketch3d.addEntity: unsupported helix mode {other:?}"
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

pub(super) fn add_equation_curve(
    recipe: &mut SpatialSketchRecipe,
    ids: &mut RecipeReservations<'_>,
    request: &AddSketch3DEntityArgs,
) -> Result<AddSketch3DEntityResult, Error> {
    let coordinate_system = match request.coordinate_system.as_str() {
        "" | "cartesian" => SpatialEquationCoordinateSystem::Cartesian,
        "cylindrical" => SpatialEquationCoordinateSystem::Cylindrical,
        "spherical" => SpatialEquationCoordinateSystem::Spherical,
        other => {
            return Err(Error(format!(
                "sketch3d.addEntity: unknown coordinate system {other:?} (want cartesian|cylindrical|spherical)"
            )));
        }
    };
    let samples = sample_equation_curve(
        coordinate_system,
        &request.x_expr,
        &request.y_expr,
        &request.z_expr,
        request.t0,
        request.t1,
        4,
        1.0,
    )
    .map_err(Error)?;
    let start_pos = *samples
        .first()
        .ok_or_else(|| Error("sketch3d.addEntity: equation curve produced no samples".into()))?;
    let end_pos = *samples
        .last()
        .ok_or_else(|| Error("sketch3d.addEntity: equation curve produced no samples".into()))?;
    let start_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let end_id = ids.allocate_sketch_entity().map_err(api_error)?;
    let eq_id = ids.allocate_sketch_entity().map_err(api_error)?;
    recipe.points.push(SpatialSketchPoint {
        id: start_id,
        position: start_pos,
    });
    recipe.points.push(SpatialSketchPoint {
        id: end_id,
        position: end_pos,
    });
    recipe.equation_curves.push(SpatialSketchEquationCurve {
        id: eq_id,
        coordinate_system,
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
