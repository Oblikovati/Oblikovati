// SPDX-License-Identifier: GPL-2.0-only
//! Surface- and body-terminated sketch extrusion (`to-face`, `from-to`, directional bounds, #4224, #4228).
use super::{
    blend::extrusion_boolean::BooleanTool, extrude_trim_helpers::*,
    hole_evaluation::analytic_bounds, *,
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISplitter;
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::ncollection::List;
use oblikovati_model::{
    feature::sketch_prism::{
        PrismBoolean, ResolvedSketchPrism, SketchPrismDirection, SketchPrismSelection,
        SurfaceExtrudeBound, SurfaceExtrudeBounds,
    },
    sketch::SketchPlane,
};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_prism_to_surface(
        &mut self,
        feature: FeatureId,
        target: Option<(&NamedSolid, PrismBoolean)>,
        input: ResolvedSketchPrism<'_>,
        bounds: SurfaceExtrudeBounds<'_, NamedSolid>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let fail = |message: String| {
            PartFeatureFailure::Kernel(
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, message)
                    .for_feature(feature),
            )
        };
        let sketch_id = input.sketch.sketch.id();
        let sketch_plane = input.sketch.plane;
        let origin = sketch_plane.recipe().origin;
        let normal = sketch_plane.normal();
        let is_cut = matches!(target, Some((_, PrismBoolean::Cut)));

        let (z_min, z_max) =
            collect_bound_z_range(self.history, self.document, origin, normal, &bounds, target)
                .map_err(fail)?;
        let span_extent = (z_max - z_min).abs().max(z_max.abs()).max(z_min.abs());
        let margin = (span_extent * 0.5).max(5.0);
        let plane_half_size = (span_extent * 4.0).max(100.0);

        let selections: Vec<&SketchPrismSelection> = std::iter::once(input.selection)
            .chain(input.additional_outputs.iter().map(|out| &out.selection))
            .collect();

        let mut trimmed_solids = Vec::with_capacity(selections.len());
        let mut resolution = None;
        for selection in selections {
            let (solid, res) = if bounds.directional {
                self.trim_directional_profile(
                    feature,
                    &input,
                    selection,
                    &bounds,
                    origin,
                    normal,
                    z_min,
                    z_max,
                    margin,
                    plane_half_size,
                    is_cut,
                )?
            } else {
                self.trim_legacy_profile(
                    feature,
                    &input,
                    selection,
                    &bounds,
                    origin,
                    normal,
                    z_min,
                    z_max,
                    margin,
                    plane_half_size,
                )?
            };
            validate_trimmed_solid(&solid).map_err(fail)?;
            if resolution.is_none() {
                resolution = res;
            }
            trimmed_solids.push(solid);
        }

        let final_tools: Vec<Shape> = if input.flip_side_to_cut {
            let Some((body, PrismBoolean::Cut)) = target else {
                return Err(fail(
                    "extrude flip side to cut: expected operation Cut".into(),
                ));
            };
            let body_shape = body
                .native_shape(self.history, self.document)
                .map_err(fail)?;
            let (mut s_lo, mut s_hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for solid in &trimmed_solids {
                let [lo, hi] = project_box_on_axis(
                    analytic_bounds(solid, "flip side cut tool").map_err(fail)?,
                    origin,
                    normal,
                );
                s_lo = s_lo.min(lo);
                s_hi = s_hi.max(hi);
            }
            vec![
                build_flip_side_cut_shape(body_shape, sketch_plane, s_lo, s_hi, &trimmed_solids)
                    .map_err(fail)?,
            ]
        } else {
            trimmed_solids
        };

        match target {
            None => {
                let mut combined = final_tools.into_iter();
                let mut solid = combined.next().ok_or_else(|| {
                    fail("extrude to surface: expected at least one solid".into())
                })?;
                for extra in combined {
                    solid = fuse_shapes(&solid, &extra).map_err(fail)?;
                }
                let (body_key, named_tool_faces) = name_solid_faces(
                    self.document,
                    feature,
                    sketch_id,
                    "surface-extrude-face",
                    &solid,
                )
                .map_err(fail)?;
                let candidate = blend::BlendCandidate::standalone(
                    resolution,
                    solid,
                    &named_tool_faces,
                    body_key,
                    self.document,
                    self.history.evaluation_scope(),
                );
                let named = candidate
                    .name_topology(self.history, self.document, feature)
                    .map_err(fail)?;
                Ok(NamedSolid::Derived(Box::new(named)))
            }
            Some((body, kind)) => {
                let mut tools = Vec::with_capacity(final_tools.len());
                for (idx, solid) in final_tools.into_iter().enumerate() {
                    let prefix = format!("surface-extrude-p{}-face", idx + 1);
                    let (_, sources) =
                        name_solid_faces(self.document, feature, sketch_id, &prefix, &solid)
                            .map_err(fail)?;
                    tools.push(BooleanTool {
                        shape: solid,
                        sources,
                        resolution,
                    });
                }
                let candidate = body
                    .extrusion_boolean_tools(self.history, self.document, tools, kind)
                    .map_err(fail)?;
                let named = candidate
                    .name_topology(self.history, self.document, feature)
                    .map_err(fail)?;
                let result = NamedSolid::Derived(Box::new(named));
                self.verify_result_lineage(body, &result)
                    .map_err(PartFeatureFailure::BodyReference)?;
                Ok(result)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn trim_directional_profile(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        selection: &SketchPrismSelection,
        bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
        origin: [f64; 3],
        normal: [f64; 3],
        z_min: f64,
        z_max: f64,
        margin: f64,
        plane_half_size: f64,
        is_cut: bool,
    ) -> Result<(Shape, Option<crate::PrismResolution>), PartFeatureFailure<EvaluationFailure>>
    {
        let fail = |message: String| {
            PartFeatureFailure::Kernel(
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, message)
                    .for_feature(feature),
            )
        };
        let sign1 = if bounds.direction == SketchPrismDirection::Negative {
            -1.0
        } else {
            1.0
        };
        let bound1 = bounds
            .to
            .as_ref()
            .ok_or_else(|| fail("directional extrude: missing primary bound".into()))?;
        let (solid1, res1) = self.build_one_direction(
            feature,
            input,
            selection,
            bound1,
            origin,
            normal,
            sign1,
            z_min,
            z_max,
            margin,
            plane_half_size,
            is_cut,
        )?;
        let Some(bound2) = bounds.from.as_ref() else {
            return Ok((solid1, res1));
        };
        let (solid2, res2) = self.build_one_direction(
            feature,
            input,
            selection,
            bound2,
            origin,
            normal,
            -sign1,
            z_min,
            z_max,
            margin,
            plane_half_size,
            is_cut,
        )?;
        let combined = fuse_shapes(&solid1, &solid2).map_err(fail)?;
        Ok((combined, res1.or(res2)))
    }

    #[allow(clippy::too_many_arguments)]
    fn build_one_direction(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        selection: &SketchPrismSelection,
        bound: &SurfaceExtrudeBound<'_, NamedSolid>,
        origin: [f64; 3],
        normal: [f64; 3],
        sign: f64,
        z_min: f64,
        z_max: f64,
        margin: f64,
        plane_half_size: f64,
        is_cut: bool,
    ) -> Result<(Shape, Option<crate::PrismResolution>), PartFeatureFailure<EvaluationFailure>>
    {
        let fail = |message: String| {
            PartFeatureFailure::Kernel(
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, message)
                    .for_feature(feature),
            )
        };
        let [b_lo, b_hi] =
            bound_z_interval(self.history, self.document, origin, normal, bound).map_err(fail)?;
        let effective_sign = if sign > 0.0 && b_hi < -1e-4 {
            -1.0
        } else if sign < 0.0 && b_lo > 1e-4 {
            1.0
        } else {
            sign
        };
        let (ext_lo, ext_hi) = if effective_sign > 0.0 {
            (0.0, z_max.max(b_hi).max(0.0) + margin)
        } else {
            (z_min.min(b_lo).min(0.0) - margin, 0.0)
        };
        let (over_shape, res) = self.build_over_prism(
            feature,
            input,
            selection,
            input.sketch.plane,
            ext_lo,
            ext_hi,
        )?;
        let trimmed = trim_directional_half(
            self.history,
            self.document,
            &over_shape,
            bound,
            origin,
            normal,
            ext_lo,
            ext_hi,
            plane_half_size,
            is_cut,
        )
        .map_err(fail)?;
        Ok((trimmed, res))
    }

    #[allow(clippy::too_many_arguments)]
    fn trim_legacy_profile(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        selection: &SketchPrismSelection,
        bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
        origin: [f64; 3],
        normal: [f64; 3],
        z_min: f64,
        z_max: f64,
        margin: f64,
        plane_half_size: f64,
    ) -> Result<(Shape, Option<crate::PrismResolution>), PartFeatureFailure<EvaluationFailure>>
    {
        let fail = |message: String| {
            PartFeatureFailure::Kernel(
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, message)
                    .for_feature(feature),
            )
        };
        let is_from_to = bounds.from.is_some() && bounds.to.is_some();
        let (ext_lo, ext_hi) = if is_from_to {
            (z_min.min(0.0) - margin, z_max.max(0.0) + margin)
        } else if z_min >= -1e-4 && z_max > 1e-4 {
            (0.0, z_max + margin)
        } else if (z_max <= 1e-4 && z_min < -1e-4)
            || bounds.direction == SketchPrismDirection::Negative
        {
            (z_min - margin, 0.0)
        } else {
            (0.0, z_max + margin)
        };
        let (over_shape, res) = self.build_over_prism(
            feature,
            input,
            selection,
            input.sketch.plane,
            ext_lo,
            ext_hi,
        )?;
        let mut tool_shapes = Vec::new();
        if let Some(from) = &bounds.from {
            tool_shapes.push(
                build_bound_tool(self.history, self.document, from, plane_half_size)
                    .map_err(fail)?,
            );
        }
        if let Some(to) = &bounds.to {
            tool_shapes.push(
                build_bound_tool(self.history, self.document, to, plane_half_size).map_err(fail)?,
            );
        }
        let trimmed = split_legacy_solid(
            &over_shape,
            &tool_shapes,
            origin,
            normal,
            ext_lo,
            ext_hi,
            is_from_to,
        )
        .map_err(fail)?;
        Ok((trimmed, res))
    }

    fn build_over_prism(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        selection: &SketchPrismSelection,
        sketch_plane: SketchPlane,
        ext_lo: f64,
        ext_hi: f64,
    ) -> Result<(Shape, Option<crate::PrismResolution>), PartFeatureFailure<EvaluationFailure>>
    {
        let fail = |message: String| {
            PartFeatureFailure::Kernel(
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, message)
                    .for_feature(feature),
            )
        };
        let (sweep_start, dz) = if input.taper_radians != 0.0 && ext_lo < 0.0 && ext_hi == 0.0 {
            (sketch_plane, ext_lo)
        } else {
            (
                shift_plane(sketch_plane, ext_lo).map_err(fail)?,
                ext_hi - ext_lo,
            )
        };
        let over_input = ResolvedSketchPrism {
            sketch: obliquity_copy_sketch(&input.sketch),
            sweep_start,
            selection,
            additional_outputs: &[],
            displacement: [0.0, 0.0, dz],
            taper_radians: input.taper_radians,
            symmetric: false,
            flip_side_to_cut: false,
        };
        let prism = self.prism.as_mut().ok_or_else(|| {
            PartFeatureFailure::Unsupported(
                "extrude to surface: expected certified prism replay".into(),
            )
        })?;
        let over_prism = prism
            .evaluate_prism(feature, over_input)
            .map_err(PartFeatureFailure::Kernel)?;
        let resolution = over_prism
            .certification
            .as_ref()
            .map(|evidence| evidence.resolution);
        Ok((over_prism.snapshot.shape, resolution))
    }
}

fn obliquity_copy_sketch<'a>(
    sketch: &oblikovati_model::history::ResolvedDocumentSketch<'a>,
) -> oblikovati_model::history::ResolvedDocumentSketch<'a> {
    oblikovati_model::history::ResolvedDocumentSketch {
        sketch: sketch.sketch,
        plane: sketch.plane,
        verification: sketch.verification,
    }
}

fn split_legacy_solid(
    over_prism: &Shape,
    tool_shapes: &[Shape],
    origin: [f64; 3],
    normal: [f64; 3],
    ext_lo: f64,
    ext_hi: f64,
    is_from_to: bool,
) -> Result<Shape, String> {
    if !is_from_to {
        return split_keep_near_sketch(over_prism, tool_shapes, origin, normal, ext_lo, ext_hi);
    }
    let mut splitter = BRepAlgoAPISplitter::new();
    let mut arguments = List::default();
    arguments.append(over_prism.clone());
    let mut tools = List::default();
    for tool in tool_shapes {
        tools.append(tool.clone());
    }
    splitter.set_arguments(&arguments);
    splitter.set_tools(&tools);
    splitter
        .build()
        .map_err(|cause| format!("extrude to surface split: {cause}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err("extrude to surface: BRepAlgoAPISplitter did not complete cleanly".into());
    }
    let solids = collect_solids(splitter.shape())?;
    if solids.len() < 2 {
        return Err(format!(
            "extrude to surface: target face(s) did not intersect and trim the extruded profile (produced {} solid(s))",
            solids.len()
        ));
    }
    let cap_tol = 1e-2;
    let mut candidates: Vec<(f64, f64, Shape)> = Vec::new();
    for solid in solids {
        let Ok(bounds) = analytic_bounds(&solid, "extrude split piece") else {
            continue;
        };
        let [s_lo, s_hi] = project_box_on_axis(bounds, origin, normal);
        if (s_lo - ext_lo).abs() < cap_tol || (s_hi - ext_hi).abs() < cap_tol {
            continue;
        }
        let mid = 0.5 * (s_lo + s_hi);
        let contains_sketch = if s_lo <= cap_tol && s_hi >= -cap_tol {
            0.0
        } else {
            1.0
        };
        candidates.push((contains_sketch, mid.abs(), solid));
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
    candidates
        .into_iter()
        .next()
        .map(|(_, _, solid)| solid)
        .ok_or_else(|| {
            "extrude to surface: no bounded solid piece remained between sketch and target face(s)"
                .into()
        })
}
