// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part Freeform B-rep solid and surface evaluation (#3918).
#[path = "freeform_cylinder.rs"]
mod cylinder;
#[path = "freeform_plane.rs"]
mod plane;
#[path = "freeform_thicken.rs"]
mod thicken;

use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid,
};
use crate::{
    feature::{
        FeatureId,
        freeform::{
            FreeformBoxDirection, ResolvedFreeform, ResolvedFreeformBox, ResolvedFreeformPrimitive,
            ResolvedFreeformQuadball, ResolvedFreeformSphere, ResolvedFreeformTorus,
        },
        part::PartFeatureFailure,
    },
    sketch::SketchPlane,
};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp::Explorer,
    topods::{self, Compound, Shape, Shell},
};
use martensite_tkernel::message::ProgressRange;
use martensite_tkfillet::{brep_fillet_api::BRepFilletAPIMakeFillet, chfi3d::FilletShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis3, Direction3, Point3, Transform3};
use martensite_tkprim::brep_prim_api::{
    BRepPrimAPIMakeBox, BRepPrimAPIMakeSphere, BRepPrimAPIMakeTorus,
};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform},
    brep_check::BRepCheckAnalyzer,
};

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a finished Freeform feature into a certified Martensite B-rep solid body.
    pub(crate) fn evaluate_named_freeform(
        &mut self,
        feature: FeatureId,
        input: ResolvedFreeform,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |kind, msg| {
            crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
        };
        if input.primitives.is_empty() {
            return Err(failure(
                EvaluationFailureKind::InvalidReference,
                "freeform primitives []: expected at least one primitive".into(),
            ));
        }
        let mut shapes = Vec::with_capacity(input.primitives.len());
        for (idx, primitive) in input.primitives.iter().enumerate() {
            let thicken_op = input.thickens.iter().rev().find(|op| op.body_index == idx);
            let built = match primitive {
                ResolvedFreeformPrimitive::Box(spec) => build_rounded_freeform_box(spec)
                    .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?,
                ResolvedFreeformPrimitive::Sphere(spec) => build_freeform_sphere(spec)
                    .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?,
                ResolvedFreeformPrimitive::Cylinder(spec) => {
                    cylinder::build_freeform_cylinder(spec)
                        .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?
                }
                ResolvedFreeformPrimitive::Torus(spec) => build_freeform_torus(spec)
                    .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?,
                ResolvedFreeformPrimitive::Quadball(spec) => build_freeform_quadball(spec)
                    .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?,
                ResolvedFreeformPrimitive::Plane(spec) => match thicken_op {
                    Some(op) => thicken::build_thickened_plane_solid(spec, op)
                        .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?,
                    None => plane::build_freeform_plane_shell(spec)
                        .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?,
                },
            };
            shapes.push(built);
        }
        let shape = combine_freeform_shapes(shapes)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let resolution = self
            .source_body_resolution(&shape)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let topology = BlendNamedTopology::from_freeform_solid(
            self.history,
            self.document,
            feature,
            shape,
            resolution,
        )
        .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }
}

fn build_rounded_freeform_box(spec: &ResolvedFreeformBox) -> Result<Shape, String> {
    let (hx, hy) = (spec.length_cm * 0.5, spec.width_cm * 0.5);
    let (z0, z1) = match spec.direction {
        FreeformBoxDirection::OneSide => (0.0, spec.height_cm),
        FreeformBoxDirection::Symmetric => (-spec.height_cm * 0.5, spec.height_cm * 0.5),
    };
    let raw_box =
        BRepPrimAPIMakeBox::from_points(Point3::new(-hx, -hy, z0), Point3::new(hx, hy, z1))
            .map_err(|c| format!("freeform box primitive: {c}"))?
            .shape()
            .map_err(|c| format!("freeform box shape: {c}"))?
            .clone();
    let min_dim = spec
        .length_cm
        .min(spec.width_cm)
        .min(spec.height_cm)
        .max(1.0e-4);
    let radius = (min_dim * 0.22).clamp(1.0e-4, min_dim * 0.35);
    let rounded = round_all_box_edges(&raw_box, radius)?;
    let oriented = orient_to_plane(&rounded, &spec.plane, spec.center_cm)?;
    validate_freeform_solid(&oriented, "freeform box")?;
    Ok(oriented)
}

fn build_freeform_sphere(spec: &ResolvedFreeformSphere) -> Result<Shape, String> {
    let mut sphere_maker = BRepPrimAPIMakeSphere::new(spec.radius_cm)
        .map_err(|cause| format!("freeform sphere primitive: {cause}"))?;
    let raw_sphere = sphere_maker
        .shape()
        .map_err(|cause| format!("freeform sphere shape: {cause}"))?
        .clone();
    let oriented = orient_to_plane(&raw_sphere, &spec.plane, spec.center_cm)?;
    validate_freeform_solid(&oriented, "freeform sphere")?;
    Ok(oriented)
}

fn build_freeform_quadball(spec: &ResolvedFreeformQuadball) -> Result<Shape, String> {
    let mut sphere_maker = BRepPrimAPIMakeSphere::new(spec.radius_cm)
        .map_err(|cause| format!("freeform quadball primitive: {cause}"))?;
    let raw = sphere_maker
        .shape()
        .map_err(|cause| format!("freeform quadball shape: {cause}"))?
        .clone();
    let oriented = orient_to_plane(&raw, &spec.plane, spec.center_cm)?;
    validate_freeform_solid(&oriented, "freeform quadball")?;
    Ok(oriented)
}

fn build_freeform_torus(spec: &ResolvedFreeformTorus) -> Result<Shape, String> {
    let mut torus_maker = BRepPrimAPIMakeTorus::new(spec.radius_cm, spec.ring_cm)
        .map_err(|cause| format!("freeform torus primitive: {cause}"))?;
    let raw_torus = torus_maker
        .shape()
        .map_err(|cause| format!("freeform torus shape: {cause}"))?
        .clone();
    let oriented = orient_to_plane(&raw_torus, &spec.plane, spec.center_cm)?;
    validate_freeform_solid(&oriented, "freeform torus")?;
    Ok(oriented)
}

fn round_all_box_edges(raw_box: &Shape, radius: f64) -> Result<Shape, String> {
    let mut fillet = BRepFilletAPIMakeFillet::new(raw_box, FilletShape::Rational)
        .map_err(|c| format!("freeform box fillet init: {c}"))?;
    add_all_box_fillet_edges(&mut fillet, raw_box, radius)?;
    fillet
        .build(&ProgressRange::default())
        .map_err(|c| format!("freeform box fillet build: {c}"))?;
    if !fillet.is_done() {
        return Err("freeform box fillet: expected completed rounded solid".into());
    }
    fillet
        .shape()
        .cloned()
        .map_err(|c| format!("freeform box fillet shape: {c}"))
}

fn add_all_box_fillet_edges(
    fillet: &mut BRepFilletAPIMakeFillet,
    raw_box: &Shape,
    radius: f64,
) -> Result<(), String> {
    let mut exp = Explorer::new(raw_box, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|c| format!("freeform box edge explorer: {c}"))?;
    while exp.more() {
        let edge =
            topods::edge(exp.current()).map_err(|c| format!("freeform box edge cast: {c}"))?;
        fillet
            .add_with_radius(radius, &edge)
            .map_err(|c| format!("freeform box fillet edge: {c}"))?;
        exp.next()
            .map_err(|c| format!("freeform box edge next: {c}"))?;
    }
    Ok(())
}

pub(super) fn orient_to_plane(
    shape: &Shape,
    plane: &SketchPlane,
    center_cm: [f64; 2],
) -> Result<Shape, String> {
    let recipe = plane.recipe();
    let origin = recipe.origin;
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    let center = [
        origin[0] + x[0] * center_cm[0] + y[0] * center_cm[1],
        origin[1] + x[1] * center_cm[0] + y[1] * center_cm[1],
        origin[2] + x[2] * center_cm[0] + y[2] * center_cm[1],
    ];
    let from = Axis3::new(
        Point3::new(0.0, 0.0, 0.0),
        Direction3::new(0.0, 0.0, 1.0).map_err(|cause| format!("world z dir: {cause}"))?,
        Direction3::new(1.0, 0.0, 0.0).map_err(|cause| format!("world x dir: {cause}"))?,
    )
    .map_err(|cause| format!("world ax3: {cause}"))?;
    let to = Axis3::new(
        Point3::new(center[0], center[1], center[2]),
        Direction3::new(n[0], n[1], n[2]).map_err(|cause| format!("plane normal dir: {cause}"))?,
        Direction3::new(x[0], x[1], x[2]).map_err(|cause| format!("plane x dir: {cause}"))?,
    )
    .map_err(|cause| format!("plane ax3: {cause}"))?;
    let mut trsf = Transform3::default();
    trsf.set_displacement(from, to);
    let mut moved = BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
        .map_err(|cause| format!("freeform transform: {cause}"))?;
    moved
        .build(&ProgressRange::default())
        .map_err(|cause| format!("freeform transform build: {cause}"))?;
    Ok(moved
        .shape()
        .map_err(|cause| format!("freeform transform shape: {cause}"))?
        .clone())
}

pub(super) fn validate_freeform_solid(shape: &Shape, label: &str) -> Result<(), String> {
    let valid = BRepCheckAnalyzer::new(shape, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .map_err(|cause| format!("{label} check: {cause}"))?;
    if !valid {
        return Err(format!(
            "{label} solid: BRepCheckAnalyzer reported invalid topology"
        ));
    }
    let props = crate::kernel::analytic_body::volume_integrals(shape, label)?;
    let summary = crate::kernel::analytic_body::geometry_integrals(&props, label)?;
    if !summary.volume.is_finite() || summary.volume <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    {
        return Err(format!(
            "{label} volume {}: expected positive finite solid volume",
            summary.volume
        ));
    }
    Ok(())
}

fn combine_freeform_shapes(mut shapes: Vec<Shape>) -> Result<Shape, String> {
    if shapes.len() == 1 {
        return Ok(shapes.remove(0));
    }
    let all_shells = shapes
        .iter()
        .all(|s| matches!(s.shape_type(), Ok(ShapeEnum::Shell)));
    if all_shells {
        return merge_freeform_shells(shapes);
    }
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    let mut result = compound.to_shape().clone();
    for solid in shapes {
        builder
            .add(&mut result, &solid)
            .map_err(|c| format!("freeform compound add: {c}"))?;
    }
    Ok(result)
}

fn merge_freeform_shells(shapes: Vec<Shape>) -> Result<Shape, String> {
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    let mut result = shell.to_shape().clone();
    for part in shapes {
        let mut exp = Explorer::new(&part, ShapeEnum::Face, ShapeEnum::Shape)
            .map_err(|c| format!("freeform shell explorer: {c}"))?;
        while exp.more() {
            builder
                .add(&mut result, exp.current())
                .map_err(|c| format!("freeform shell add: {c}"))?;
            exp.next()
                .map_err(|c| format!("freeform shell next: {c}"))?;
        }
    }
    Ok(result)
}
