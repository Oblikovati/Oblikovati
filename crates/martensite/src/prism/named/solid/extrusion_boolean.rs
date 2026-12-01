// SPDX-License-Identifier: GPL-2.0-only
use super::{blend::extrusion_boolean::BooleanTool, extrude_trim_helpers::*, *};
use oblikovati_model::feature::sketch_prism::PrismBoolean;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_named_prism_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchPrism<'_>,
        kind: PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if input.symmetric && input.taper_radians != 0.0 {
            return self.evaluate_symmetric_tapered_boolean(feature, body, input, kind);
        }
        let boolean_failure = |message| {
            PartFeatureFailure::Kernel(
                Phase::Prism
                    .refused(Kind::InvalidResult, Entity::Body, message)
                    .for_feature(feature),
            )
        };
        let multi = !input.additional_outputs.is_empty();
        let flip = input.flip_side_to_cut;
        let sweep_start = input.sweep_start;
        let depth_z = input.displacement[2];
        let sketch_id = input.sketch.sketch.id();

        if !multi && !flip {
            let prism = self.prism.as_mut().ok_or_else(|| {
                PartFeatureFailure::Unsupported(format!(
                    "extrude {kind}: expected certified prism replay"
                ))
            })?;
            let tool = prism
                .evaluate_prism(feature, input)
                .map_err(PartFeatureFailure::Kernel)?;
            let (candidate, properties) = body
                .extrusion_boolean_candidate_with_properties(
                    self.history,
                    self.document,
                    &tool,
                    kind,
                )
                .map_err(boolean_failure)?;
            let mut named = candidate
                .name_topology(self.history, self.document, feature)
                .map_err(boolean_failure)?;
            named.set_cached_properties(properties);
            let result = NamedSolid::Derived(Box::new(named));
            self.verify_result_lineage(body, &result)
                .map_err(PartFeatureFailure::BodyReference)?;
            return Ok(result);
        }

        let snapshots = {
            let prism = self.prism.as_mut().ok_or_else(|| {
                PartFeatureFailure::Unsupported(format!(
                    "extrude {kind}: expected certified prism replay"
                ))
            })?;
            if multi {
                prism
                    .evaluate_prism_outputs(feature, input)
                    .map_err(PartFeatureFailure::Kernel)?
            } else {
                vec![
                    prism
                        .evaluate_prism(feature, input)
                        .map_err(PartFeatureFailure::Kernel)?,
                ]
            }
        };

        let tools = if flip {
            let body_shape = body
                .native_shape(self.history, self.document)
                .map_err(boolean_failure)?;
            let profile_shapes: Vec<_> = snapshots
                .iter()
                .map(|snap| snap.snapshot.shape.clone())
                .collect();
            let z_lo = depth_z.min(0.0);
            let z_hi = depth_z.max(0.0);
            let inverted =
                build_flip_side_cut_shape(body_shape, sweep_start, z_lo, z_hi, &profile_shapes)
                    .map_err(boolean_failure)?;
            let (_, sources) = name_solid_faces(
                self.document,
                feature,
                sketch_id,
                "flip-cut-face",
                &inverted,
            )
            .map_err(boolean_failure)?;
            let resolution = snapshots
                .first()
                .and_then(|snap| snap.certification.as_ref().map(|e| e.resolution));
            vec![BooleanTool {
                shape: inverted,
                sources,
                resolution,
            }]
        } else {
            snapshots
                .iter()
                .map(|snap| snap.boolean_tool(self.history, self.document))
                .collect::<Result<Vec<_>, _>>()
                .map_err(boolean_failure)?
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
}
