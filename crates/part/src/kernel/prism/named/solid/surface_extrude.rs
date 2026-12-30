// SPDX-License-Identifier: GPL-2.0-only
//! Surface- and body-terminated sketch extrusion (`to-face`, `from-to`, directional bounds, #4224, #4228).
use super::{
    blend::extrusion_boolean::BooleanTool, eval_helpers::prism_refusal, extrude_trim_helpers::*,
    hole_evaluation::analytic_bounds, *,
};
use crate::{
    document_sketch::DocumentSketchId,
    feature::sketch_prism::{
        PrismBoolean, ResolvedSketchPrism, SketchPrismDirection, SketchPrismSelection,
        SurfaceExtrudeBound, SurfaceExtrudeBounds,
    },
    sketch::SketchPlane,
};
use martensite_tkbrep::topods::Shape;

type TrimmedPrismResult =
    Result<(Shape, Option<crate::kernel::PrismResolution>), PartFeatureFailure<EvaluationFailure>>;
type TrimmedBatchResult = Result<
    (Vec<Shape>, Option<crate::kernel::PrismResolution>),
    PartFeatureFailure<EvaluationFailure>,
>;

#[derive(Clone, Copy)]
struct SurfaceExtrudeCtx {
    origin: [f64; 3],
    normal: [f64; 3],
    z_min: f64,
    z_max: f64,
    margin: f64,
    plane_half_size: f64,
    is_cut: bool,
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_prism_to_surface(
        &mut self,
        feature: FeatureId,
        target: Option<(&NamedSolid, PrismBoolean)>,
        input: ResolvedSketchPrism<'_>,
        bounds: SurfaceExtrudeBounds<'_, NamedSolid>,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let ctx = self.surface_extrude_ctx(feature, input.sketch.plane, &bounds, target)?;
        let (trimmed, res) = self.trim_all_profiles(feature, &input, &bounds, ctx)?;
        let tools = self.maybe_invert_flip_cut(feature, &input, target, ctx, trimmed)?;
        let sk = input.sketch.sketch.id();
        match target {
            None => self.finalize_standalone_surface_extrude((feature, sk), tools, res),
            Some((b, k)) => {
                self.finalize_boolean_surface_extrude((feature, sk), (b, k), tools, res)
            }
        }
    }

    fn surface_extrude_ctx(
        &self,
        f: FeatureId,
        plane: SketchPlane,
        bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
        target: Option<(&NamedSolid, PrismBoolean)>,
    ) -> Result<SurfaceExtrudeCtx, PartFeatureFailure<EvaluationFailure>> {
        let (origin, normal) = (plane.recipe().origin, plane.normal());
        let (z_min, z_max) =
            collect_bound_z_range(self.history, self.document, origin, normal, bounds, target)
                .map_err(|m| prism_refusal(f, m))?;
        Ok(build_extrude_ctx(
            origin,
            normal,
            (z_min, z_max),
            matches!(target, Some((_, PrismBoolean::Cut))),
        ))
    }

    fn trim_all_profiles(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
        ctx: SurfaceExtrudeCtx,
    ) -> TrimmedBatchResult {
        let sels: Vec<_> = std::iter::once(input.selection)
            .chain(input.additional_outputs.iter().map(|out| &out.selection))
            .collect();
        let (mut trimmed, mut resolution) = (Vec::with_capacity(sels.len()), None);
        for sel in sels {
            let (solid, res) = self.trim_one_profile(feature, input, sel, bounds, ctx)?;
            resolution = resolution.or(res);
            trimmed.push(solid);
        }
        Ok((trimmed, resolution))
    }

    fn trim_one_profile<'a>(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'a>,
        sel: &'a SketchPrismSelection,
        bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
        ctx: SurfaceExtrudeCtx,
    ) -> TrimmedPrismResult {
        let (solid, res) = if bounds.directional {
            self.trim_directional_profile(feature, input, sel, bounds, ctx)?
        } else {
            self.trim_legacy_profile(feature, input, sel, bounds, ctx)?
        };
        validate_trimmed_solid(&solid).map_err(|m| prism_refusal(feature, m))?;
        Ok((solid, res))
    }

    fn maybe_invert_flip_cut(
        &self,
        f: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        target: Option<(&NamedSolid, PrismBoolean)>,
        ctx: SurfaceExtrudeCtx,
        trimmed: Vec<Shape>,
    ) -> Result<Vec<Shape>, PartFeatureFailure<EvaluationFailure>> {
        if !input.flip_side_to_cut {
            return Ok(trimmed);
        }
        let Some((body, PrismBoolean::Cut)) = target else {
            return Err(prism_refusal(
                f,
                "extrude flip side to cut: expected operation Cut".into(),
            ));
        };
        self.invert_flip_cut_tools(f, body, input.sketch.plane, ctx, &trimmed)
    }

    fn invert_flip_cut_tools(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        plane: SketchPlane,
        ctx: SurfaceExtrudeCtx,
        trimmed: &[Shape],
    ) -> Result<Vec<Shape>, PartFeatureFailure<EvaluationFailure>> {
        let fail = |m: String| prism_refusal(f, m);
        let s = body
            .native_shape(self.history, self.document)
            .map_err(fail)?;
        let (lo, hi) = combined_z_range(trimmed, ctx.origin, ctx.normal).map_err(fail)?;
        Ok(vec![
            build_flip_side_cut_shape(s, plane, lo, hi, trimmed).map_err(fail)?,
        ])
    }

    fn finalize_standalone_surface_extrude(
        &self,
        (feature, sk): (FeatureId, DocumentSketchId),
        tools: Vec<Shape>,
        res: Option<crate::kernel::PrismResolution>,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let fail = |m: String| prism_refusal(feature, m);
        let solid = fuse_all_solids(tools).map_err(fail)?;
        let (key, faces) =
            name_solid_faces(self.document, feature, sk, "surface-extrude-face", &solid)
                .map_err(fail)?;
        let scope = self.history.evaluation_scope();
        let cand = blend::BlendCandidate::standalone(res, solid, &faces, key, self.document, scope);
        let named = cand
            .name_topology(self.history, self.document, feature)
            .map_err(fail)?;
        Ok(vec![NamedSolid::Derived(Box::new(named))])
    }

    fn finalize_boolean_surface_extrude(
        &self,
        (f, sk): (FeatureId, DocumentSketchId),
        (body, kind): (&NamedSolid, PrismBoolean),
        final_tools: Vec<Shape>,
        res: Option<crate::kernel::PrismResolution>,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let fail = |m: String| prism_refusal(f, m);
        let tools =
            name_boolean_surface_tools(self.document, f, sk, final_tools, res).map_err(fail)?;
        let cand = body
            .extrusion_boolean_tools(self.history, self.document, tools, kind)
            .map_err(fail)?;
        self.finalize_boolean_candidate(f, body, cand, None, fail)
    }

    fn trim_directional_profile<'a>(
        &mut self,
        f: FeatureId,
        input: &ResolvedSketchPrism<'a>,
        sel: &'a SketchPrismSelection,
        bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
        ctx: SurfaceExtrudeCtx,
    ) -> TrimmedPrismResult {
        let s1 = direction_sign(bounds.direction);
        let b1 = bounds.to.as_ref().ok_or_else(|| missing_primary_bound(f))?;
        let (solid1, res1) = self.build_one_direction(f, input, sel, b1, (s1, ctx))?;
        let Some(b2) = bounds.from.as_ref() else {
            return Ok((solid1, res1));
        };
        let other = input.one_side(sel, input.second_taper_radians);
        let (solid2, res2) = self.build_one_direction(f, &other, sel, b2, (-s1, ctx))?;
        let fused = fuse_shapes(&solid1, &solid2).map_err(|m| prism_refusal(f, m))?;
        Ok((fused, res1.or(res2)))
    }

    fn build_one_direction<'a>(
        &mut self,
        f: FeatureId,
        input: &ResolvedSketchPrism<'a>,
        sel: &'a SketchPrismSelection,
        bound: &SurfaceExtrudeBound<'_, NamedSolid>,
        (sign, ctx): (f64, SurfaceExtrudeCtx),
    ) -> TrimmedPrismResult {
        let (h, d) = (self.history, self.document);
        let [lo, hi] = bound_z_interval(h, d, ctx.origin, ctx.normal, bound)
            .map_err(|m| prism_refusal(f, m))?;
        require_body_ahead(sign, (lo, hi), bound).map_err(|m| prism_refusal(f, m))?;
        let span = directional_over_span(sign, (lo, hi), ctx);
        let (over, res) = self.build_over_prism(f, input, sel, input.sketch.plane, span)?;
        let face = face_trim(input, ctx);
        let (ax, fl) = ((ctx.origin, ctx.normal), (face, ctx.is_cut));
        let trimmed = trim_directional_half((h, d), &over, bound, ax, span, fl)
            .map_err(|m| prism_refusal(f, m))?;
        Ok((trimmed, res))
    }

    fn trim_legacy_profile<'a>(
        &mut self,
        f: FeatureId,
        input: &ResolvedSketchPrism<'a>,
        sel: &'a SketchPrismSelection,
        bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
        ctx: SurfaceExtrudeCtx,
    ) -> TrimmedPrismResult {
        let fail = |m: String| prism_refusal(f, m);
        let is_from_to = bounds.from.is_some() && bounds.to.is_some();
        let (lo, hi) = legacy_over_span(bounds.direction, is_from_to, ctx);
        let (over, res) = self.build_over_prism(f, input, sel, input.sketch.plane, (lo, hi))?;
        let face = face_trim(input, ctx);
        let tools =
            collect_legacy_bound_tools(self.history, self.document, bounds, face).map_err(fail)?;
        let axis = (ctx.origin, ctx.normal);
        let trimmed =
            split_legacy_solid(&over, &tools, face, axis, (lo, hi), is_from_to).map_err(fail)?;
        Ok((trimmed, res))
    }

    fn build_over_prism<'a>(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'a>,
        selection: &'a SketchPrismSelection,
        sketch_plane: SketchPlane,
        ext: (f64, f64),
    ) -> TrimmedPrismResult {
        let over_input = over_prism_input(feature, input, selection, sketch_plane, ext)?;
        let policy = self.require_policy("extrude to surface")?;
        let over_prism = self
            .evaluate_certified_prism(feature, policy, over_input)
            .map_err(PartFeatureFailure::Kernel)?;
        let resolution = over_prism.certification.as_ref().map(|e| e.resolution);
        Ok((over_prism.snapshot.shape, resolution))
    }
}

fn face_trim(input: &ResolvedSketchPrism<'_>, ctx: SurfaceExtrudeCtx) -> FaceTrim {
    FaceTrim {
        half_size: ctx.plane_half_size,
        end_faces: input.end_faces,
    }
}

fn direction_sign(dir: SketchPrismDirection) -> f64 {
    if dir == SketchPrismDirection::Negative {
        -1.0
    } else {
        1.0
    }
}

/// An end at a body must have the body in the direction of the extrusion. The start of a cut can
/// touch the body that it cuts (#4432).
fn require_body_ahead(
    sign: f64,
    (lo, hi): (f64, f64),
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
) -> Result<(), String> {
    use SurfaceExtrudeBound::{UpToBody, UpToNext};
    let farthest = if sign > 0.0 { hi } else { -lo };
    let is_behind = farthest < -crate::tolerances::PLANARITY_SEW_TOL;
    if is_behind && matches!(bound, UpToNext(_) | UpToBody(_)) {
        return Err(format!(
            "extrude to next: expected a body in the direction of the extrusion, got one from {lo} to {hi} cm along the sketch normal"
        ));
    }
    Ok(())
}

fn missing_primary_bound(f: FeatureId) -> PartFeatureFailure<EvaluationFailure> {
    prism_refusal(f, "directional extrude: missing primary bound".into())
}

fn build_extrude_ctx(
    origin: [f64; 3],
    normal: [f64; 3],
    (z_min, z_max): (f64, f64),
    is_cut: bool,
) -> SurfaceExtrudeCtx {
    let span = (z_max - z_min).abs().max(z_max.abs()).max(z_min.abs());
    SurfaceExtrudeCtx {
        origin,
        normal,
        z_min,
        z_max,
        margin: (span * 0.5).max(5.0),
        plane_half_size: (span * 4.0).max(100.0),
        is_cut,
    }
}

fn name_boolean_surface_tools(
    doc: DocumentGuid,
    f: FeatureId,
    sk: DocumentSketchId,
    final_tools: Vec<Shape>,
    resolution: Option<crate::kernel::PrismResolution>,
) -> Result<Vec<BooleanTool>, String> {
    let mut out = Vec::with_capacity(final_tools.len());
    for (i, shape) in final_tools.into_iter().enumerate() {
        let tag = format!("surface-extrude-p{}-face", i + 1);
        let (_, sources) = name_solid_faces(doc, f, sk, &tag, &shape)?;
        out.push(BooleanTool {
            shape,
            sources,
            resolution,
        });
    }
    Ok(out)
}

fn collect_legacy_bound_tools(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
    face: FaceTrim,
) -> Result<Vec<Shape>, String> {
    [&bounds.from, &bounds.to]
        .into_iter()
        .flatten()
        .map(|b| build_bound_tool(history, document, b, face))
        .collect()
}

fn combined_z_range(
    solids: &[Shape],
    origin: [f64; 3],
    normal: [f64; 3],
) -> Result<(f64, f64), String> {
    let (mut s_lo, mut s_hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for solid in solids {
        let [lo, hi] = project_box_on_axis(
            analytic_bounds(solid, "flip side cut tool")?,
            origin,
            normal,
        );
        (s_lo, s_hi) = (s_lo.min(lo), s_hi.max(hi));
    }
    Ok((s_lo, s_hi))
}

fn fuse_all_solids(tools: Vec<Shape>) -> Result<Shape, String> {
    let mut iter = tools.into_iter();
    let mut solid = iter
        .next()
        .ok_or("extrude to surface: expected at least one solid")?;
    for extra in iter {
        solid = fuse_shapes(&solid, &extra)?;
    }
    Ok(solid)
}

fn directional_over_span(
    sign: f64,
    (b_lo, b_hi): (f64, f64),
    ctx: SurfaceExtrudeCtx,
) -> (f64, f64) {
    let effective_sign = if sign > 0.0 && b_hi < -1e-4 {
        -1.0
    } else if sign < 0.0 && b_lo > 1e-4 {
        1.0
    } else {
        sign
    };
    if effective_sign > 0.0 {
        (0.0, ctx.z_max.max(b_hi).max(0.0) + ctx.margin)
    } else {
        (ctx.z_min.min(b_lo).min(0.0) - ctx.margin, 0.0)
    }
}

fn legacy_over_span(
    direction: SketchPrismDirection,
    is_from_to: bool,
    ctx: SurfaceExtrudeCtx,
) -> (f64, f64) {
    if is_from_to {
        (
            ctx.z_min.min(0.0) - ctx.margin,
            ctx.z_max.max(0.0) + ctx.margin,
        )
    } else if ctx.z_min >= -1e-4 && ctx.z_max > 1e-4 {
        (0.0, ctx.z_max + ctx.margin)
    } else if (ctx.z_max <= 1e-4 && ctx.z_min < -1e-4)
        || direction == SketchPrismDirection::Negative
    {
        (ctx.z_min - ctx.margin, 0.0)
    } else {
        (0.0, ctx.z_max + ctx.margin)
    }
}

fn over_prism_input<'a>(
    feature: FeatureId,
    input: &ResolvedSketchPrism<'a>,
    selection: &'a SketchPrismSelection,
    sketch_plane: SketchPlane,
    (ext_lo, ext_hi): (f64, f64),
) -> Result<ResolvedSketchPrism<'a>, PartFeatureFailure<EvaluationFailure>> {
    let (sweep_start, dz) = if input.taper_radians != 0.0 && ext_lo < 0.0 && ext_hi == 0.0 {
        (sketch_plane, ext_lo)
    } else {
        (
            shift_plane(sketch_plane, ext_lo).map_err(|m| prism_refusal(feature, m))?,
            ext_hi - ext_lo,
        )
    };
    let mut over_input = input.one_side(selection, input.taper_radians);
    over_input.sweep_start = sweep_start;
    over_input.displacement = [0.0, 0.0, dz];
    Ok(over_input)
}

fn split_legacy_solid(
    over_prism: &Shape,
    tool_shapes: &[Shape],
    face: FaceTrim,
    (origin, normal): ([f64; 3], [f64; 3]),
    (ext_lo, ext_hi): (f64, f64),
    is_from_to: bool,
) -> Result<Shape, String> {
    if !is_from_to {
        return face.split(over_prism, tool_shapes, (origin, normal), (ext_lo, ext_hi));
    }
    split_and_select_solid(over_prism, tool_shapes, origin, normal, |s_lo, s_hi| {
        from_to_split_score(s_lo, s_hi, ext_lo, ext_hi)
    })
}

fn from_to_split_score(s_lo: f64, s_hi: f64, ext_lo: f64, ext_hi: f64) -> Option<(f64, f64)> {
    const CAP_TOL: f64 = 1e-2;
    if (s_lo - ext_lo).abs() < CAP_TOL || (s_hi - ext_hi).abs() < CAP_TOL {
        return None;
    }
    let contains_sketch = if s_lo <= CAP_TOL && s_hi >= -CAP_TOL {
        0.0
    } else {
        1.0
    };
    Some((contains_sketch, (0.5 * (s_lo + s_hi)).abs()))
}
