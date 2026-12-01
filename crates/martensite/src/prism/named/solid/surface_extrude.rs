// SPDX-License-Identifier: GPL-2.0-only
//! Surface-terminated sketch extrusion (`to-face` / `from-to` against curved/analytic faces, #4224).
use super::{blend::extrusion_boolean::BooleanTool, hole_evaluation::analytic_bounds, *};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISplitter;
use martensite_tkbrep::{topexp, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakeShape},
    brep_check::BRepCheckAnalyzer,
};
use oblikovati_model::{
    feature::sketch_prism::{
        PrismBoolean, ResolvedSketchPrism, SketchPrismDirection, SurfaceExtrudeBound,
        SurfaceExtrudeBounds,
    },
    identity::{DerivedReferenceName, SketchPrismReferenceRole, sketch_prism_reference_name},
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

        let (z_min, z_max) =
            collect_bound_z_range(self.history, self.document, origin, normal, &bounds, target)
                .map_err(fail)?;
        let span_extent = (z_max - z_min).abs();
        let margin = (span_extent * 0.5).max(5.0);
        let plane_half_size = (span_extent * 4.0).max(100.0);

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

        let sweep_start = shift_plane(sketch_plane, ext_lo).map_err(fail)?;
        let over_input = ResolvedSketchPrism {
            sketch: input.sketch,
            sweep_start,
            selection: input.selection,
            additional_outputs: &[],
            displacement: [0.0, 0.0, ext_hi - ext_lo],
            taper_radians: input.taper_radians,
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

        let trimmed = split_and_select_solid(
            &over_prism.snapshot.shape,
            &tool_shapes,
            origin,
            normal,
            ext_lo,
            ext_hi,
            is_from_to,
        )
        .map_err(fail)?;
        validate_trimmed_solid(&trimmed).map_err(fail)?;

        let tool_faces = collect_faces(&trimmed).map_err(fail)?;
        let mut named_tool_faces = Vec::with_capacity(tool_faces.len());
        let body_key = sketch_prism_reference_name(
            self.document,
            feature,
            sketch_id,
            SketchPrismReferenceRole::Body,
        )
        .map_err(fail)?;
        for (idx, face) in tool_faces.into_iter().enumerate() {
            let role = format!("surface-extrude-face-{}", idx + 1);
            let name = DerivedReferenceName::new(
                self.document,
                feature.0,
                1,
                &role,
                std::slice::from_ref(&body_key),
            )
            .and_then(|n| n.encode())
            .map_err(fail)?;
            named_tool_faces.push((name, face));
        }

        match target {
            None => {
                let candidate = blend::BlendCandidate::standalone(
                    resolution,
                    trimmed,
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
                let tool = BooleanTool {
                    shape: trimmed,
                    sources: named_tool_faces,
                    resolution,
                };
                let candidate = body
                    .extrusion_boolean_tools(self.history, self.document, vec![tool], kind)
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
}

fn collect_bound_z_range(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    origin: [f64; 3],
    normal: [f64; 3],
    bounds: &SurfaceExtrudeBounds<'_, NamedSolid>,
    target: Option<(&NamedSolid, PrismBoolean)>,
) -> Result<(f64, f64), String> {
    let mut z_min = f64::INFINITY;
    let mut z_max = f64::NEG_INFINITY;
    for bound in [&bounds.from, &bounds.to].into_iter().flatten() {
        match bound {
            SurfaceExtrudeBound::Face(body, key) => {
                let shape = body.named_face_shape(history, document, key)?;
                let [lo, hi] = project_box_on_axis(
                    analytic_bounds(&shape, "extrude target face")?,
                    origin,
                    normal,
                );
                z_min = z_min.min(lo);
                z_max = z_max.max(hi);
            }
            SurfaceExtrudeBound::Plane(p_origin, _) => {
                let z = (0..3)
                    .map(|i| (p_origin[i] - origin[i]) * normal[i])
                    .sum::<f64>();
                z_min = z_min.min(z);
                z_max = z_max.max(z);
            }
        }
    }
    if let Some((body, _)) = target {
        let shape = body.native_shape(history, document)?;
        let [lo, hi] = project_box_on_axis(
            analytic_bounds(shape, "extrude target body")?,
            origin,
            normal,
        );
        z_min = z_min.min(lo);
        z_max = z_max.max(hi);
    }
    if !z_min.is_finite() || !z_max.is_finite() {
        return Err("extrude to surface: expected finite target surface bounds".into());
    }
    Ok((z_min, z_max))
}

fn build_bound_tool(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    bound: &SurfaceExtrudeBound<'_, NamedSolid>,
    half_size: f64,
) -> Result<Shape, String> {
    match bound {
        SurfaceExtrudeBound::Face(body, key) => body.named_face_shape(history, document, key),
        SurfaceExtrudeBound::Plane(origin, normal) => {
            let dir = Direction3::new(normal[0], normal[1], normal[2])
                .map_err(|cause| format!("extrude bound plane normal: {cause}"))?;
            let plane = Plane3::new(Point3::new(origin[0], origin[1], origin[2]), dir)
                .map_err(|cause| format!("extrude bound plane: {cause}"))?;
            let mut maker = BRepBuilderAPIMakeFace::from_plane_bounds(
                plane,
                (-half_size, half_size, -half_size, half_size),
            )
            .map_err(|cause| format!("extrude bound plane face: {cause}"))?;
            maker
                .shape()
                .cloned()
                .map_err(|cause| format!("extrude bound plane face shape: {cause}"))
        }
    }
}

fn split_and_select_solid(
    over_prism: &Shape,
    tool_shapes: &[Shape],
    origin: [f64; 3],
    normal: [f64; 3],
    ext_lo: f64,
    ext_hi: f64,
    is_from_to: bool,
) -> Result<Shape, String> {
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
        if is_from_to {
            let touches_lo = (s_lo - ext_lo).abs() < cap_tol;
            let touches_hi = (s_hi - ext_hi).abs() < cap_tol;
            if touches_lo || touches_hi {
                continue;
            }
            let mid = 0.5 * (s_lo + s_hi);
            let contains_sketch = if s_lo <= cap_tol && s_hi >= -cap_tol {
                0.0
            } else {
                1.0
            };
            candidates.push((contains_sketch, mid.abs(), solid));
        } else if ext_lo.abs() < cap_tol {
            // Extruded in +normal from z = 0 to ext_hi: discard piece touching ext_hi, keep piece touching 0.
            if (s_hi - ext_hi).abs() < cap_tol {
                continue;
            }
            candidates.push((s_lo.abs(), s_hi, solid));
        } else {
            // Extruded in -normal from ext_lo to z = 0: discard piece touching ext_lo, keep piece touching 0.
            if (s_lo - ext_lo).abs() < cap_tol {
                continue;
            }
            candidates.push((s_hi.abs(), -s_lo, solid));
        }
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

fn validate_trimmed_solid(solid: &Shape) -> Result<(), String> {
    crate::checked_shape::require_geometry(solid, "extrude to surface")
        .map_err(|cause| cause.to_string())?;
    let valid = BRepCheckAnalyzer::new(solid, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .map_err(|cause| format!("extrude to surface BRepCheck failed: {cause}"))?;
    if !valid {
        return Err("extrude to surface: trimmed solid failed BRepCheck validation".into());
    }
    Ok(())
}

fn shift_plane(plane: SketchPlane, offset: f64) -> Result<SketchPlane, String> {
    if offset == 0.0 {
        return Ok(plane);
    }
    let mut recipe = plane.recipe();
    let normal = plane.normal();
    recipe.origin = std::array::from_fn(|i| normal[i].mul_add(offset, recipe.origin[i]));
    SketchPlane::from_recipe(recipe, plane.options()).map_err(|cause| cause.to_string())
}

fn project_box_on_axis(bounds: [f64; 6], origin: [f64; 3], normal: [f64; 3]) -> [f64; 2] {
    [false, true].map(|upper| {
        (0..3)
            .map(|i| {
                let extreme = if upper == (normal[i] >= 0.0) {
                    bounds[i + 3]
                } else {
                    bounds[i]
                };
                (extreme - origin[i]) * normal[i]
            })
            .sum::<f64>()
    })
}

fn collect_solids(shape: &Shape) -> Result<Vec<Shape>, String> {
    collect_of_type(shape, ShapeEnum::Solid)
}

fn collect_faces(shape: &Shape) -> Result<Vec<Shape>, String> {
    collect_of_type(shape, ShapeEnum::Face)
}

fn collect_of_type(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, kind, &mut map).map_err(|cause| cause.to_string())?;
    (1..=map.extent())
        .map(|i| map.find_key(i).cloned().map_err(|cause| cause.to_string()))
        .collect()
}
