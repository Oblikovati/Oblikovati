// SPDX-License-Identifier: GPL-2.0-only
//! Flip-side-to-cut inversion and seed helpers for mirrored and patterned extrusions (#4350).
use super::{
    extrude_trim_helpers::{build_flip_side_cut_shape, name_solid_faces},
    extrusion_pattern::pattern_failure,
    hole_evaluation::analytic_bounds,
    move_body_evaluation::to_rigid_motion,
    *,
};
use crate::{
    feature::{
        extrusion_pattern::PatternPrismSource,
        move_body::ResolvedBodyMotion,
        sketch_prism::{PrismBoolean, ResolvedSketchPrism, SketchPrismSelection},
    },
    history::ResolvedDocumentSketch,
    kernel::prism::named::blend::{extrusion_boolean::BooleanTool, rigid_motion},
    sketch::SketchPlane,
    tolerances::DIRECTION_TOL,
    vec3,
};
use martensite_tkbrep::topods::Shape;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPITransform;

pub(super) enum PatternPrismSeed {
    Certified(Vec<NamedPrismSnapshot>),
    SymmetricTaper {
        shapes: Vec<Shape>,
        resolution: Option<PrismResolution>,
    },
}

pub(super) struct FlippedPatternCutInput<'a> {
    pub(super) document: DocumentGuid,
    pub(super) feature: FeatureId,
    pub(super) occurrence_tag: &'a str,
    pub(super) target_shape: &'a Shape,
    pub(super) source: &'a PatternPrismSource<'a>,
    pub(super) motion: &'a ResolvedBodyMotion,
    pub(super) transformed_profile_shapes: &'a [Shape],
    pub(super) resolution: Option<PrismResolution>,
}

pub(super) struct SeedToolRequest<'a> {
    pub(super) feature: FeatureId,
    pub(super) source: &'a PatternPrismSource<'a>,
    pub(super) seed: &'a PatternPrismSeed,
    pub(super) motion: &'a ResolvedBodyMotion,
    pub(super) marker: &'a [u8],
    pub(super) occ_idx: usize,
}

impl<'a> SeedToolRequest<'a> {
    pub(super) fn new(
        feature: FeatureId,
        source: &'a PatternPrismSource<'a>,
        seed: &'a PatternPrismSeed,
        motion: &'a ResolvedBodyMotion,
        marker: &'a [u8],
        occ_idx: usize,
    ) -> Self {
        Self {
            feature,
            source,
            seed,
            motion,
            marker,
            occ_idx,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct FlippedCutTarget<'a> {
    pub(super) feature: FeatureId,
    pub(super) body: &'a NamedSolid,
    pub(super) body_parent: &'a [u8],
    pub(super) allow_unchanged_cut: bool,
}

impl<'a> FlippedCutTarget<'a> {
    pub(super) fn strict(feature: FeatureId, body: &'a NamedSolid, body_parent: &'a [u8]) -> Self {
        Self {
            feature,
            body,
            body_parent,
            allow_unchanged_cut: false,
        }
    }
}

pub(super) struct FlippedOccurrenceApply<'a> {
    pub(super) target: FlippedCutTarget<'a>,
    pub(super) source: &'a PatternPrismSource<'a>,
    pub(super) seed: &'a PatternPrismSeed,
    pub(super) motion: &'a ResolvedBodyMotion,
    pub(super) marker: &'a [u8],
    pub(super) occurrence_tag: &'a str,
}

impl<'a> FlippedOccurrenceApply<'a> {
    pub(super) fn new(
        target: FlippedCutTarget<'a>,
        source: &'a PatternPrismSource<'a>,
        seed: &'a PatternPrismSeed,
        motion: &'a ResolvedBodyMotion,
        marker: &'a [u8],
        occurrence_tag: &'a str,
    ) -> Self {
        Self {
            target,
            source,
            seed,
            motion,
            marker,
            occurrence_tag,
        }
    }
}

pub(super) fn is_flipped_cut(source: &PatternPrismSource<'_>) -> bool {
    source.prism.flip_side_to_cut && source.operation == PrismBoolean::Cut
}

/// Transform a sketch plane under a rigid or reflection motion while keeping `normal' = R(normal)` (#4350).
pub(super) fn transform_sketch_plane(
    plane: SketchPlane,
    motion: &ResolvedBodyMotion,
) -> Result<SketchPlane, String> {
    let recipe = plane.recipe();
    let origin = transform_point(recipe.origin, motion)?;
    let raw_x = transform_vector(recipe.x_axis, motion)?;
    let raw_n = transform_vector(plane.normal(), motion)?;
    let unit_x = normalize_unit(raw_x, "transformed x-axis")?;
    let unit_n = normalize_unit(raw_n, "transformed normal")?;
    // Choose right-handed `y' = n' x x'` so reflections still keep `x' x y' = R(normal)`.
    let unit_y = normalize_unit(vec3::cross(unit_n, unit_x), "transformed y-axis")?;
    let ortho_x = normalize_unit(vec3::cross(unit_y, unit_n), "orthogonalized x-axis")?;
    SketchPlane::new(origin, ortho_x, unit_y, plane.options()).map_err(|cause| cause.to_string())
}

/// Build an inverted outside-the-profile slab cut tool for one mirrored or patterned occurrence (#4350).
pub(super) fn build_flipped_pattern_cut_tool(
    input: &FlippedPatternCutInput<'_>,
) -> Result<BooleanTool, String> {
    let reflected = transform_sketch_plane(input.source.prism.sweep_start, input.motion)?;
    // `sweep_start` already incorporates symmetric/directional offsets, so span is `[min(0, dz), max(0, dz)]`.
    let dz = input.source.prism.displacement[2];
    let inverted = build_flip_side_cut_shape(
        input.target_shape,
        reflected,
        dz.min(0.0),
        dz.max(0.0),
        input.transformed_profile_shapes,
    )?;
    name_flipped_cut_tool(input, inverted)
}

fn name_flipped_cut_tool(
    input: &FlippedPatternCutInput<'_>,
    shape: Shape,
) -> Result<BooleanTool, String> {
    let sketch = input.source.prism.sketch.sketch.id();
    let tag = input.occurrence_tag;
    let (_, sources) = name_solid_faces(input.document, input.feature, sketch, tag, &shape)?;
    Ok(BooleanTool {
        shape,
        sources,
        resolution: input.resolution,
    })
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_pattern_prism_seed(
        &mut self,
        feature: FeatureId,
        source: &PatternPrismSource<'_>,
    ) -> Result<PatternPrismSeed, PartFeatureFailure<EvaluationFailure>> {
        if source.prism.symmetric && source.prism.taper_radians != 0.0 {
            return self.evaluate_symmetric_taper_seed(feature, source);
        }
        let policy = self
            .resolution
            .ok_or_else(|| pattern_failure(feature, "expected certified prism replay".into()))?;
        let input = non_flipped_prism(&source.prism);
        let snaps = self.evaluate_certified_seed_outputs(feature, source.source, policy, input)?;
        Ok(PatternPrismSeed::Certified(snaps))
    }

    fn evaluate_certified_seed_outputs(
        &mut self,
        feature: FeatureId,
        source: FeatureId,
        policy: PrismResolutionPolicy,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<Vec<NamedPrismSnapshot>, PartFeatureFailure<EvaluationFailure>> {
        let wrap =
            |cause: EvaluationFailure| PartFeatureFailure::Kernel(cause.for_feature(feature));
        if input.additional_outputs.is_empty() {
            let one = self
                .evaluate_certified_prism(source, policy, input)
                .map_err(wrap)?;
            return Ok(vec![one]);
        }
        self.evaluate_certified_prism_outputs(source, policy, input)
            .map_err(wrap)
    }

    fn evaluate_symmetric_taper_seed(
        &mut self,
        feature: FeatureId,
        source: &PatternPrismSource<'_>,
    ) -> Result<PatternPrismSeed, PartFeatureFailure<EvaluationFailure>> {
        let mut shapes = Vec::new();
        let mut resolution = None;
        for selection in prism_profile_selections(&source.prism) {
            let (solid, res) = self
                .build_symmetric_tapered_solid(source.source, &source.prism, selection)
                .map_err(|cause| PartFeatureFailure::Kernel(cause.for_feature(feature)))?;
            resolution = resolution.or(res);
            shapes.push(solid);
        }
        Ok(PatternPrismSeed::SymmetricTaper { shapes, resolution })
    }

    pub(super) fn append_transformed_seed_tools(
        &self,
        req: &SeedToolRequest<'_>,
        tools: &mut Vec<BooleanTool>,
    ) -> Result<(), String> {
        match req.seed {
            PatternPrismSeed::Certified(snaps) => {
                self.append_certified_tools(snaps, req.motion, req.marker, tools)
            }
            PatternPrismSeed::SymmetricTaper { shapes, resolution } => {
                self.append_symmetric_tools(req, shapes, *resolution, tools)
            }
        }
    }

    fn append_certified_tools(
        &self,
        snapshots: &[NamedPrismSnapshot],
        motion: &ResolvedBodyMotion,
        marker: &[u8],
        tools: &mut Vec<BooleanTool>,
    ) -> Result<(), String> {
        let rigid = to_rigid_motion(motion);
        for snap in snapshots {
            tools.push(snap.transformed_boolean_tool(
                self.history,
                self.document,
                rigid,
                marker,
            )?);
        }
        Ok(())
    }

    fn append_symmetric_tools(
        &self,
        req: &SeedToolRequest<'_>,
        shapes: &[Shape],
        resolution: Option<PrismResolution>,
        tools: &mut Vec<BooleanTool>,
    ) -> Result<(), String> {
        let moved = transform_shapes_by_motion(shapes, req.motion)?;
        for (idx, shape) in moved.into_iter().enumerate() {
            tools.push(self.name_symmetric_pattern_tool(req, idx, shape, resolution)?);
        }
        Ok(())
    }

    fn name_symmetric_pattern_tool(
        &self,
        req: &SeedToolRequest<'_>,
        part_idx: usize,
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<BooleanTool, String> {
        let sketch = req.source.prism.sketch.sketch.id();
        let tag = symmetric_tool_tag(req.source.source, req.occ_idx, part_idx);
        let (_, sources) = name_solid_faces(self.document, req.feature, sketch, &tag, &shape)?;
        Ok(BooleanTool {
            shape,
            sources,
            resolution,
        })
    }

    pub(super) fn apply_flipped_pattern_cut_occurrence(
        &self,
        req: FlippedOccurrenceApply<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let tool = self
            .build_flipped_occurrence_tool(&req)
            .map_err(|cause| pattern_failure(req.target.feature, cause))?;
        self.apply_pattern_tools_with_mode(
            req.target.feature,
            req.target.body,
            vec![tool],
            PrismBoolean::Cut,
            req.target.body_parent,
            req.target.allow_unchanged_cut,
        )
    }

    fn build_flipped_occurrence_tool(
        &self,
        req: &FlippedOccurrenceApply<'_>,
    ) -> Result<BooleanTool, String> {
        let (shapes, resolution) =
            self.transform_seed_profile_shapes(req.seed, req.motion, req.marker)?;
        let target_shape = req.target.body.native_shape(self.history, self.document)?;
        build_flipped_pattern_cut_tool(&FlippedPatternCutInput {
            document: self.document,
            feature: req.target.feature,
            occurrence_tag: req.occurrence_tag,
            target_shape,
            source: req.source,
            motion: req.motion,
            transformed_profile_shapes: &shapes,
            resolution,
        })
    }

    pub(super) fn pattern_seed_bounds_center(
        &self,
        seed: &PatternPrismSeed,
    ) -> Result<[f64; 3], String> {
        match seed {
            PatternPrismSeed::Certified(snaps) => self.certified_seed_center(snaps),
            PatternPrismSeed::SymmetricTaper { shapes, .. } => symmetric_seed_center(shapes),
        }
    }

    fn certified_seed_center(&self, snaps: &[NamedPrismSnapshot]) -> Result<[f64; 3], String> {
        let first = snaps
            .first()
            .ok_or_else(|| "pattern seed: expected at least one snapshot".to_string())?;
        let key = first.body_reference_key(self.history, self.document)?;
        first.body_bounds_center(self.history, self.document, key)
    }

    fn transform_seed_profile_shapes(
        &self,
        seed: &PatternPrismSeed,
        motion: &ResolvedBodyMotion,
        marker: &[u8],
    ) -> Result<(Vec<Shape>, Option<PrismResolution>), String> {
        match seed {
            PatternPrismSeed::Certified(snaps) => {
                self.transform_certified_profile_shapes(snaps, motion, marker)
            }
            PatternPrismSeed::SymmetricTaper { shapes, resolution } => {
                Ok((transform_shapes_by_motion(shapes, motion)?, *resolution))
            }
        }
    }

    fn transform_certified_profile_shapes(
        &self,
        snapshots: &[NamedPrismSnapshot],
        motion: &ResolvedBodyMotion,
        marker: &[u8],
    ) -> Result<(Vec<Shape>, Option<PrismResolution>), String> {
        let rigid = to_rigid_motion(motion);
        let mut shapes = Vec::with_capacity(snapshots.len());
        let mut resolution = None;
        for snap in snapshots {
            let tool = snap.transformed_boolean_tool(self.history, self.document, rigid, marker)?;
            resolution = resolution.or(tool.resolution);
            shapes.push(tool.shape);
        }
        Ok((shapes, resolution))
    }
}

fn symmetric_seed_center(shapes: &[Shape]) -> Result<[f64; 3], String> {
    let first = shapes
        .first()
        .ok_or_else(|| "pattern seed: expected at least one solid".to_string())?;
    let b = analytic_bounds(first, "pattern symmetric seed")?;
    Ok([
        (b[0] + b[3]) * 0.5,
        (b[1] + b[4]) * 0.5,
        (b[2] + b[5]) * 0.5,
    ])
}

fn non_flipped_prism<'a>(prism: &ResolvedSketchPrism<'a>) -> ResolvedSketchPrism<'a> {
    ResolvedSketchPrism {
        sketch: ResolvedDocumentSketch { ..prism.sketch },
        sweep_start: prism.sweep_start,
        selection: prism.selection,
        additional_outputs: prism.additional_outputs,
        displacement: prism.displacement,
        taper_radians: prism.taper_radians,
        symmetric: prism.symmetric,
        flip_side_to_cut: false,
    }
}

fn transform_shapes_by_motion(
    shapes: &[Shape],
    motion: &ResolvedBodyMotion,
) -> Result<Vec<Shape>, String> {
    let trsf = rigid_motion::compose(&[to_rigid_motion(motion)])?;
    shapes
        .iter()
        .map(|shape| {
            let mut moved = BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
                .map_err(|cause| cause.to_string())?;
            moved.shape().cloned().map_err(|cause| cause.to_string())
        })
        .collect()
}

fn prism_profile_selections<'a>(
    prism: &'a ResolvedSketchPrism<'a>,
) -> impl Iterator<Item = &'a SketchPrismSelection> {
    let extra = prism.additional_outputs.iter().map(|out| &out.selection);
    std::iter::once(prism.selection).chain(extra)
}

fn symmetric_tool_tag(source: FeatureId, occ_idx: usize, part_idx: usize) -> String {
    format!("sym-pat-s{}-o{}-p{}", source.0, occ_idx + 1, part_idx + 1)
}

fn transform_point(point: [f64; 3], motion: &ResolvedBodyMotion) -> Result<[f64; 3], String> {
    let origin = match motion {
        ResolvedBodyMotion::Translation(delta) => return Ok(vec3::add(point, *delta)),
        ResolvedBodyMotion::Rotation { origin, .. }
        | ResolvedBodyMotion::Reflection { origin, .. } => *origin,
    };
    let offset = transform_vector(vec3::sub(point, origin), motion)?;
    Ok(vec3::add(origin, offset))
}

fn transform_vector(vector: [f64; 3], motion: &ResolvedBodyMotion) -> Result<[f64; 3], String> {
    match motion {
        ResolvedBodyMotion::Translation(_) => Ok(vector),
        ResolvedBodyMotion::Rotation {
            direction, radians, ..
        } => {
            let axis = normalize_unit(*direction, "rotation direction")?;
            rotate_vector(vector, axis, *radians)
        }
        ResolvedBodyMotion::Reflection { normal, .. } => {
            let unit_n = normalize_unit(*normal, "reflection normal")?;
            Ok(reflect_vector(vector, unit_n))
        }
    }
}

fn rotate_vector(vector: [f64; 3], unit_axis: [f64; 3], radians: f64) -> Result<[f64; 3], String> {
    if !radians.is_finite() {
        return Err(format!(
            "rotation angle {radians:?}: expected finite radians"
        ));
    }
    let (sin_a, cos_a) = radians.sin_cos();
    let k_dot_v = vec3::dot(unit_axis, vector);
    let k_cross_v = vec3::cross(unit_axis, vector);
    let parallel = vec3::scale(unit_axis, k_dot_v * (1.0 - cos_a));
    Ok(vec3::add(
        vec3::add(vec3::scale(vector, cos_a), vec3::scale(k_cross_v, sin_a)),
        parallel,
    ))
}

fn reflect_vector(vector: [f64; 3], unit_normal: [f64; 3]) -> [f64; 3] {
    let twice_proj = 2.0 * vec3::dot(vector, unit_normal);
    vec3::sub(vector, vec3::scale(unit_normal, twice_proj))
}

fn normalize_unit(vector: [f64; 3], label: &str) -> Result<[f64; 3], String> {
    if !vector.iter().all(|value| value.is_finite()) {
        return Err(format!("{label} {vector:?}: expected finite coordinates"));
    }
    vec3::normalize(vector, DIRECTION_TOL)
        .ok_or_else(|| format!("{label} {vector:?}: expected a nonzero finite direction"))
}

#[cfg(test)]
#[path = "pattern_flip_cut_tests.rs"]
mod tests;
