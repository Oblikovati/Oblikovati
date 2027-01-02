// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate first-class `Surfacing` features into ordinary Martensite `NamedSolid` surface bodies
//! carrying their producing `FeatureId` (M49 Step 2, #4251, #4261).

use super::eval_helpers::prism_failure_kind;
use super::*;
use crate::feature::{
    FeatureId,
    non_parametric_base::{BrepBodyModel, NonParametricBaseOutputType},
    part::PartFeatureFailure,
    surfacing_feature::{OutputRole, ResolvedSurfacingFeature},
};
use crate::kernel::{
    BlendNamedTopology, EvaluationFailureKind,
    transient_brep::{
        FaceOrder, build_model_definition_shape, certify_shape, try_build_facet_sheet,
    },
};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp::Explorer,
    topods::{Shape, Shell},
};
use martensite_tkg3d::top_abs::ShapeEnum;

fn wrap_faces_as_shell(shape: Shape) -> Result<Shape, String> {
    if matches!(shape.shape_type(), Ok(ShapeEnum::Shell)) || is_populated_shell_compound(&shape)? {
        return Ok(shape);
    }
    let (builder, mut shell, mut count) = (BRepBuilder::default(), Shell::default(), 0usize);
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    let mut exp = Explorer::new(&shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|e| format!("surfacing shell explorer: {e}"))?;
    for face in &mut exp {
        builder
            .add(&mut shell_shape, &face)
            .map_err(|e| format!("surfacing shell add face: {e}"))?;
        count += 1;
    }
    if count == 0 {
        return Err("surfacing feature produced no faces".into());
    }
    Ok(shell_shape)
}

fn is_populated_shell_compound(shape: &Shape) -> Result<bool, String> {
    if !matches!(shape.shape_type(), Ok(ShapeEnum::Compound)) {
        return Ok(false);
    }
    let shell_exp = Explorer::new(shape, ShapeEnum::Shell, ShapeEnum::Shape)
        .map_err(|e| format!("surfacing compound shell explorer: {e}"))?;
    let face_exp = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|e| format!("surfacing compound face explorer: {e}"))?;
    Ok(shell_exp.more() && face_exp.more())
}

/// Whether the shape is a solid, or a compound in which each shell belongs to a solid.
fn is_made_of_solids(shape: &Shape) -> Result<bool, String> {
    if matches!(shape.shape_type(), Ok(ShapeEnum::Solid)) {
        return Ok(true);
    }
    let count = |kind, outside| {
        let found = Explorer::new(shape, kind, outside);
        found
            .map(Iterator::count)
            .map_err(|e| format!("surfacing solid explorer: {e}"))
    };
    let free_shells = count(ShapeEnum::Shell, ShapeEnum::Solid)?;
    Ok(free_shells == 0 && count(ShapeEnum::Solid, ShapeEnum::Shape)? > 0)
}

fn ensure_wire_edges(shape: Shape) -> Result<Shape, String> {
    let edge_exp = Explorer::new(&shape, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|e| format!("surfacing wire edge explorer: {e}"))?;
    if !edge_exp.more() {
        return Err("surfacing curve feature produced no edges".into());
    }
    Ok(shape)
}

fn classify_surfacing_output(
    raw_shape: Shape,
    has_faces: bool,
    solid: bool,
) -> Result<(Shape, NonParametricBaseOutputType), String> {
    if !has_faces {
        return Ok((
            ensure_wire_edges(raw_shape)?,
            NonParametricBaseOutputType::Composite,
        ));
    }
    if solid && is_made_of_solids(&raw_shape)? {
        return Ok((raw_shape, NonParametricBaseOutputType::Solid));
    }
    Ok((
        wrap_faces_as_shell(raw_shape)?,
        NonParametricBaseOutputType::Surface,
    ))
}

type SurfacingShape = (Shape, NonParametricBaseOutputType, bool);

fn build_certified_surfacing_shape(
    body_model: &BrepBodyModel,
) -> Result<(SurfacingShape, FaceOrder), String> {
    if let Some((sheet, order)) = try_build_facet_sheet(body_model)? {
        return Ok(((sheet, NonParametricBaseOutputType::Surface, true), order));
    }
    let built = build_model_definition_shape(body_model)?;
    let has_faces = built.has_faces;
    let (shape, output_type) = classify_surfacing_output(built.shape, has_faces, body_model.solid)?;
    certify_shape(&shape, "surfacingFeature")?;
    Ok(((shape, output_type, has_faces), built.face_order))
}

impl NamedSolid {
    /// Which face of its definition each face of this body is, or nothing for a body that the
    /// kernel made in another way.
    ///
    /// # Example
    /// `let order = body.face_order();`
    pub(crate) fn face_order(&self) -> Option<&FaceOrder> {
        match self {
            Self::Prism(_) => None,
            Self::Derived(body) => body.face_order(),
        }
    }
}

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a first-class `Surfacing` feature into a certified Martensite `NamedSolid`
    /// solid, surface, or 3D wire body.
    pub(super) fn evaluate_named_surfacing_feature(
        &mut self,
        feature: FeatureId,
        input: ResolvedSurfacingFeature,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let named = self.named_surfacing_topology(feature, &input);
        let topo = named.map_err(|cause| {
            prism_failure_kind(feature, EvaluationFailureKind::InvalidResult, cause)
        })?;
        Ok(NamedSolid::Derived(Box::new(topo)))
    }

    fn named_surfacing_topology(
        &self,
        feature: FeatureId,
        input: &ResolvedSurfacingFeature,
    ) -> Result<BlendNamedTopology, String> {
        let body = input.build_body()?;
        let (made, order) = build_certified_surfacing_shape(&body)?;
        let res = self.source_body_resolution(&made.0)?;
        let named = match input.source_edge_numbers(&body) {
            Some(numbers) => {
                let (place, edges) = ((self.document, feature), (made.0, &numbers[..]));
                BlendNamedTopology::from_renumbered_surface(self.history, place, edges, res)?
            }
            None => self.name_surfacing_shape(feature, input, made, res)?,
        };
        Ok(named.with_face_order(order))
    }

    fn name_surfacing_shape(
        &self,
        feature: FeatureId,
        input: &ResolvedSurfacingFeature,
        (shape, kind, has_faces): SurfacingShape,
        res: Option<PrismResolution>,
    ) -> Result<BlendNamedTopology, String> {
        let (h, d) = (self.history, self.document);
        let tag = input.role.map(OutputRole::tag).or(input.body_name);
        match (tag, input.operation.curve_parents()) {
            // An additional body has the name of its role in its keys, and a form has its own (#4405).
            (Some(tag), _) => BlendNamedTopology::from_tagged_shell(h, d, feature, tag, shape, res),
            (_, Some(from)) => {
                BlendNamedTopology::from_section_curves(h, (d, feature), &from, shape, res)
            }
            _ => BlendNamedTopology::from_non_parametric_base(
                h, d, feature, kind, has_faces, shape, res,
            ),
        }
    }
}
