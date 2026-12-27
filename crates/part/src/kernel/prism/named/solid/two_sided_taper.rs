// SPDX-License-Identifier: GPL-2.0-only
//! Tapered extrusion with two sides, built from one tapered prism for each side (#4231, #4424).
//! The names of the faces keep the word "symmetric", because later features store them.
use super::{blend::extrusion_boolean::BooleanTool, extrude_trim_helpers::*, *};
use crate::{
    feature::sketch_prism::{PrismBoolean, ResolvedSketchPrism, SketchPrismSelection},
    identity::{SketchPrismReferenceRole, sketch_prism_output_reference_name},
};
use martensite_tkbrep::topods::Shape;

/// One side: its solid, its volume, and the resolution of its build.
type TaperedSide = (Shape, f64, Option<PrismResolution>);

/// The solid of each profile, and the resolution of the first one that has one.
struct ProfileSolids {
    shapes: Vec<Shape>,
    resolution: Option<PrismResolution>,
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_two_sided_tapered_prism(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedSolid, EvaluationFailure> {
        let sketch_id = input.sketch.sketch.id();
        let (solid, resolution) =
            self.build_two_sided_tapered_solid(feature, &input, input.selection)?;
        self.wrap_two_sided_tapered_solid(feature, sketch_id, solid, resolution, 0)
            .map_err(|msg| {
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, msg)
                    .for_feature(feature)
            })
    }

    pub(super) fn evaluate_two_sided_tapered_prism_outputs(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let sketch_id = input.sketch.sketch.id();
        let mut bodies = Vec::with_capacity(1 + input.additional_outputs.len());
        for (slot, selection) in all_outputs(&input) {
            let (solid, resolution) = self
                .build_two_sided_tapered_solid(feature, &input, selection)
                .map_err(PartFeatureFailure::Kernel)?;
            let named = self
                .wrap_two_sided_tapered_solid(feature, sketch_id, solid, resolution, slot)
                .map_err(|cause| eval_helpers::prism_refusal(feature, cause))?;
            bodies.push(named);
        }
        Ok(bodies)
    }

    pub(super) fn evaluate_two_sided_tapered_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let refused = |cause| eval_helpers::prism_refusal(feature, cause);
        let profiles = self
            .two_sided_profiles(feature, &input)
            .map_err(PartFeatureFailure::Kernel)?;
        let tools = match input.flip_side_to_cut {
            true => self.outside_tool(feature, body, &input, &profiles),
            false => self.profile_tools(feature, &input, profiles),
        };
        let candidate = body
            .extrusion_boolean_tools(self.history, self.document, tools.map_err(refused)?, kind)
            .map_err(refused)?;
        self.finalize_boolean_candidate(feature, body, candidate, None, refused)
    }

    /// Build one solid for each profile of the feature.
    fn two_sided_profiles(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
    ) -> Result<ProfileSolids, EvaluationFailure> {
        let mut profiles = ProfileSolids {
            shapes: Vec::with_capacity(1 + input.additional_outputs.len()),
            resolution: None,
        };
        for (_, selection) in all_outputs(input) {
            let (solid, resolution) =
                self.build_two_sided_tapered_solid(feature, input, selection)?;
            profiles.resolution = profiles.resolution.or(resolution);
            profiles.shapes.push(solid);
        }
        Ok(profiles)
    }

    /// The material of `body` outside the profiles, for a cut with the side flipped.
    fn outside_tool(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        input: &ResolvedSketchPrism<'_>,
        profiles: &ProfileSolids,
    ) -> Result<Vec<BooleanTool>, String> {
        let body = body.native_shape(self.history, self.document)?;
        let d = input.displacement[2];
        let shape = build_flip_side_cut_shape(
            body,
            input.sweep_start,
            d.min(0.0),
            d.max(0.0),
            &profiles.shapes,
        )?;
        let sk = input.sketch.sketch.id();
        let (_, sources) = name_solid_faces(
            self.document,
            feature,
            sk,
            "symmetric-taper-flip-cut-face",
            &shape,
        )?;
        Ok(vec![BooleanTool {
            shape,
            sources,
            resolution: profiles.resolution,
        }])
    }

    fn profile_tools(
        &self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        profiles: ProfileSolids,
    ) -> Result<Vec<BooleanTool>, String> {
        let sketch = input.sketch.sketch.id();
        let resolution = profiles.resolution;
        let numbered = profiles.shapes.into_iter().zip(1..);
        let tools = numbered.map(|(shape, number): (Shape, usize)| {
            let role = format!("symmetric-taper-p{number}-face");
            let (_, sources) = name_solid_faces(self.document, feature, sketch, &role, &shape)?;
            Ok(BooleanTool {
                shape,
                sources,
                resolution,
            })
        });
        tools.collect()
    }

    /// Sweep each side from the plane of the profile with its own taper, and join the two solids.
    pub(super) fn build_two_sided_tapered_solid<'a>(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'a>,
        selection: &'a SketchPrismSelection,
    ) -> Result<(Shape, Option<PrismResolution>), EvaluationFailure> {
        let [front_d, back_d] = side_depths(input);
        let plane = shift_plane(input.sweep_start, -back_d)
            .map_err(|m| refusal(feature, input, Phase::Placement, m))?;
        let front = self.build_one_tapered_side(
            feature,
            input,
            selection,
            plane,
            (front_d, input.taper_radians),
        )?;
        let back = self.build_one_tapered_side(
            feature,
            input,
            selection,
            plane,
            (back_d, input.second_taper_radians),
        )?;
        Ok((join_sides(feature, input, [&front, &back])?, front.2))
    }

    fn build_one_tapered_side<'a>(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'a>,
        selection: &'a SketchPrismSelection,
        plane: SketchPlane,
        (depth, taper): (f64, f64),
    ) -> Result<TaperedSide, EvaluationFailure> {
        let mut side = input.one_side(selection, taper);
        side.sweep_start = plane;
        side.displacement = [0.0, 0.0, depth];
        self.build_tapered_side(feature, side)
            .map_err(|cause| refusal(feature, input, Phase::Prism, cause.to_string()))
    }

    fn build_tapered_side(
        &mut self,
        feature: FeatureId,
        side: ResolvedSketchPrism<'_>,
    ) -> Result<TaperedSide, EvaluationFailure> {
        let snap = match self.resolution {
            Some(policy) => self.evaluate_certified_prism(feature, policy, side)?,
            None => self.evaluate_diagnostic_prism(feature, side)?,
        };
        let resolution = snap.certification.as_ref().map(|e| e.resolution);
        let volume = snap.snapshot.report().properties.volume;
        Ok((snap.snapshot.shape, volume, resolution))
    }

    fn wrap_two_sided_tapered_solid(
        &self,
        feature: FeatureId,
        sketch_id: crate::document_sketch::DocumentSketchId,
        solid: Shape,
        resolution: Option<PrismResolution>,
        slot: u32,
    ) -> Result<NamedSolid, String> {
        let (body_key, named_faces) = self.output_names(feature, sketch_id, &solid, slot)?;
        let candidate = blend::BlendCandidate::standalone(
            resolution,
            solid,
            &named_faces,
            body_key,
            self.document,
            self.history.evaluation_scope(),
        );
        let named = candidate.name_topology(self.history, self.document, feature)?;
        Ok(NamedSolid::Derived(Box::new(named)))
    }

    /// The name of the body in `slot`, and of its faces.
    fn output_names(
        &self,
        feature: FeatureId,
        sketch: crate::document_sketch::DocumentSketchId,
        solid: &Shape,
        slot: u32,
    ) -> Result<NamedSolidFaces, String> {
        if slot == 0 {
            let role = "symmetric-taper-face";
            return name_solid_faces(self.document, feature, sketch, role, solid);
        }
        let role = SketchPrismReferenceRole::Body;
        let body = sketch_prism_output_reference_name(self.document, feature, sketch, slot, role)?;
        let role = format!("symmetric-taper-s{slot}-face");
        let faces = name_faces_of(self.document, feature, &body, &role, solid)?;
        Ok((body, faces))
    }
}

/// The output slot and the profile of each body of the feature.
fn all_outputs<'a>(
    input: &ResolvedSketchPrism<'a>,
) -> impl Iterator<Item = (u32, &'a SketchPrismSelection)> + use<'a> {
    let more = input.additional_outputs.iter();
    std::iter::once((0, input.selection)).chain(more.map(|output| (output.slot, &output.selection)))
}

/// Join the two sides to one checked solid.
fn join_sides(
    feature: FeatureId,
    input: &ResolvedSketchPrism<'_>,
    [front, back]: [&TaperedSide; 2],
) -> Result<Shape, EvaluationFailure> {
    let refused = |phase, message| refusal(feature, input, phase, message);
    let joined =
        fuse_shapes(&front.0, &back.0).map_err(|message| refused(Phase::Prism, message))?;
    validate_trimmed_solid(&joined).map_err(|message| refused(Phase::Validation, message))?;
    let subject = "two-sided tapered extrude";
    let properties = crate::kernel::checked_shape::analytic_properties(&joined, subject)
        .map_err(|cause| cause.for_feature(feature))?;
    require_volume(properties.volume, front.1 + back.1)
        .map_err(|message| refused(Phase::Validation, message))?;
    Ok(joined)
}

fn refusal(
    feature: FeatureId,
    input: &ResolvedSketchPrism<'_>,
    phase: Phase,
    message: String,
) -> EvaluationFailure {
    let message = format!("{}: {message}", two_sides(input));
    let refusal = phase.refused(Kind::InvalidGeometry, Entity::Body, message);
    refusal.for_feature(feature)
}

/// The signed depths from the plane of the profile: along the sweep, and against it.
fn side_depths(input: &ResolvedSketchPrism<'_>) -> [f64; 2] {
    let back = input.neutral.unwrap_or_default();
    [input.displacement[2] - back, -back]
}

fn two_sides(input: &ResolvedSketchPrism<'_>) -> String {
    let total = input.displacement[2].abs() * 10.0;
    let [front, back] = side_depths(input).map(|depth| depth.abs() * 10.0);
    let first = input.taper_radians.to_degrees();
    let second = input.second_taper_radians.to_degrees();
    format!(
        "two-sided extrude cannot be built for total distance {total:.4} mm ({front:.4} mm with \
         taper {first:.4} deg, and {back:.4} mm with taper {second:.4} deg)"
    )
}

/// The two sides only touch in the plane of the profile, thus their volumes add up.
fn require_volume(volume: f64, expected: f64) -> Result<(), String> {
    let share = (volume - expected).abs() / expected;
    match expected > 0.0 && share <= 1e-3 {
        true => Ok(()),
        false => Err(format!("got {volume:.6} cm^3, expected {expected:.6} cm^3")),
    }
}
