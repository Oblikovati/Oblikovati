// SPDX-License-Identifier: GPL-2.0-only
//! Tapered extrusion with two sides, built from one tapered prism for each side (#4231, #4424).
//! The names of the faces keep the word "symmetric", because later features store them.
use super::{blend::extrusion_boolean::BooleanTool, extrude_trim_helpers::*, *};
use crate::{
    feature::sketch_prism::{PrismBoolean, ResolvedSketchPrism, SketchPrismSelection},
    identity::{
        DerivedReferenceName, SketchPrismReferenceRole, sketch_prism_output_reference_name,
    },
};
use martensite_tkbrep::topods::Shape;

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
        let selections: Vec<(u32, &SketchPrismSelection)> = std::iter::once((0, input.selection))
            .chain(
                input
                    .additional_outputs
                    .iter()
                    .map(|out| (out.slot, &out.selection)),
            )
            .collect();
        let mut bodies = Vec::with_capacity(selections.len());
        for (slot, selection) in selections {
            let (solid, resolution) = self
                .build_two_sided_tapered_solid(feature, &input, selection)
                .map_err(PartFeatureFailure::Kernel)?;
            let named = self
                .wrap_two_sided_tapered_solid(feature, sketch_id, solid, resolution, slot)
                .map_err(|msg| {
                    PartFeatureFailure::Kernel(
                        Phase::Prism
                            .refused(Kind::InvalidResult, Entity::Body, msg)
                            .for_feature(feature),
                    )
                })?;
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
        let boolean_failure = |message| {
            PartFeatureFailure::Kernel(
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, message)
                    .for_feature(feature),
            )
        };
        let sketch_id = input.sketch.sketch.id();
        let sweep_start = input.sweep_start;
        let depth_z = input.displacement[2];
        let selections: Vec<&SketchPrismSelection> = std::iter::once(input.selection)
            .chain(input.additional_outputs.iter().map(|out| &out.selection))
            .collect();
        let mut profile_shapes = Vec::with_capacity(selections.len());
        let mut resolution = None;
        for selection in selections {
            let (solid, res) = self
                .build_two_sided_tapered_solid(feature, &input, selection)
                .map_err(PartFeatureFailure::Kernel)?;
            if resolution.is_none() {
                resolution = res;
            }
            profile_shapes.push(solid);
        }
        let tools = if input.flip_side_to_cut {
            let body_shape = body
                .native_shape(self.history, self.document)
                .map_err(boolean_failure)?;
            let z_lo = depth_z.min(0.0);
            let z_hi = depth_z.max(0.0);
            let inverted =
                build_flip_side_cut_shape(body_shape, sweep_start, z_lo, z_hi, &profile_shapes)
                    .map_err(boolean_failure)?;
            let (_, sources) = name_solid_faces(
                self.document,
                feature,
                sketch_id,
                "symmetric-taper-flip-cut-face",
                &inverted,
            )
            .map_err(boolean_failure)?;
            vec![BooleanTool {
                shape: inverted,
                sources,
                resolution,
            }]
        } else {
            let mut tools = Vec::with_capacity(profile_shapes.len());
            for (idx, solid) in profile_shapes.into_iter().enumerate() {
                let prefix = format!("symmetric-taper-p{}-face", idx + 1);
                let (_, sources) =
                    name_solid_faces(self.document, feature, sketch_id, &prefix, &solid)
                        .map_err(boolean_failure)?;
                tools.push(BooleanTool {
                    shape: solid,
                    sources,
                    resolution,
                });
            }
            tools
        };
        let candidate = body
            .extrusion_boolean_tools(self.history, self.document, tools, kind)
            .map_err(boolean_failure)?;
        self.finalize_boolean_candidate(feature, body, candidate, None, boolean_failure)
    }

    /// Sweep each side from the plane of the profile with its own taper, and join the two solids.
    pub(super) fn build_two_sided_tapered_solid<'a>(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'a>,
        selection: &'a SketchPrismSelection,
    ) -> Result<(Shape, Option<PrismResolution>), EvaluationFailure> {
        let refused = |phase: Phase, message: String| {
            let message = format!("{}: {message}", two_sides(input));
            let refusal = phase.refused(Kind::InvalidGeometry, Entity::Body, message);
            refusal.for_feature(feature)
        };
        let [front, back] = side_depths(input);
        let plane = shift_plane(input.sweep_start, -back)
            .map_err(|message| refused(Phase::Placement, message))?;
        let tapers = [input.taper_radians, input.second_taper_radians];
        let mut sides = Vec::with_capacity(2);
        for (depth, taper) in [front, back].into_iter().zip(tapers) {
            let mut side = input.one_side(selection, taper);
            side.sweep_start = plane;
            side.displacement = [0.0, 0.0, depth];
            let side = self.build_tapered_side(feature, side);
            sides.push(side.map_err(|cause| refused(Phase::Prism, cause.to_string()))?);
        }
        let fused = fuse_shapes(&sides[0].0, &sides[1].0)
            .map_err(|message| refused(Phase::Prism, message))?;
        validate_trimmed_solid(&fused).map_err(|message| refused(Phase::Validation, message))?;
        let volume =
            crate::kernel::checked_shape::analytic_properties(&fused, "two-sided tapered extrude")
                .map_err(|cause| cause.for_feature(feature))?
                .volume;
        require_volume(volume, sides[0].1 + sides[1].1)
            .map_err(|message| refused(Phase::Validation, message))?;
        Ok((fused, sides[0].2))
    }

    fn build_tapered_side(
        &mut self,
        feature: FeatureId,
        side: ResolvedSketchPrism<'_>,
    ) -> Result<(Shape, f64, Option<PrismResolution>), EvaluationFailure> {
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
        let (body_key, named_faces) = if slot == 0 {
            name_solid_faces(
                self.document,
                feature,
                sketch_id,
                "symmetric-taper-face",
                &solid,
            )?
        } else {
            let body_key = sketch_prism_output_reference_name(
                self.document,
                feature,
                sketch_id,
                slot,
                SketchPrismReferenceRole::Body,
            )?;
            let faces = collect_faces(&solid)?;
            let mut named = Vec::with_capacity(faces.len());
            for (idx, face) in faces.into_iter().enumerate() {
                let role = format!("symmetric-taper-s{slot}-face-{}", idx + 1);
                let name = DerivedReferenceName::new(
                    self.document,
                    feature.0,
                    1,
                    &role,
                    std::slice::from_ref(&body_key),
                )
                .and_then(|n| n.encode())?;
                named.push((name, face));
            }
            (body_key, named)
        };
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
