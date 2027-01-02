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
        if input.primitives.is_empty() {
            let msg = "freeform primitives []: expected at least one primitive".into();
            return Err(freeform_failure(
                feature,
                EvaluationFailureKind::InvalidReference,
                msg,
            ));
        }
        let shape = build_freeform_primitives(&input)
            .and_then(combine_freeform_shapes)
            .map_err(|m| freeform_failure(feature, EvaluationFailureKind::InvalidResult, m))?;
        self.wrap_freeform_solid(feature, shape)
    }

    fn wrap_freeform_solid(
        &mut self,
        feature: FeatureId,
        shape: Shape,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let res = self
            .source_body_resolution(&shape)
            .map_err(|m| freeform_failure(feature, EvaluationFailureKind::InvalidResult, m))?;
        let topo = BlendNamedTopology::from_freeform_solid(
            self.history,
            self.document,
            feature,
            shape,
            res,
        )
        .map_err(|m| freeform_failure(feature, EvaluationFailureKind::InvalidReference, m))?;
        Ok(NamedSolid::Derived(Box::new(topo)))
    }
}

fn freeform_failure(
    feature: FeatureId,
    kind: EvaluationFailureKind,
    msg: String,
) -> PartFeatureFailure<EvaluationFailure> {
    crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
}

fn build_freeform_primitives(input: &ResolvedFreeform) -> Result<Vec<Shape>, String> {
    input
        .primitives
        .iter()
        .enumerate()
        .map(|(idx, primitive)| {
            let thicken_op = input.thickens.iter().rev().find(|op| op.body_index == idx);
            build_freeform_primitive(primitive, thicken_op)
        })
        .collect()
}

fn build_freeform_primitive(
    primitive: &ResolvedFreeformPrimitive,
    thicken_op: Option<&crate::feature::freeform::ResolvedFreeformThicken>,
) -> Result<Shape, String> {
    match primitive {
        ResolvedFreeformPrimitive::Box(spec) => build_rounded_freeform_box(spec),
        ResolvedFreeformPrimitive::Sphere(spec) => build_freeform_sphere(spec),
        ResolvedFreeformPrimitive::Cylinder(spec) => cylinder::build_freeform_cylinder(spec),
        ResolvedFreeformPrimitive::Torus(spec) => build_freeform_torus(spec),
        ResolvedFreeformPrimitive::Quadball(spec) => build_freeform_quadball(spec),
        ResolvedFreeformPrimitive::Plane(spec) => match thicken_op {
            Some(op) => thicken::build_thickened_plane_solid(spec, op),
            None => plane::build_freeform_plane_shell(spec),
        },
    }
}

fn build_rounded_freeform_box(spec: &ResolvedFreeformBox) -> Result<Shape, String> {
    let raw_box = make_raw_freeform_box(spec)?;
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

fn make_raw_freeform_box(spec: &ResolvedFreeformBox) -> Result<Shape, String> {
    let (hx, hy) = (spec.length_cm * 0.5, spec.width_cm * 0.5);
    let (z0, z1) = match spec.direction {
        FreeformBoxDirection::OneSide => (0.0, spec.height_cm),
        FreeformBoxDirection::Symmetric => (-spec.height_cm * 0.5, spec.height_cm * 0.5),
    };
    Ok(
        BRepPrimAPIMakeBox::from_points(Point3::new(-hx, -hy, z0), Point3::new(hx, hy, z1))
            .map_err(|c| format!("freeform box primitive: {c}"))?
            .shape()
            .map_err(|c| format!("freeform box shape: {c}"))?
            .clone(),
    )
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
    let trsf = plane_displacement(plane, center_cm)?;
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

fn plane_displacement(plane: &SketchPlane, center_cm: [f64; 2]) -> Result<Transform3, String> {
    let from = Axis3::new(
        Point3::new(0.0, 0.0, 0.0),
        Direction3::new(0.0, 0.0, 1.0).map_err(|cause| format!("world z dir: {cause}"))?,
        Direction3::new(1.0, 0.0, 0.0).map_err(|cause| format!("world x dir: {cause}"))?,
    )
    .map_err(|cause| format!("world ax3: {cause}"))?;
    let to = plane_target_axis(plane, center_cm)?;
    let mut trsf = Transform3::default();
    trsf.set_displacement(from, to);
    Ok(trsf)
}

fn plane_target_axis(plane: &SketchPlane, center_cm: [f64; 2]) -> Result<Axis3, String> {
    let recipe = plane.recipe();
    let (origin, x, y, n) = (recipe.origin, recipe.x_axis, recipe.y_axis, plane.normal());
    let center = [0, 1, 2].map(|i| origin[i] + x[i] * center_cm[0] + y[i] * center_cm[1]);
    Axis3::new(
        Point3::new(center[0], center[1], center[2]),
        Direction3::new(n[0], n[1], n[2]).map_err(|cause| format!("plane normal dir: {cause}"))?,
        Direction3::new(x[0], x[1], x[2]).map_err(|cause| format!("plane x dir: {cause}"))?,
    )
    .map_err(|cause| format!("plane ax3: {cause}"))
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
    if shapes
        .iter()
        .all(|s| matches!(s.shape_type(), Ok(ShapeEnum::Shell)))
    {
        return merge_freeform_shells(shapes);
    }
    let (builder, mut compound) = (BRepBuilder::default(), Compound::default());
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
