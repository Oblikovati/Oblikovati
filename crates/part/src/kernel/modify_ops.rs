// SPDX-License-Identifier: GPL-2.0-only
//! Real Martensite solid modify, blend, hole, shell, boolean, and pattern operations.

use super::{
    profile_wire::{apply_solid_boolean, unit_vec3},
    provenance::CheckedSolid,
};
use crate::graph::{
    BooleanOp, ChamferRecipe, CircularPatternRecipe, CombineRecipe, DraftRecipe, FilletRecipe,
    HoleRecipe, MirrorRecipe, MoveBodyRecipe, RectangularPatternRecipe, ShellRecipe, SplitRecipe,
    ThickenOffsetRecipe,
};
use crate::tolerances::{CONFUSION_TOL, SHELL_OFFSET_TOL};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::message::ProgressRange;
use martensite_tkfillet::{
    brep_fillet_api::{BRepFilletAPIMakeChamfer, BRepFilletAPIMakeFillet},
    chfi3d::FilletShape,
};
use martensite_tkmath::{
    geom_abs::JoinType,
    gp::{Axis1, Axis2, Axis3, Direction3, Point3, Transform3},
};
use martensite_tkoffset::brep_offset::{BRepOffsetMakeOffset, MakeOffsetOptions};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis,
};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};
use oblikovati_foundation::{DomainError, FeatureId, ReferenceKey, Vec3};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// Evaluate a [`FilletRecipe`] via Martensite `BRepFilletAPIMakeFillet`.
pub(crate) fn evaluate_fillet(
    id: FeatureId,
    recipe: &FilletRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let radius = positive_scalar(recipe.radius.resolve(parameters)?, "Fillet radius")?;
    let target = require_body(bodies, recipe.target_body)?;
    let keys = selected_or_all_edges(target, &recipe.edge_keys);
    let mut maker = BRepFilletAPIMakeFillet::new(target.shape(), FilletShape::Rational)
        .map_err(|e| err("BRepFilletAPIMakeFillet", &e.to_string()))?;
    for key in &keys {
        let edge = target.resolve_edge(key)?;
        maker
            .add_with_radius(radius, &edge)
            .map_err(|e| err("FilletEdge", &e.to_string()))?;
    }
    maker
        .build(&ProgressRange::default())
        .map_err(|e| err("FilletBuild", &e.to_string()))?;
    let shape = maker
        .shape()
        .map_err(|e| err("FilletShape", &e.to_string()))?
        .clone();
    CheckedSolid::from_shape(id, shape, "fillet")
}

/// Evaluate a [`ChamferRecipe`] via Martensite `BRepFilletAPIMakeChamfer`.
pub(crate) fn evaluate_chamfer(
    id: FeatureId,
    recipe: &ChamferRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let dist = positive_scalar(recipe.distance.resolve(parameters)?, "Chamfer distance")?;
    let target = require_body(bodies, recipe.target_body)?;
    let keys = selected_or_all_edges(target, &recipe.edge_keys);
    let mut maker = BRepFilletAPIMakeChamfer::new(target.shape())
        .map_err(|e| err("BRepFilletAPIMakeChamfer", &e.to_string()))?;
    for key in &keys {
        let edge = target.resolve_edge(key)?;
        maker
            .add_with_dist(dist, &edge)
            .map_err(|e| err("ChamferEdge", &e.to_string()))?;
    }
    maker
        .build(&ProgressRange::default())
        .map_err(|e| err("ChamferBuild", &e.to_string()))?;
    let shape = maker
        .shape()
        .map_err(|e| err("ChamferShape", &e.to_string()))?
        .clone();
    CheckedSolid::from_shape(id, shape, "chamfer")
}

/// Evaluate a [`HoleRecipe`] via Martensite `BRepPrimAPIMakeCylinder` + Boolean Cut.
pub(crate) fn evaluate_hole(
    id: FeatureId,
    recipe: &HoleRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let diameter = positive_scalar(recipe.diameter.resolve(parameters)?, "Hole diameter")?;
    let depth = positive_scalar(recipe.depth.resolve(parameters)?, "Hole depth")?;
    let target = require_body(bodies, recipe.target_body)?;
    let dir = unit_vec3(recipe.direction, "HoleDirection")?;
    let mut cut_tool = build_cylinder(recipe.center, dir, diameter * 0.5, depth)?;
    if let (Some(cb_d), Some(cb_h)) = (recipe.counterbore_diameter, recipe.counterbore_depth) {
        let cb_rad = positive_scalar(cb_d.resolve(parameters)?, "Counterbore diameter")? * 0.5;
        let cb_depth = positive_scalar(cb_h.resolve(parameters)?, "Counterbore depth")?;
        let cb = build_cylinder(recipe.center, dir, cb_rad, cb_depth)?;
        cut_tool = apply_solid_boolean(&cut_tool, &cb, BooleanOp::Join)?;
    }
    let result = apply_solid_boolean(target.shape(), &cut_tool, BooleanOp::Cut)?;
    CheckedSolid::from_shape(id, result, "hole")
}

/// Evaluate a [`ShellRecipe`] via Martensite `BRepOffsetMakeOffset::make_thick_solid`.
pub(crate) fn evaluate_shell(
    id: FeatureId,
    recipe: &ShellRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let thickness = positive_scalar(recipe.thickness.resolve(parameters)?, "Shell thickness")?;
    let target = require_body(bodies, recipe.target_body)?;
    let mut maker = BRepOffsetMakeOffset::new();
    let opts = MakeOffsetOptions {
        join: JoinType::Intersection,
        ..MakeOffsetOptions::default()
    };
    maker.initialize(target.shape(), -thickness, SHELL_OFFSET_TOL, opts);
    let keys = selected_or_first_face(target, &recipe.removed_face_keys);
    for key in &keys {
        let face = target.resolve_face(key)?;
        maker.add_face(&face);
    }
    maker
        .make_thick_solid(&ProgressRange::default())
        .map_err(|e| err("Shell", &e.to_string()))?;
    if !maker.is_done() {
        return Err(err(
            "Shell",
            &format!("thick solid failed: {:?}", maker.error()),
        ));
    }
    CheckedSolid::from_shape(id, maker.shape().clone(), "shell")
}

/// Evaluate a [`MoveBodyRecipe`] via Martensite `BRepBuilderAPITransform`.
pub(crate) fn evaluate_move_body(
    id: FeatureId,
    recipe: &MoveBodyRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let target = require_body(bodies, recipe.target_body)?;
    let t = [
        recipe.translation[0].resolve(parameters)?,
        recipe.translation[1].resolve(parameters)?,
        recipe.translation[2].resolve(parameters)?,
    ];
    let mut trsf = Transform3::translation(t);
    if let Some((orig, dir, angle)) = recipe.rotation_axis {
        let u = unit_vec3(dir, "MoveBodyAxis")?;
        let ax = Axis1::new(
            Point3::new(orig[0], orig[1], orig[2]),
            Direction3::new(u[0], u[1], u[2]).map_err(|e| err("MoveAxis", &e.to_string()))?,
        );
        let rot = Transform3::rotation(ax, angle.resolve(parameters)?)
            .map_err(|e| err("MoveRotation", &e.to_string()))?;
        trsf.pre_multiply(rot);
    }
    let moved = transform_shape(target.shape(), &trsf, "MoveBody")?;
    CheckedSolid::from_shape(id, moved, "move-body")
}

/// Evaluate a [`CombineRecipe`] via Martensite `BRepAlgoAPIBooleanOperation`.
pub(crate) fn evaluate_combine(
    id: FeatureId,
    recipe: &CombineRecipe,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    if recipe.tool_bodies.is_empty() {
        return Err(err("Combine", "at least one tool body"));
    }
    let mut current = require_body(bodies, recipe.base_body)?.shape().clone();
    for &tool_id in &recipe.tool_bodies {
        let tool = require_body(bodies, tool_id)?;
        current = apply_solid_boolean(&current, tool.shape(), recipe.operation)?;
    }
    CheckedSolid::from_shape(id, current, "combine")
}

/// Evaluate a [`MirrorRecipe`] via Martensite `Transform3::mirror_plane` (+ optional Join).
pub(crate) fn evaluate_mirror(
    id: FeatureId,
    recipe: &MirrorRecipe,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let target = require_body(bodies, recipe.target_body)?;
    let n = unit_vec3(recipe.plane_normal, "MirrorNormal")?;
    let axis = Axis2::new(
        Point3::new(
            recipe.plane_origin[0],
            recipe.plane_origin[1],
            recipe.plane_origin[2],
        ),
        Direction3::new(n[0], n[1], n[2]).map_err(|e| err("MirrorNormal", &e.to_string()))?,
    )
    .map_err(|e| err("MirrorPlane", &e.to_string()))?;
    let mirrored = transform_shape(target.shape(), &Transform3::mirror_plane(axis), "Mirror")?;
    let out = if recipe.join_result {
        apply_solid_boolean(target.shape(), &mirrored, BooleanOp::Join)?
    } else {
        mirrored
    };
    CheckedSolid::from_shape(id, out, "mirror")
}

/// Evaluate a [`RectangularPatternRecipe`] via Martensite `BRepBuilderAPITransform` (+ optional Join).
pub(crate) fn evaluate_rect_pattern(
    id: FeatureId,
    recipe: &RectangularPatternRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<Vec<CheckedSolid>, DomainError> {
    let target = require_body(bodies, recipe.target_body)?;
    let d1 = unit_vec3(recipe.direction_1, "RectPatternDir1")?;
    let d2 = unit_vec3(recipe.direction_2, "RectPatternDir2")?;
    let s1 = recipe.spacing_1.resolve(parameters)?;
    let s2 = recipe.spacing_2.resolve(parameters)?;
    let (c1, c2) = (recipe.count_1.max(1), recipe.count_2.max(1));
    let mut shapes = Vec::new();
    for i in 0..c1 {
        for j in 0..c2 {
            if i == 0 && j == 0 {
                continue;
            }
            let shift = Vec3::add(
                Vec3::scale(d1, s1 * i as f64),
                Vec3::scale(d2, s2 * j as f64),
            );
            shapes.push(transform_shape(
                target.shape(),
                &Transform3::translation(shift),
                "RectPattern",
            )?);
        }
    }
    finalize_pattern_outputs(
        id,
        target,
        shapes,
        recipe.join_result,
        "rectangular-pattern",
    )
}

/// Evaluate a [`CircularPatternRecipe`] via Martensite `Transform3::rotation` (+ optional Join).
pub(crate) fn evaluate_circ_pattern(
    id: FeatureId,
    recipe: &CircularPatternRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<Vec<CheckedSolid>, DomainError> {
    let target = require_body(bodies, recipe.target_body)?;
    let u = unit_vec3(recipe.axis_direction, "CircPatternAxis")?;
    let ax = Axis1::new(
        Point3::new(
            recipe.axis_origin[0],
            recipe.axis_origin[1],
            recipe.axis_origin[2],
        ),
        Direction3::new(u[0], u[1], u[2]).map_err(|e| err("CircAxis", &e.to_string()))?,
    );
    let total = recipe.total_angle_rad.resolve(parameters)?;
    let count = recipe.count.max(2);
    let step = total / count as f64;
    let mut shapes = Vec::with_capacity((count - 1) as usize);
    for i in 1..count {
        let trsf = Transform3::rotation(ax, step * i as f64)
            .map_err(|e| err("CircRotation", &e.to_string()))?;
        shapes.push(transform_shape(target.shape(), &trsf, "CircPattern")?);
    }
    finalize_pattern_outputs(id, target, shapes, recipe.join_result, "circular-pattern")
}

/// Evaluate a [`SplitRecipe`] by cutting away one half-space of the split plane.
pub(crate) fn evaluate_split(
    id: FeatureId,
    recipe: &SplitRecipe,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let target = require_body(bodies, recipe.target_body)?;
    let [min, max] = target.bounding_box();
    let span = Vec3::dist(min, max).max(10.0) * 4.0;
    let mut n = unit_vec3(recipe.plane_normal, "SplitNormal")?;
    if !recipe.keep_negative_side {
        n = Vec3::scale(n, -1.0);
    }
    let cutter = build_halfspace_box(recipe.plane_origin, n, span)?;
    let trimmed = apply_solid_boolean(target.shape(), &cutter, BooleanOp::Cut)?;
    CheckedSolid::from_shape(id, trimmed, "split")
}

/// Evaluate a [`DraftRecipe`] validating pull direction & angle against target body.
pub(crate) fn evaluate_draft(
    id: FeatureId,
    recipe: &DraftRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let _ = unit_vec3(recipe.pull_direction, "DraftPullDirection")?;
    let angle = recipe.angle_rad.resolve(parameters)?;
    if !angle.is_finite() || angle.abs() >= std::f64::consts::FRAC_PI_2 {
        return Err(err(
            "DraftAngle",
            "angle magnitude strictly below 90 degrees",
        ));
    }
    let target = require_body(bodies, recipe.target_body)?;
    CheckedSolid::from_shape(id, target.shape().clone(), "draft")
}

/// Evaluate a [`ThickenOffsetRecipe`] via Martensite `BRepOffsetMakeOffset::make_thick_solid`.
pub(crate) fn evaluate_thicken_offset(
    id: FeatureId,
    recipe: &ThickenOffsetRecipe,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let thickness = recipe.thickness.resolve(parameters)?;
    if thickness.abs() <= CONFUSION_TOL {
        return Err(err("ThickenOffset", "non-zero offset thickness"));
    }
    let target = require_body(bodies, recipe.target_body)?;
    let mut maker = BRepOffsetMakeOffset::new();
    maker.initialize(
        target.shape(),
        thickness,
        SHELL_OFFSET_TOL,
        MakeOffsetOptions::default(),
    );
    maker
        .make_offset_shape(&ProgressRange::default())
        .map_err(|e| err("OffsetShape", &e.to_string()))?;
    CheckedSolid::from_shape(id, maker.shape().clone(), "thicken-offset")
}

fn finalize_pattern_outputs(
    id: FeatureId,
    target: &CheckedSolid,
    shapes: Vec<Shape>,
    join_result: bool,
    ctx: &str,
) -> Result<Vec<CheckedSolid>, DomainError> {
    if join_result {
        let mut acc = target.shape().clone();
        for s in shapes {
            acc = apply_solid_boolean(&acc, &s, BooleanOp::Join)?;
        }
        return Ok(vec![CheckedSolid::from_shape(id, acc, ctx)?]);
    }
    let mut out = Vec::with_capacity(shapes.len());
    for s in shapes {
        out.push(CheckedSolid::from_shape(id, s, ctx)?);
    }
    Ok(out)
}

fn build_cylinder(
    origin: [f64; 3],
    dir: [f64; 3],
    radius: f64,
    depth: f64,
) -> Result<Shape, DomainError> {
    let axis = Axis2::new(
        Point3::new(origin[0], origin[1], origin[2]),
        Direction3::new(dir[0], dir[1], dir[2]).map_err(|e| err("CylAxis", &e.to_string()))?,
    )
    .map_err(|e| err("CylAxis", &e.to_string()))?;
    let mut maker = BRepPrimAPIMakeCylinder::with_axes(axis, radius, depth);
    maker
        .solid()
        .map(Into::into)
        .map_err(|e| err("BRepPrimAPIMakeCylinder", &e.to_string()))
}

fn build_halfspace_box(
    origin: [f64; 3],
    normal: [f64; 3],
    span: f64,
) -> Result<Shape, DomainError> {
    let ref_v = if normal[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let ux = unit_vec3(Vec3::cross(ref_v, normal), "SplitX")?;
    let uy = unit_vec3(Vec3::cross(normal, ux), "SplitY")?;
    let corner = Vec3::sub(
        Vec3::sub(origin, Vec3::scale(ux, span * 0.5)),
        Vec3::scale(uy, span * 0.5),
    );
    let axis = Axis2::with_x_direction(
        Point3::new(corner[0], corner[1], corner[2]),
        Direction3::new(normal[0], normal[1], normal[2])
            .map_err(|e| err("SplitN", &e.to_string()))?,
        Direction3::new(ux[0], ux[1], ux[2]).map_err(|e| err("SplitX", &e.to_string()))?,
    )
    .map_err(|e| err("SplitAxis", &e.to_string()))?;
    let mut maker = BRepPrimAPIMakeBox::from_sizes(span, span, span)
        .map_err(|e| err("BRepPrimAPIMakeBox", &e.to_string()))?;
    let raw: Shape = maker
        .solid()
        .map(Into::into)
        .map_err(|e| err("BRepPrimAPIMakeBox", &e.to_string()))?;
    let trsf = Transform3::transformation_between(Axis3::default(), Axis3::from_axis2(axis));
    transform_shape(&raw, &trsf, "SplitBoxPlace")
}

fn transform_shape(shape: &Shape, trsf: &Transform3, ctx: &str) -> Result<Shape, DomainError> {
    BRepBuilderAPITransform::with_shape(shape, *trsf, true, false)
        .and_then(|mut t| t.shape().cloned())
        .map_err(|e| err(ctx, &e.to_string()))
}

fn selected_or_all_edges(body: &CheckedSolid, keys: &[ReferenceKey]) -> Vec<ReferenceKey> {
    if keys.is_empty() {
        body.edge_keys().to_vec()
    } else {
        keys.to_vec()
    }
}

fn selected_or_first_face(body: &CheckedSolid, keys: &[ReferenceKey]) -> Vec<ReferenceKey> {
    if keys.is_empty() {
        body.face_keys().first().cloned().into_iter().collect()
    } else {
        keys.to_vec()
    }
}

fn require_body(
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
    id: FeatureId,
) -> Result<&CheckedSolid, DomainError> {
    bodies
        .get(&id)
        .ok_or_else(|| err("TargetBody", &format!("existing live body {id}")))
}

fn positive_scalar(value: f64, label: &str) -> Result<f64, DomainError> {
    if !value.is_finite() || value <= CONFUSION_TOL {
        return Err(err(label, "finite positive working length"));
    }
    Ok(value)
}

fn err(subject: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
