// SPDX-License-Identifier: GPL-2.0-only
//! Symmetric (mid-plane) tapered extrusion built by fusing two opposite tapered halves (#4231).
use super::{blend::extrusion_boolean::BooleanTool, extrude_trim_helpers::*, *};
use martensite_tkbrep::topods::Shape;
use oblikovati_model::{
    feature::sketch_prism::{PrismBoolean, ResolvedSketchPrism, SketchPrismSelection},
    identity::{
        DerivedReferenceName, SketchPrismReferenceRole, sketch_prism_output_reference_name,
    },
    sketch::SketchPlane,
};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_symmetric_tapered_prism(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedSolid, EvaluationFailure> {
        let sketch_id = input.sketch.sketch.id();
        let (solid, resolution) =
            self.build_symmetric_tapered_solid(feature, &input, input.selection)?;
        self.wrap_symmetric_tapered_solid(feature, sketch_id, solid, resolution, 0)
            .map_err(|msg| {
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, msg)
                    .for_feature(feature)
            })
    }

    pub(super) fn evaluate_symmetric_tapered_prism_outputs(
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
                .build_symmetric_tapered_solid(feature, &input, selection)
                .map_err(PartFeatureFailure::Kernel)?;
            let named = self
                .wrap_symmetric_tapered_solid(feature, sketch_id, solid, resolution, slot)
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

    pub(super) fn evaluate_symmetric_tapered_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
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
                .build_symmetric_tapered_solid(feature, &input, selection)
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
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(boolean_failure)?;
        let result = NamedSolid::Derived(Box::new(named));
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }

    fn build_symmetric_tapered_solid(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        selection: &SketchPrismSelection,
    ) -> Result<(Shape, Option<PrismResolution>), EvaluationFailure> {
        let total_depth = input.displacement[2];
        let half_depth = total_depth * 0.5;
        let total_mm = total_depth.abs() * 10.0;
        let half_mm = half_depth.abs() * 10.0;
        let angle_deg = input.taper_radians.to_degrees();
        let mid_plane = shift_plane(input.sweep_start, half_depth).map_err(|msg| {
            Phase::Placement
                .refused(Kind::InvalidGeometry, Entity::Body, msg)
                .for_feature(feature)
        })?;
        let (pos_shape, pos_vol, resolution) = self
            .build_tapered_half(feature, input, selection, mid_plane, half_depth)
            .map_err(|cause| {
                symmetric_taper_failure(feature, total_mm, half_mm, angle_deg, cause)
            })?;
        let (neg_shape, neg_vol, _) = self
            .build_tapered_half(feature, input, selection, mid_plane, -half_depth)
            .map_err(|cause| {
                symmetric_taper_failure(feature, total_mm, half_mm, angle_deg, cause)
            })?;
        let fused = fuse_shapes(&pos_shape, &neg_shape).map_err(|msg| {
            Phase::Prism
                .refused(
                    Kind::InvalidGeometry,
                    Entity::Body,
                    format!(
                        "symmetric extrude cannot be built for total distance {total_mm:.4} mm \
                         (half {half_mm:.4} mm) and taper {angle_deg:.4} deg: {msg}"
                    ),
                )
                .for_feature(feature)
        })?;
        validate_trimmed_solid(&fused).map_err(|msg| {
            Phase::Validation
                .refused(
                    Kind::InvalidGeometry,
                    Entity::Body,
                    format!(
                        "symmetric extrude produced invalid solid for total distance {total_mm:.4} mm \
                         (half {half_mm:.4} mm) and taper {angle_deg:.4} deg: {msg}"
                    ),
                )
                .for_feature(feature)
        })?;
        let fused_vol =
            crate::checked_shape::analytic_properties(&fused, "symmetric tapered extrude")
                .map_err(|cause| cause.for_feature(feature))?
                .volume;
        let expected_vol = pos_vol + neg_vol;
        if expected_vol <= 0.0 || ((fused_vol - expected_vol).abs() / expected_vol) > 1e-3 {
            return Err(Phase::Validation
                .refused(
                    Kind::InvalidGeometry,
                    Entity::Body,
                    format!(
                        "symmetric extrude volume mismatch for total distance {total_mm:.4} mm \
                         (half {half_mm:.4} mm) and taper {angle_deg:.4} deg: \
                         got {fused_vol:.6} cm^3, expected {expected_vol:.6} cm^3"
                    ),
                )
                .for_feature(feature));
        }
        Ok((fused, resolution))
    }

    fn build_tapered_half(
        &mut self,
        feature: FeatureId,
        input: &ResolvedSketchPrism<'_>,
        selection: &SketchPrismSelection,
        mid_plane: SketchPlane,
        signed_half_depth: f64,
    ) -> Result<(Shape, f64, Option<PrismResolution>), EvaluationFailure> {
        let half_input = ResolvedSketchPrism {
            sketch: oblikovati_model::history::ResolvedDocumentSketch {
                sketch: input.sketch.sketch,
                plane: input.sketch.plane,
                verification: input.sketch.verification,
            },
            sweep_start: mid_plane,
            selection,
            additional_outputs: &[],
            displacement: [0.0, 0.0, signed_half_depth],
            taper_radians: input.taper_radians,
            symmetric: false,
            flip_side_to_cut: false,
        };
        let snap = match &mut self.prism {
            Some(prism) => prism.evaluate_prism(feature, half_input)?,
            None => self.diagnostic.evaluate_prism(feature, half_input)?,
        };
        let resolution = snap.certification.as_ref().map(|e| e.resolution);
        let volume = snap.snapshot.report().properties.volume;
        Ok((snap.snapshot.shape, volume, resolution))
    }

    fn wrap_symmetric_tapered_solid(
        &self,
        feature: FeatureId,
        sketch_id: oblikovati_model::document_sketch::DocumentSketchId,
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

fn symmetric_taper_failure(
    feature: FeatureId,
    total_mm: f64,
    half_mm: f64,
    angle_deg: f64,
    cause: EvaluationFailure,
) -> EvaluationFailure {
    Phase::Prism
        .refused(
            Kind::InvalidGeometry,
            Entity::Body,
            format!(
                "symmetric extrude cannot be built for total distance {total_mm:.4} mm \
                 (half {half_mm:.4} mm) and taper {angle_deg:.4} deg: {cause}"
            ),
        )
        .for_feature(feature)
}
