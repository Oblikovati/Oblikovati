// SPDX-License-Identifier: GPL-2.0-only
//! Resolve sketches and construct solid features in program order.
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, PartFeatureProgramError,
    body_lineage::BodySlot,
    body_resolution::{resolve_body_face, resolve_body_slot},
    evaluate::require_replay_current,
    replay_observer::{collect_sketch_solve_order, feature_sketch_ids},
};
use crate::{
    feature::{
        AuthoredFeature, FeatureId, derived_part::DerivedPartDefinition,
        imported_model::ImportedModelDefinition, sketch_coil::SketchCoilDefinition,
        sketch_decal::SketchDecalDefinition, sketch_emboss::SketchEmbossDefinition,
        sketch_loft::SketchLoftDefinition, sketch_prism::SketchPrismDefinition,
        sketch_revolve::SketchRevolveDefinition, sketch_rib::SketchRibDefinition,
        sketch_sweep::SketchSweepDefinition, unwrap::UnwrapDefinition,
    },
    history::DocumentSnapshot,
};
use std::borrow::Cow;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn solve_feature_sketch(
        &self,
        snapshot: &mut Cow<'_, DocumentSnapshot>,
        id: FeatureId,
        options: crate::eval_source::SketchSolveLimits,
        completed: usize,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PartFeatureProgramError> {
        let Ok(feature) = snapshot.work_geometry.get(id) else {
            return Ok(());
        };
        let Some(sketches) = feature_sketch_ids(feature.definition()) else {
            return Ok(());
        };
        let candidate = snapshot.to_mut();
        let solve_order = collect_sketch_solve_order(candidate, sketches);
        for sketch in solve_order {
            self.solve_one_sketch_step(candidate, sketch, options, completed, cancelled)?;
        }
        let _ = candidate.sketches.recompute_spatial_planar_links(|placed| {
            placed
                .plane_with_axes(Some(&self.datums), &self.datums)
                .map_err(|cause| cause.to_string())
        });
        Ok(())
    }

    fn solve_one_sketch_step(
        &self,
        candidate: &mut DocumentSnapshot,
        sketch: oblikovati_sketch::DocumentSketchId,
        options: crate::eval_source::SketchSolveLimits,
        completed: usize,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PartFeatureProgramError> {
        if let Ok(solved) = candidate.solve_one_document_sketch_with_datums(
            sketch,
            options,
            &mut *cancelled,
            &self.datums,
        ) {
            require_replay_current(solved.report.cancelled || cancelled(), completed)?;
            candidate.sketches = solved.candidate;
        }
        Ok(())
    }

    pub(super) fn evaluate_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: &AuthoredFeature<PartFeatureDefinition>,
        definition: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        if snapshot.sketches.spatial(definition.sketch()).is_some() {
            return self.evaluate_spatial_prism(snapshot, backend, feature, definition);
        }
        if snapshot
            .sketches
            .get(definition.sketch())
            .is_ok_and(|sketch| sketch.is_wrapped_cylinder())
        {
            return self.evaluate_wrapped_cylinder_prism(
                snapshot,
                backend,
                feature.id(),
                definition,
            );
        }
        if let Some(target) = definition.boolean_target() {
            return self.replace_with_prism(snapshot, backend, feature.id(), target, definition);
        }
        self.evaluate_standalone_prism(snapshot, backend, feature.id(), definition)
    }

    fn evaluate_spatial_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: &AuthoredFeature<PartFeatureDefinition>,
        definition: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let projected =
            crate::feature::sketch_prism::spatial_coplanar::snapshot_for_coplanar_spatial_extrude(
                snapshot, definition,
            )
            .map_err(PartFeatureFailure::Inputs)?;
        self.evaluate_prism(&projected, backend, feature, definition)
    }

    fn evaluate_standalone_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature_id: FeatureId,
        definition: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let resolved = self.resolve_standalone_prism_input(snapshot, backend, definition);
        let input = match resolved {
            Ok(input) => input,
            Err(err) => {
                return self
                    .evaluate_surface_extent_prism(snapshot, backend, feature_id, definition, err);
            }
        };
        if !input.additional_outputs.is_empty() {
            return self.store_multi_output_prism(backend, feature_id, input);
        }
        let body = backend
            .evaluate_prism(feature_id, input)
            .map_err(PartFeatureFailure::Kernel)?;
        self.register_single_body(feature_id, body)
    }

    fn resolve_standalone_prism_input<'a>(
        &self,
        snapshot: &'a DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &'a SketchPrismDefinition,
    ) -> Result<
        crate::feature::sketch_prism::ResolvedSketchPrism<'a>,
        crate::feature::sketch_prism::SketchPrismError,
    > {
        let resolve_face =
            |reference: &_| resolve_body_face(&self.bodies, &self.body_lineage, backend, reference);
        let resolver = crate::feature::work_geometry::DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &resolve_face,
        };
        definition.resolve_with_datums(snapshot, &self.datums, &resolver, |_, _| {
            Err("through-all extent: expected Cut against a current target body".into())
        })
    }

    fn evaluate_surface_extent_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature_id: FeatureId,
        definition: &SketchPrismDefinition,
        planar_err: crate::feature::sketch_prism::SketchPrismError,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let Some(bounds) = self.try_resolve_surface_bounds(snapshot, backend, definition, None)?
        else {
            return Err(PartFeatureFailure::Inputs(planar_err));
        };
        let input = definition
            .resolve_for_surface_extent(snapshot, &self.datums)
            .map_err(PartFeatureFailure::Inputs)?;
        let body = backend.evaluate_prism_to_surface(feature_id, None, input, bounds)?;
        self.register_single_body(feature_id, body)
    }

    fn store_multi_output_prism(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature_id: FeatureId,
        input: crate::feature::sketch_prism::ResolvedSketchPrism<'_>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slots: Vec<_> = std::iter::once(BodySlot::from(feature_id))
            .chain(input.additional_outputs.iter().map(|output| BodySlot {
                feature: feature_id,
                output: output.slot,
            }))
            .collect();
        let bodies = backend.evaluate_prism_outputs(feature_id, input)?;
        if bodies.len() != slots.len() {
            return Err(PartFeatureFailure::BodyReference(format!(
                "extrude outputs: expected {} bodies, got {}",
                slots.len(),
                bodies.len()
            )));
        }
        self.body_lineage
            .register_outputs(feature_id, slots.iter().copied().collect())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.extend(slots.into_iter().zip(bodies));
        Ok(())
    }

    fn register_single_body(
        &mut self,
        feature_id: FeatureId,
        body: crate::kernel::NamedSolid,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        self.body_lineage
            .register(feature_id)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature_id.into(), body);
        Ok(())
    }

    fn evaluate_wrapped_cylinder_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve_wrapped_cylinder(snapshot)
            .map_err(PartFeatureFailure::Inputs)?;
        let face_slot = super::body_resolution::resolve_body_face_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            input.support.face(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        if let Some(target) = definition.boolean_target() {
            let target_slot = resolve_body_slot(
                &self.bodies,
                &self.body_lineage,
                backend,
                target.source(),
                target.key(),
            )
            .map_err(PartFeatureFailure::BodyReference)?;
            if target_slot != face_slot {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "wrapped cylinder extrusion target {target_slot:?}: expected support body {face_slot:?}"
                )));
            }
        }
        let body = self.bodies.get(&face_slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "wrapped cylinder support {face_slot:?}: expected an active body"
            ))
        })?;
        let result = backend.evaluate_wrapped_cylinder_prism(feature, body, input)?;
        self.commit_replaced_body(face_slot, feature, result)
    }

    pub(super) fn evaluate_loft(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchLoftDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let sections = definition
            .resolve(snapshot, &self.datums)
            .map_err(PartFeatureFailure::LoftInput)?;
        let body = backend.evaluate_loft(feature, sections)?;
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), body);
        Ok(())
    }

    fn register_new_body(
        &mut self,
        feature: FeatureId,
        body: crate::kernel::NamedSolid,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), body);
        Ok(())
    }

    fn apply_boolean_replacement(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        source: FeatureId,
        key: &[u8],
        evaluate: impl FnOnce(
            &mut crate::kernel::PartKernelEvaluator<'_>,
            &crate::kernel::NamedSolid,
        ) -> Result<
            crate::kernel::NamedSolid,
            PartFeatureFailure<crate::kernel::EvaluationFailure>,
        >,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        let result = evaluate(backend, &self.bodies[&slot])?;
        self.accept_body_replacement(backend, feature, slot, key, result)
    }

    pub(super) fn evaluate_revolve(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchRevolveDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(|cause| PartFeatureFailure::RevolveInput(Box::new(cause)))?;
        if let Some((operation, key, source)) = definition.boolean_target() {
            return self.apply_boolean_replacement(
                backend,
                feature,
                source,
                key,
                |backend, target| {
                    backend.evaluate_revolve_boolean(feature, target, input, operation)
                },
            );
        }
        let body = backend.evaluate_revolve(feature, input)?;
        self.register_new_body(feature, body)
    }

    pub(super) fn evaluate_coil(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchCoilDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(PartFeatureFailure::CoilInput)?;
        if let Some((operation, key, source)) = definition.boolean_target() {
            return self.apply_boolean_replacement(
                backend,
                feature,
                source,
                key,
                |backend, target| backend.evaluate_coil_boolean(feature, target, input, operation),
            );
        }
        let body = backend.evaluate_coil(feature, input)?;
        self.register_new_body(feature, body)
    }

    pub(super) fn evaluate_derived_part(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &DerivedPartDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition.resolve();
        if !input.include_bodies {
            return Ok(());
        }
        let body = backend.evaluate_derived_part(feature, input)?;
        self.register_new_body(feature, body)
    }

    pub(super) fn evaluate_imported_model(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ImportedModelDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition.resolve();
        let body = backend.evaluate_imported_model(feature, input)?;
        self.register_new_body(feature, body)
    }

    pub(super) fn evaluate_unwrap(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &UnwrapDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let (target_key, target_feature) = definition.target_body();
        let slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            target_feature,
            target_key,
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let target = self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "unwrap target {target_feature:?}: expected an active body"
            ))
        })?;
        let surface = backend.evaluate_unwrap(feature, target, definition.resolve())?;
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), surface);
        Ok(())
    }

    pub(super) fn evaluate_emboss(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchEmbossDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(PartFeatureFailure::EmbossInput)?;
        let (key, source) = definition.target_body();
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        let result = backend.evaluate_emboss(feature, &self.bodies[&slot], input)?;
        self.accept_body_replacement(backend, feature, slot, key, result)
    }

    pub(super) fn evaluate_rib(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchRibDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(PartFeatureFailure::RibInput)?;
        let (key, source) = definition.target_body();
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        let result = backend.evaluate_rib(feature, &self.bodies[&slot], input)?;
        self.accept_body_replacement(backend, feature, slot, key, result)
    }

    pub(super) fn evaluate_decal(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchDecalDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(PartFeatureFailure::DecalInput)?;
        let (key, source) = definition.target_body();
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        let result = backend.evaluate_decal(feature, &self.bodies[&slot], input)?;
        self.accept_body_replacement(backend, feature, slot, key, result)
    }

    pub(super) fn evaluate_sweep(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SketchSweepDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(|cause| PartFeatureFailure::SweepInput(Box::new(cause)))?;
        if let Some((operation, key, source)) = definition.boolean_target() {
            let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
                .map_err(PartFeatureFailure::BodyReference)?;
            let result =
                backend.evaluate_sweep_boolean(feature, &self.bodies[&slot], input, operation)?;
            return self.accept_body_replacement(backend, feature, slot, key, result);
        }
        let body = backend.evaluate_sweep(feature, input)?;
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), body);
        Ok(())
    }
}
