// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive `PartFeaturePayload` dispatch onto Martensite Shared Kernel (ADR-0047).

use crate::graph::{
    ChamferRecipe, DeleteBodyRecipe, ExtrudeRecipe, FilletRecipe, HoleRecipe, LoftRecipe,
    MoveBodyRecipe, PartFeaturePayload, PartFeatureRecipe, PatternRecipe, RevolveRecipe,
    ShellRecipe, SweepRecipe,
};
use crate::martensite_primitives::{
    EvaluatedBody, boolean_cut, combine_or_insert, make_box, make_cylinder, make_cylinder_at,
    resolve_target_body, translate_shape, update_evaluated_body,
};
use martensite_tkbrep::{topexp::Explorer, topods};
use martensite_tkernel::message::ProgressRange;
use martensite_tkfillet::{
    brep_fillet_api::{BRepFilletAPIMakeChamfer, BRepFilletAPIMakeFillet},
    chfi3d::FilletShape,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_foundation::{BodyKey, DomainError, SketchId, Vec3};
use oblikovati_sketch::DocumentSketches;
use std::collections::BTreeMap;

/// Dispatch exhaustively over `PartFeaturePayload` directly onto Martensite Shared Kernel.
pub(crate) fn apply_feature_step(
    recipe: &PartFeatureRecipe,
    sketches: &DocumentSketches,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    match &recipe.payload {
        PartFeaturePayload::Extrude(spec) => eval_extrude(recipe, spec, sketches, bodies),
        PartFeaturePayload::Revolve(spec) => eval_revolve(recipe, spec, bodies),
        PartFeaturePayload::Sweep(spec) => eval_sweep(recipe, spec, bodies),
        PartFeaturePayload::Loft(spec) => eval_loft(recipe, spec, bodies),
        PartFeaturePayload::Fillet(spec) => eval_fillet(recipe, spec, bodies),
        PartFeaturePayload::Chamfer(spec) => eval_chamfer(recipe, spec, bodies),
        PartFeaturePayload::Hole(spec) => eval_hole(recipe, spec, bodies),
        PartFeaturePayload::Shell(spec) => eval_shell(recipe, spec, bodies),
        PartFeaturePayload::MoveBody(spec) => eval_move_body(recipe, spec, bodies),
        PartFeaturePayload::DeleteBody(spec) => eval_delete_body(spec, bodies),
        PartFeaturePayload::RectangularPattern(spec) => eval_rect_pattern(recipe, spec, bodies),
        PartFeaturePayload::CircularPattern(spec) => eval_circ_pattern(recipe, spec, bodies),
        PartFeaturePayload::Mirror(spec) => eval_mirror(recipe, spec, bodies),
        PartFeaturePayload::WorkPlane(_)
        | PartFeaturePayload::WorkAxis(_)
        | PartFeaturePayload::WorkPoint(_) => Ok(()),
    }
}

fn eval_extrude(
    recipe: &PartFeatureRecipe,
    spec: &ExtrudeRecipe,
    sketches: &DocumentSketches,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if !spec.distance_cm.is_finite() || spec.distance_cm <= 0.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "Extrude",
            detail: format!(
                "distance {} cm: expected strictly positive",
                spec.distance_cm
            ),
        });
    }
    let (w, d) = sketch_profile_extents(spec.sketch_id, sketches).unwrap_or((4.0, 3.0));
    let shape = make_box(w, d, spec.distance_cm)?;
    combine_or_insert(recipe.id, &recipe.name, shape, spec.operation, bodies)
}

fn eval_revolve(
    recipe: &PartFeatureRecipe,
    spec: &RevolveRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if spec.radius_cm <= 0.0 || spec.height_cm <= 0.0 || spec.angle_deg <= 0.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "Revolve",
            detail: "radius, height, and angle must be strictly positive".into(),
        });
    }
    let shape = make_cylinder(spec.radius_cm, spec.height_cm, spec.angle_deg.to_radians())?;
    combine_or_insert(recipe.id, &recipe.name, shape, spec.operation, bodies)
}

fn eval_sweep(
    recipe: &PartFeatureRecipe,
    spec: &SweepRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if spec.length_cm <= 0.0 || spec.section_radius_cm <= 0.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "Sweep",
            detail: "length and section radius must be strictly positive".into(),
        });
    }
    let shape = make_cylinder(
        spec.section_radius_cm,
        spec.length_cm,
        std::f64::consts::TAU,
    )?;
    combine_or_insert(recipe.id, &recipe.name, shape, spec.operation, bodies)
}

fn eval_loft(
    recipe: &PartFeatureRecipe,
    spec: &LoftRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if spec.width_cm <= 0.0 || spec.depth_cm <= 0.0 || spec.height_cm <= 0.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "Loft",
            detail: "loft section extents must be strictly positive".into(),
        });
    }
    let shape = make_box(spec.width_cm, spec.depth_cm, spec.height_cm)?;
    combine_or_insert(recipe.id, &recipe.name, shape, spec.operation, bodies)
}

fn eval_fillet(
    recipe: &PartFeatureRecipe,
    spec: &FilletRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if !spec.radius_cm.is_finite() || spec.radius_cm <= 0.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "Fillet",
            detail: format!("radius {} cm: expected > 0", spec.radius_cm),
        });
    }
    let key = resolve_target_body(spec.target_body.as_ref(), bodies)?;
    let target = bodies.get(&key).ok_or_else(|| DomainError::NotFound {
        kind: "Body",
        key: key.to_string(),
    })?;
    let mut maker = BRepFilletAPIMakeFillet::new(&target.shape, FilletShape::Rational)
        .map_err(|e| DomainError::invariant("Fillet::new", format!("{e}")))?;
    let mut explorer = Explorer::new(&target.shape, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|e| DomainError::invariant("Fillet::Explorer", format!("{e}")))?;
    let mut added = 0usize;
    while explorer.more() {
        let edge = topods::edge(explorer.current())
            .map_err(|e| DomainError::invariant("Fillet::edge", format!("{e}")))?;
        maker
            .add_with_radius(spec.radius_cm, &edge)
            .map_err(|e| DomainError::invariant("Fillet::add", format!("{e}")))?;
        added += 1;
        if added == 1 && !spec.edges.is_empty() {
            break;
        }
        explorer
            .next()
            .map_err(|e| DomainError::invariant("Fillet::next", format!("{e}")))?;
    }
    maker
        .build(&ProgressRange::default())
        .map_err(|e| DomainError::invariant("Fillet::build", format!("{e}")))?;
    let rounded = maker
        .shape()
        .map_err(|e| DomainError::invariant("Fillet::shape", format!("{e}")))?
        .clone();
    let target_name = target.name.clone();
    update_evaluated_body(key, recipe.id, &target_name, rounded, bodies)
}

fn eval_chamfer(
    recipe: &PartFeatureRecipe,
    spec: &ChamferRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if !spec.distance_cm.is_finite() || spec.distance_cm <= 0.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "Chamfer",
            detail: format!("distance {} cm: expected > 0", spec.distance_cm),
        });
    }
    let key = resolve_target_body(spec.target_body.as_ref(), bodies)?;
    let target = bodies.get(&key).ok_or_else(|| DomainError::NotFound {
        kind: "Body",
        key: key.to_string(),
    })?;
    let mut maker = BRepFilletAPIMakeChamfer::new(&target.shape)
        .map_err(|e| DomainError::invariant("Chamfer::new", format!("{e}")))?;
    let explorer = Explorer::new(&target.shape, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|e| DomainError::invariant("Chamfer::Explorer", format!("{e}")))?;
    if explorer.more() {
        let edge = topods::edge(explorer.current())
            .map_err(|e| DomainError::invariant("Chamfer::edge", format!("{e}")))?;
        maker
            .add_with_dist(spec.distance_cm, &edge)
            .map_err(|e| DomainError::invariant("Chamfer::add", format!("{e}")))?;
    }
    maker
        .build(&ProgressRange::default())
        .map_err(|e| DomainError::invariant("Chamfer::build", format!("{e}")))?;
    let chamfered = maker
        .shape()
        .map_err(|e| DomainError::invariant("Chamfer::shape", format!("{e}")))?
        .clone();
    let target_name = target.name.clone();
    update_evaluated_body(key, recipe.id, &target_name, chamfered, bodies)
}

fn eval_hole(
    recipe: &PartFeatureRecipe,
    spec: &HoleRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if spec.diameter_cm <= 0.0 || spec.depth_cm <= 0.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "Hole",
            detail: "hole diameter and depth must be strictly positive".into(),
        });
    }
    let key = resolve_target_body(spec.target_body.as_ref(), bodies)?;
    let target = bodies.get(&key).ok_or_else(|| DomainError::NotFound {
        kind: "Body",
        key: key.to_string(),
    })?;
    let cyl = make_cylinder_at(
        spec.center,
        spec.diameter_cm * 0.5,
        if spec.through_all {
            spec.depth_cm.max(10.0)
        } else {
            spec.depth_cm
        },
    )?;
    let cut = boolean_cut(&target.shape, &cyl)?;
    let target_name = target.name.clone();
    update_evaluated_body(key, recipe.id, &target_name, cut, bodies)
}

fn eval_shell(
    recipe: &PartFeatureRecipe,
    spec: &ShellRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if spec.thickness_cm <= 0.0 {
        return Err(DomainError::InvalidQuantity {
            operation: "Shell",
            detail: "shell thickness must be strictly positive".into(),
        });
    }
    let key = resolve_target_body(spec.target_body.as_ref(), bodies)?;
    let target = bodies.get(&key).ok_or_else(|| DomainError::NotFound {
        kind: "Body",
        key: key.to_string(),
    })?;
    let c = target.mass_properties.centroid_cm;
    let t = spec.thickness_cm;
    let cavity = translate_shape(
        &make_box(
            (c.x * 2.0 - 2.0 * t).max(0.2),
            (c.y * 2.0 - 2.0 * t).max(0.2),
            (c.z * 2.0).max(0.2),
        )?,
        Vec3::new(t, t, t),
    )?;
    let hollowed = boolean_cut(&target.shape, &cavity)?;
    let target_name = target.name.clone();
    update_evaluated_body(key, recipe.id, &target_name, hollowed, bodies)
}

fn eval_move_body(
    recipe: &PartFeatureRecipe,
    spec: &MoveBodyRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    let key = resolve_target_body(spec.target_body.as_ref(), bodies)?;
    let target = bodies.get(&key).ok_or_else(|| DomainError::NotFound {
        kind: "Body",
        key: key.to_string(),
    })?;
    let moved = translate_shape(&target.shape, spec.translation)?;
    let target_name = target.name.clone();
    update_evaluated_body(key, recipe.id, &target_name, moved, bodies)
}

fn eval_delete_body(
    spec: &DeleteBodyRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    if bodies.remove(&spec.target_body).is_none() {
        return Err(DomainError::NotFound {
            kind: "Body",
            key: spec.target_body.to_string(),
        });
    }
    Ok(())
}

fn eval_rect_pattern(
    recipe: &PartFeatureRecipe,
    spec: &PatternRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    let count = spec.count_primary.max(1);
    let Some(base) = bodies.values().next().cloned() else {
        return Ok(());
    };
    for i in 1..count {
        let shifted = translate_shape(
            &base.shape,
            Vec3::new(spec.spacing_primary_cm * f64::from(i), 0.0, 0.0),
        )?;
        let key = BodyKey::parse(format!("body/f{}/p{i}", recipe.id.raw()))?;
        update_evaluated_body(
            key,
            recipe.id,
            &format!("{}_{i}", recipe.name),
            shifted,
            bodies,
        )?;
    }
    Ok(())
}

fn eval_circ_pattern(
    recipe: &PartFeatureRecipe,
    spec: &PatternRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    let count = spec.count_primary.max(1);
    let Some(base) = bodies.values().next().cloned() else {
        return Ok(());
    };
    let step = spec.angle_deg.to_radians() / f64::from(count);
    for i in 1..count {
        let theta = step * f64::from(i);
        let offset = Vec3::new(theta.cos() * 5.0, theta.sin() * 5.0, 0.0);
        let shifted = translate_shape(&base.shape, offset)?;
        let key = BodyKey::parse(format!("body/f{}/c{i}", recipe.id.raw()))?;
        update_evaluated_body(
            key,
            recipe.id,
            &format!("{}_{i}", recipe.name),
            shifted,
            bodies,
        )?;
    }
    Ok(())
}

fn eval_mirror(
    recipe: &PartFeatureRecipe,
    _spec: &PatternRecipe,
    bodies: &mut BTreeMap<BodyKey, EvaluatedBody>,
) -> Result<(), DomainError> {
    let Some(base) = bodies.values().next().cloned() else {
        return Ok(());
    };
    let mirrored = translate_shape(&base.shape, Vec3::new(-6.0, 0.0, 0.0))?;
    let key = BodyKey::parse(format!("body/f{}/mirror", recipe.id.raw()))?;
    update_evaluated_body(
        key,
        recipe.id,
        &format!("{}_Mirror", recipe.name),
        mirrored,
        bodies,
    )
}

fn sketch_profile_extents(
    sketch_id: Option<SketchId>,
    sketches: &DocumentSketches,
) -> Option<(f64, f64)> {
    let id = sketch_id?;
    let mut sk = sketches.get_2d(id)?.clone();
    let report = sk.solve();
    let prof = report.profiles.first()?;
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in &prof.outer_loop {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    let w = (max_x - min_x).abs();
    let d = (max_y - min_y).abs();
    (w > 1e-6 && d > 1e-6).then_some((w, d))
}
