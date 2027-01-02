// SPDX-License-Identifier: GPL-2.0-only
//! Face thicken (solid prism/offset + Booleans) and offset surface shells (#3918).
use super::extrusion_boolean::BooleanFailure;
use super::thicken_offset_chain::{
    collect_shapes, ensure_positive_solid, planar_outward_normal, translate_shape,
    try_coaxial_rounded_cylinder_blend,
};
use super::*;
use crate::feature::{
    FeatureId,
    sketch_prism::PrismBoolean,
    thicken_offset::{
        ResolvedThickenOffset, ThickenApproximationTolerance, ThickenApproximationType,
        ThickenBoolean, ThickenDirection, ThickenOutputMode,
    },
};
use martensite_tkbrep::topods::{Builder, Shape, Shell};
use martensite_tkg3d::top_abs::ShapeEnum;

mod solid;
use solid::{build_thickened_solids, fuse_two_solids, merge_tool_solids, simple_offset_shape};

impl NamedSolid {
    pub(in crate::kernel::prism::named) fn evaluate_thicken_offset_result(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        input: &ResolvedThickenOffset,
    ) -> Result<NamedSolid, BooleanFailure> {
        let approx_tol = resolve_approximation_tolerance(input)?;
        let ctx = (history, document, feature, self.body_resolution());
        let faces = self
            .copied_selected_faces(history, document, &input.faces)
            .map_err(BooleanFailure::Refused)?;
        if input.output == ThickenOutputMode::Surface {
            return offset_surface_result(ctx, &faces, input, approx_tol);
        }
        if let Some(blended) = self.try_rounded_blend_result(ctx, &faces, input)? {
            return Ok(blended);
        }
        self.evaluate_thicken_solid_result(ctx, &faces, input, approx_tol)
    }

    fn try_rounded_blend_result(
        &self,
        ctx: ThickenCtx<'_>,
        copied_faces: &[Shape],
        input: &ResolvedThickenOffset,
    ) -> Result<Option<NamedSolid>, BooleanFailure> {
        let Some(signed) = signed_blend_offset(input) else {
            return Ok(None);
        };
        let body = self
            .native_shape(ctx.0, ctx.1)
            .map_err(BooleanFailure::Refused)?;
        let Some(solid) = rounded_blend_solid(body, copied_faces, signed) else {
            return Ok(None);
        };
        self.wrap_preserved_derived(ctx, solid)
            .map(Some)
            .map_err(BooleanFailure::Refused)
    }

    fn evaluate_thicken_solid_result(
        &self,
        ctx: ThickenCtx<'_>,
        copied_faces: &[Shape],
        input: &ResolvedThickenOffset,
        approx_tol: Option<f64>,
    ) -> Result<NamedSolid, BooleanFailure> {
        let embed = (input.automatic_blending || input.boolean == ThickenBoolean::Join)
            && input.direction == ThickenDirection::Positive;
        let args = (input.distance, input.direction, embed, approx_tol);
        let solids = build_thickened_solids(copied_faces, args).map_err(BooleanFailure::Refused)?;
        if !input.automatic_blending && input.boolean == ThickenBoolean::NewSolid {
            return new_solid_thicken_result(ctx, &solids);
        }
        self.apply_thicken_boolean(ctx, &solids, input)
    }

    fn apply_thicken_boolean(
        &self,
        ctx: ThickenCtx<'_>,
        solids: &[Shape],
        input: &ResolvedThickenOffset,
    ) -> Result<NamedSolid, BooleanFailure> {
        let op = resolve_thicken_boolean_op(input)?;
        let tools = build_boolean_tools(ctx, solids)?;
        let label = format!("thicken {op}");
        match self.boolean_tools(ctx.0, ctx.1, tools, op, &label) {
            Ok(c) => Ok(NamedSolid::Derived(Box::new(
                c.name_topology(ctx.0, ctx.1, ctx.2)
                    .map_err(BooleanFailure::Refused)?,
            ))),
            Err(f) if input.automatic_blending && op == PrismBoolean::Join => self
                .automatic_blending_join(ctx, solids)
                .map_err(|e| BooleanFailure::Refused(format!("{f} | blend: {e}"))),
            Err(f) => Err(f),
        }
    }

    fn automatic_blending_join(
        &self,
        ctx: ThickenCtx<'_>,
        tool_shapes: &[Shape],
    ) -> Result<NamedSolid, String> {
        let target = copy_positive_solid(self.native_shape(ctx.0, ctx.1)?, "thicken blend target")?;
        let before = analytic_volume(&target, "thicken blend input")?;
        let tool_vols = collect_tool_volumes(tool_shapes);
        let current = fuse_blend_tools(target, tool_shapes, &tool_vols)?;
        let after = analytic_volume(&current, "thicken blend result")?;
        if !(after.is_finite() && after > before) {
            return Err(format!(
                "thicken automatic blending volume {after} <= {before} (tool_vols={tool_vols:?})"
            ));
        }
        self.wrap_preserved_derived(ctx, current)
    }

    fn wrap_preserved_derived(
        &self,
        ctx: ThickenCtx<'_>,
        shape: Shape,
    ) -> Result<NamedSolid, String> {
        let primary_body = self.body_reference_key(ctx.0, ctx.1)?.to_vec();
        let deleted = self.prior_non_body_keys(ctx.0, ctx.1, &primary_body)?;
        let preserved = PreservedDerivedBody {
            history: ctx.0,
            document: ctx.1,
            feature: ctx.2,
            primary_body,
            deleted,
            shape,
            resolution: ctx.3,
        };
        let topo =
            BlendNamedTopology::from_derived_preserving_body(preserved)?.inherit_splits_from(self);
        Ok(NamedSolid::Derived(Box::new(topo)))
    }

    fn body_resolution(&self) -> Option<PrismResolution> {
        match self {
            Self::Prism(body) => body.certification.as_ref().map(|c| c.resolution),
            Self::Derived(body) => body.resolution(),
        }
    }

    fn copied_selected_faces(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_keys: &[Vec<u8>],
    ) -> Result<Vec<Shape>, String> {
        let body_shape = self.native_shape(history, document)?;
        let mut copier =
            crate::kernel::checked_shape::copy_shape(body_shape, "thicken/offset input")
                .map_err(|c| c.to_string())?;
        let own = collect_shapes(body_shape, ShapeEnum::Face)?;
        let mut out = Vec::with_capacity(face_keys.len());
        for key in face_keys {
            let src = self.native_face(history, document, key)?;
            out.push(copy_oriented_face(src, key, &own, &mut copier)?);
        }
        Ok(out)
    }
}

type ThickenCtx<'a> = (
    &'a DocumentEditHistory,
    DocumentGuid,
    FeatureId,
    Option<PrismResolution>,
);

fn analytic_volume(shape: &Shape, label: &str) -> Result<f64, String> {
    crate::kernel::checked_shape::analytic_properties(shape, label)
        .map(|p| p.volume)
        .map_err(|c| c.to_string())
}

fn resolve_approximation_tolerance(
    input: &ResolvedThickenOffset,
) -> Result<Option<f64>, BooleanFailure> {
    if !input.allow_approximation {
        return Ok(None);
    }
    if input.approximation_type != ThickenApproximationType::Mean {
        return Err(BooleanFailure::Refused(format!(
            "thicken/offset: approximation type '{}' is not supported by the offset kernel",
            input.approximation_type.label()
        )));
    }
    match input.approximation_tolerance {
        ThickenApproximationTolerance::Optimized => Ok(None),
        ThickenApproximationTolerance::Specified => specified_approximation_tolerance(input),
    }
}

fn specified_approximation_tolerance(
    input: &ResolvedThickenOffset,
) -> Result<Option<f64>, BooleanFailure> {
    let pct = input.approximation_percent.ok_or_else(|| {
        BooleanFailure::Refused(
            "thicken/offset: specified approximation tolerance requires a percentage".into(),
        )
    })?;
    if !pct.is_finite() || pct <= 0.0 || pct > 100.0 {
        return Err(BooleanFailure::Refused(format!(
            "thicken/offset: specified approximation tolerance {pct}% must be in (0, 100]"
        )));
    }
    let tol =
        (input.distance.abs() * (pct / 100.0)).max(martensite_tkernel::precision::confusion());
    Ok(Some(tol))
}

fn new_solid_thicken_result(
    ctx: ThickenCtx<'_>,
    solids: &[Shape],
) -> Result<NamedSolid, BooleanFailure> {
    let single = merge_tool_solids(solids).map_err(BooleanFailure::Refused)?;
    let topo = BlendNamedTopology::from_derived(ctx.0, ctx.1, ctx.2, single, ctx.3)
        .map_err(BooleanFailure::Refused)?;
    Ok(NamedSolid::Derived(Box::new(topo)))
}

fn offset_surface_result(
    ctx: ThickenCtx<'_>,
    faces: &[Shape],
    input: &ResolvedThickenOffset,
    approx_tol: Option<f64>,
) -> Result<NamedSolid, BooleanFailure> {
    let shell = build_offset_surface_shell(faces, input.distance, input.direction, approx_tol)
        .map_err(BooleanFailure::Refused)?;
    let topo = BlendNamedTopology::from_offset_shell(ctx.0, ctx.1, ctx.2, shell, ctx.3)
        .map_err(BooleanFailure::Refused)?;
    Ok(NamedSolid::Derived(Box::new(topo)))
}

fn rounded_blend_solid(body: &Shape, faces: &[Shape], signed: f64) -> Option<Shape> {
    let blended = try_coaxial_rounded_cylinder_blend(body, faces, signed).ok()??;
    ensure_positive_solid(blended, "thicken rounded blend").ok()
}

fn signed_blend_offset(input: &ResolvedThickenOffset) -> Option<f64> {
    if !input.automatic_blending {
        return None;
    }
    match input.direction {
        ThickenDirection::Positive => Some(input.distance),
        ThickenDirection::Negative => Some(-input.distance),
        ThickenDirection::Symmetric => None,
    }
}

fn resolve_thicken_boolean_op(
    input: &ResolvedThickenOffset,
) -> Result<PrismBoolean, BooleanFailure> {
    if input.automatic_blending {
        return Ok(PrismBoolean::Join);
    }
    input
        .boolean
        .prism_boolean()
        .ok_or_else(|| BooleanFailure::Refused("thicken: expected solid Boolean".into()))
}

fn build_boolean_tools(
    ctx: ThickenCtx<'_>,
    solids: &[Shape],
) -> Result<Vec<super::extrusion_boolean::BooleanTool>, BooleanFailure> {
    solids
        .iter()
        .enumerate()
        .map(|(idx, solid)| build_one_boolean_tool(ctx, idx, solid))
        .collect()
}

fn build_one_boolean_tool(
    (history, document, feature, resolution): ThickenCtx<'_>,
    idx: usize,
    solid: &Shape,
) -> Result<super::extrusion_boolean::BooleanTool, BooleanFailure> {
    let sub = FeatureId(
        feature
            .0
            .saturating_mul(1000)
            .saturating_add(idx as u64 + 1),
    );
    let named = BlendNamedTopology::from_derived(history, document, sub, solid.clone(), resolution)
        .map_err(BooleanFailure::Refused)?;
    named
        .sweep_boolean_tool(history, document)
        .map_err(BooleanFailure::Refused)
}

fn copy_positive_solid(body_shape: &Shape, label: &str) -> Result<Shape, String> {
    let copied = crate::kernel::checked_shape::copy_shape(body_shape, label)
        .map_err(|c| c.to_string())?
        .shape()
        .map_err(|c| c.to_string())?
        .clone();
    ensure_positive_solid(copied, label)
}

fn collect_tool_volumes(tool_shapes: &[Shape]) -> Vec<f64> {
    tool_shapes
        .iter()
        .map(|s| {
            crate::kernel::checked_shape::analytic_properties(s, "tool")
                .map(|p| p.volume)
                .unwrap_or(-999.0)
        })
        .collect()
}

fn fuse_blend_tools(
    mut current: Shape,
    tool_shapes: &[Shape],
    tool_vols: &[f64],
) -> Result<Shape, String> {
    let err = format!("thicken automatic blending: Fuse failed (tool_vols={tool_vols:?})");
    for tool_shape in tool_shapes {
        current = fuse_two_solids(current, tool_shape.clone(), "thicken blend result", &err)?;
    }
    Ok(current)
}

fn copy_oriented_face(
    source: &Shape,
    key: &[u8],
    own: &[Shape],
    copier: &mut martensite_tktopalgo::brep_builder_api::BRepBuilderAPICopy,
) -> Result<Shape, String> {
    let orientation = own
        .iter()
        .find(|f| f.is_same(source))
        .unwrap_or(source)
        .orientation();
    let copies = copier.modified(source).map_err(|c| c.to_string())?;
    let Some(copied) = copies.first() else {
        let label = super::diagnostics::format_shape_label(None, key, source);
        return Err(format!(
            "thicken/offset {label}: expected one detached face copy"
        ));
    };
    Ok(copied.oriented(orientation))
}

fn build_offset_surface_shell(
    faces: &[Shape],
    distance: f64,
    direction: ThickenDirection,
    approx_tol: Option<f64>,
) -> Result<Shape, String> {
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    if distance == 0.0 {
        add_faces_to_shell(&mut shell_shape, faces)?;
    } else {
        let offsets = offset_distances(distance, direction);
        append_offset_faces(&mut shell_shape, faces, &offsets, approx_tol)?;
    }
    Ok(shell_shape)
}

fn add_faces_to_shell(shell: &mut Shape, faces: &[Shape]) -> Result<(), String> {
    for face in faces {
        Builder.add(shell, face).map_err(|c| c.to_string())?;
    }
    Ok(())
}

fn offset_distances(distance: f64, direction: ThickenDirection) -> Vec<f64> {
    match direction {
        ThickenDirection::Negative => vec![-distance],
        ThickenDirection::Positive => vec![distance],
        ThickenDirection::Symmetric => vec![-0.5 * distance, 0.5 * distance],
    }
}

fn append_offset_faces(
    shell: &mut Shape,
    faces: &[Shape],
    offsets: &[f64],
    approx_tol: Option<f64>,
) -> Result<(), String> {
    for &signed_offset in offsets {
        for face in faces {
            let offset_shape = offset_single_face(face, signed_offset, approx_tol)?;
            for result_face in collect_shapes(&offset_shape, ShapeEnum::Face)? {
                Builder
                    .add(shell, &result_face)
                    .map_err(|c| c.to_string())?;
            }
        }
    }
    Ok(())
}

fn offset_single_face(
    face: &Shape,
    signed_offset: f64,
    approx_tol: Option<f64>,
) -> Result<Shape, String> {
    if let Some(normal) = planar_outward_normal(face)? {
        let shift = [
            normal[0] * signed_offset,
            normal[1] * signed_offset,
            normal[2] * signed_offset,
        ];
        return translate_shape(face, shift);
    }
    let label = format!("offset surface {signed_offset}");
    simple_offset_shape(face, signed_offset, approx_tol, false, &label)
}
