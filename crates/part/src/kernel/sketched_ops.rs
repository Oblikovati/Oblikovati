// SPDX-License-Identifier: GPL-2.0-only
//! Real Martensite sketched solid/surface builders: Extrude, Revolve, Sweep, and Loft.

use super::{
    profile_wire::{
        apply_solid_boolean, build_open_polyline_wire, build_sketch_face, build_sketch_wire,
        unit_vec3,
    },
    provenance::CheckedSolid,
};
use crate::graph::{BooleanOp, ExtrudeRecipe, LoftRecipe, RevolveRecipe, SweepRecipe};
use crate::tolerances::{CONFUSION_TOL, GEOMETRIC_COINCIDENCE_TOL};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::message::ProgressRange;
use martensite_tkmath::gp::{Axis1, Direction3, Point3, Transform3, Vector3};
use martensite_tkoffset::brep_offset_api::{BRepOffsetAPIMakePipe, BRepOffsetAPIThruSections};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakePrism, BRepPrimAPIMakeRevol};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};
use oblikovati_foundation::{DomainError, FeatureId, SketchId, Vec3};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, Sketch2D, SketchPlane};
use std::collections::BTreeMap;

/// Evaluate an [`ExtrudeRecipe`] directly onto Martensite `BRepPrimAPIMakePrism` (+ Boolean).
pub(crate) fn evaluate_extrude(
    id: FeatureId,
    recipe: &ExtrudeRecipe,
    sketches: &DocumentSketches,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let dist = recipe.distance.resolve(parameters)?;
    if dist.abs() <= CONFUSION_TOL {
        return Err(err("Extrude", "non-zero extrusion distance"));
    }
    let (sketch, plane) = resolve_sketch(sketches, recipe.sketch_id)?;
    let face = build_sketch_face(sketch, &plane)?;
    let n = plane.normal();
    let base_shape = if recipe.symmetric {
        let shift = Transform3::translation(Vec3::scale(n, -0.5 * dist));
        let moved = BRepBuilderAPITransform::with_shape(face.as_ref(), shift, true, false)
            .and_then(|mut t| t.shape().cloned())
            .map_err(|e| err("SymmetricShift", &e.to_string()))?;
        make_prism(&moved, Vec3::scale(n, dist))?
    } else {
        make_prism(face.as_ref(), Vec3::scale(n, dist))?
    };
    let final_shape =
        combine_with_target(base_shape, recipe.operation, recipe.target_body, bodies)?;
    CheckedSolid::from_shape(id, final_shape, "extrude")
}

/// Evaluate a [`RevolveRecipe`] directly onto Martensite `BRepPrimAPIMakeRevol` (+ Boolean).
pub(crate) fn evaluate_revolve(
    id: FeatureId,
    recipe: &RevolveRecipe,
    sketches: &DocumentSketches,
    parameters: &ParameterSheet,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let angle = recipe.angle_rad.resolve(parameters)?;
    if angle.abs() <= CONFUSION_TOL {
        return Err(err("Revolve", "non-zero revolution angle"));
    }
    let (sketch, plane) = resolve_sketch(sketches, recipe.sketch_id)?;
    let face = build_sketch_face(sketch, &plane)?;
    let dir = unit_vec3(recipe.axis_direction, "RevolveAxis")?;
    let axis = Axis1::new(
        Point3::new(
            recipe.axis_origin[0],
            recipe.axis_origin[1],
            recipe.axis_origin[2],
        ),
        Direction3::new(dir[0], dir[1], dir[2]).map_err(|e| err("RevolveAxis", &e.to_string()))?,
    );
    let mut maker = BRepPrimAPIMakeRevol::new(face.as_ref(), axis, angle, false)
        .map_err(|e| err("BRepPrimAPIMakeRevol", &e.to_string()))?;
    let shape = maker
        .shape()
        .map_err(|e| err("BRepPrimAPIMakeRevol", &e.to_string()))?
        .clone();
    let final_shape = combine_with_target(shape, recipe.operation, recipe.target_body, bodies)?;
    CheckedSolid::from_shape(id, final_shape, "revolve")
}

/// Evaluate a [`SweepRecipe`] directly onto Martensite `BRepOffsetAPIMakePipe` (+ Boolean).
pub(crate) fn evaluate_sweep(
    id: FeatureId,
    recipe: &SweepRecipe,
    sketches: &DocumentSketches,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    let (sketch, plane) = resolve_sketch(sketches, recipe.profile_sketch_id)?;
    let face = build_sketch_face(sketch, &plane)?;
    let spine = build_open_polyline_wire(&recipe.path_points)?;
    let mut maker = BRepOffsetAPIMakePipe::new(&spine, face.as_ref())
        .map_err(|e| err("BRepOffsetAPIMakePipe", &e.to_string()))?;
    let shape = maker
        .shape()
        .map_err(|e| err("BRepOffsetAPIMakePipe", &e.to_string()))?
        .clone();
    let final_shape = combine_with_target(shape, recipe.operation, recipe.target_body, bodies)?;
    CheckedSolid::from_shape(id, final_shape, "sweep")
}

/// Evaluate a [`LoftRecipe`] directly onto Martensite `BRepOffsetAPIThruSections` (+ Boolean).
pub(crate) fn evaluate_loft(
    id: FeatureId,
    recipe: &LoftRecipe,
    sketches: &DocumentSketches,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<CheckedSolid, DomainError> {
    if recipe.section_sketches.len() < 2 {
        return Err(err("Loft", "at least 2 section sketches"));
    }
    let mut maker =
        BRepOffsetAPIThruSections::new(recipe.solid, recipe.ruled, GEOMETRIC_COINCIDENCE_TOL);
    for &sid in &recipe.section_sketches {
        let (sketch, plane) = resolve_sketch(sketches, sid)?;
        let wire = build_sketch_wire(sketch, &plane)?;
        maker.add_wire(&wire);
    }
    maker
        .build(&ProgressRange::default())
        .map_err(|e| err("BRepOffsetAPIThruSections", &e.to_string()))?;
    let shape = maker
        .shape()
        .map_err(|e| err("BRepOffsetAPIThruSections", &e.to_string()))?
        .clone();
    let final_shape = combine_with_target(shape, recipe.operation, recipe.target_body, bodies)?;
    CheckedSolid::from_shape(id, final_shape, "loft")
}

fn make_prism(profile: &Shape, vec: [f64; 3]) -> Result<Shape, DomainError> {
    let mut maker =
        BRepPrimAPIMakePrism::new(profile, Vector3::new(vec[0], vec[1], vec[2]), false, true)
            .map_err(|e| err("BRepPrimAPIMakePrism", &e.to_string()))?;
    maker
        .shape()
        .cloned()
        .map_err(|e| err("BRepPrimAPIMakePrism", &e.to_string()))
}

fn resolve_sketch(
    sketches: &DocumentSketches,
    id: SketchId,
) -> Result<(&Sketch2D, SketchPlane), DomainError> {
    let placed = sketches
        .get(DocumentSketchId(id.raw()))
        .map_err(|e| err("DocumentSketch", &e.to_string()))?;
    let plane = placed
        .plane(None)
        .map_err(|e| err("SketchPlane", &e.to_string()))?;
    Ok((placed.geometry(), plane))
}

fn combine_with_target(
    tool: Shape,
    op: BooleanOp,
    target_body: Option<FeatureId>,
    bodies: &BTreeMap<FeatureId, CheckedSolid>,
) -> Result<Shape, DomainError> {
    if op == BooleanOp::NewBody {
        return Ok(tool);
    }
    let base = match target_body {
        Some(tid) => bodies
            .get(&tid)
            .ok_or_else(|| err("BooleanTarget", &format!("existing body {tid}")))?,
        None => bodies
            .values()
            .next_back()
            .ok_or_else(|| err("BooleanTarget", "existing live body for boolean"))?,
    };
    apply_solid_boolean(base.shape(), &tool, op)
}

fn err(subject: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
