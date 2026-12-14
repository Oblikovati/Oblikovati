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
        self.solve_feature_sketch_only(snapshot, id, options, completed, cancelled)?;
        self.recompute_spatial_planar_links(snapshot, id)
            .map_err(|cause| PartFeatureProgramError::Prism { feature: id, cause })
    }

    pub(super) fn solve_feature_sketch_only(
        &self,
        snapshot: &mut Cow<'_, DocumentSnapshot>,
        id: FeatureId,
        options: crate::eval_source::SketchSolveLimits,
        completed: usize,
        cancelled: &mut impl FnMut() -> bool,
    ) -> Result<(), PartFeatureProgramError> {
        let Some(sketches) = feature_sketches_for(snapshot, id) else {
            return Ok(());
        };
        let candidate = snapshot.to_mut();
        for sketch in collect_sketch_solve_order(candidate, sketches) {
            self.solve_one_sketch_step(candidate, sketch, options, completed, cancelled)?;
        }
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
        def: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let (sk, id) = (def.sketch(), feature.id());
        if snapshot.sketches.spatial(sk).is_some() {
            return self.evaluate_spatial_prism(snapshot, backend, feature, def);
        }
        if is_wrapped_sketch(snapshot, sk) {
            return self.evaluate_wrapped_cylinder_prism(snapshot, backend, id, def);
        }
        if let Some(op) = def.boolean_operation() {
            return self.evaluate_boolean_prism(snapshot, backend, id, op, def);
        }
        self.evaluate_standalone_prism(snapshot, backend, id, def)
    }

    fn evaluate_boolean_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        id: FeatureId,
        op: crate::feature::sketch_prism::PrismBoolean,
        def: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        if def.is_auto_boolean() {
            return self.replace_with_auto_prism(snapshot, backend, id, op, def);
        }
        if !def.additional_boolean_targets().is_empty() {
            return self.replace_with_multibody_prism(snapshot, backend, id, op, def);
        }
        let target = def.boolean_target().ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!("extrude {op}: expected target body"))
        })?;
        self.replace_with_prism(snapshot, backend, id, target, def)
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
        id: FeatureId,
        def: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = match self.resolve_standalone_prism_input(snapshot, backend, def) {
            Ok(input) => input,
            Err(err) => return self.evaluate_surface_extent_prism(snapshot, backend, id, def, err),
        };
        if !input.additional_outputs.is_empty() {
            return self.store_multi_output_prism(backend, id, input);
        }
        let body = backend
            .evaluate_prism(id, input)
            .map_err(PartFeatureFailure::Kernel)?;
        self.register_single_body(id, body)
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
        id: FeatureId,
        input: crate::feature::sketch_prism::ResolvedSketchPrism<'_>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slots = prism_output_slots(id, &input);
        let bodies = backend.evaluate_prism_outputs(id, input)?;
        if bodies.len() != slots.len() {
            let msg = format!("extrude outputs: {} != {}", bodies.len(), slots.len());
            return Err(PartFeatureFailure::BodyReference(msg));
        }
        let merged: Vec<(BodySlot, _)> = backend
            .merge_touching_prism_outputs(id, bodies)?
            .into_iter()
            .map(|(idx, body)| (slots[idx], body))
            .collect();
        if merged.len() == 1 && merged[0].0 == BodySlot::from(id) {
            let (_, body) = merged.into_iter().next().expect("checked single body");
            return self.register_single_body(id, body);
        }
        self.body_lineage
            .register_outputs(id, merged.iter().map(|(slot, _)| *slot).collect())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.extend(merged);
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
        let face_slot = self.resolve_wrapped_support_slot(backend, &input, definition)?;
        let body = self.bodies.get(&face_slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "wrapped cylinder support {face_slot:?}: expected an active body"
            ))
        })?;
        let result = backend.evaluate_wrapped_cylinder_prism(feature, body, input)?;
        self.commit_replaced_body(face_slot, feature, result)
    }

    fn resolve_wrapped_support_slot(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        input: &crate::feature::sketch_prism::ResolvedWrappedCylinderPrism<'_>,
        definition: &SketchPrismDefinition,
    ) -> Result<BodySlot, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let face_slot = super::body_resolution::resolve_body_face_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            input.support.face(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        self.verify_wrapped_boolean_slot(backend, definition, face_slot)?;
        Ok(face_slot)
    }

    fn verify_wrapped_boolean_slot(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        def: &SketchPrismDefinition,
        face_slot: BodySlot,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let Some(t) = def.boolean_target() else {
            return Ok(());
        };
        let (src, key) = (t.source(), t.key());
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, src, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        if slot != face_slot {
            let msg = format!("wrapped target {slot:?}: expected support {face_slot:?}");
            return Err(PartFeatureFailure::BodyReference(msg));
        }
        Ok(())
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
        self.register_single_body(feature, body)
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
        if let Some((op, key, src)) = definition.boolean_target() {
            return self.apply_boolean_replacement(backend, feature, src, key, |b, target| {
                b.evaluate_revolve_boolean(feature, target, input, op)
            });
        }
        let body = backend.evaluate_revolve(feature, input)?;
        self.register_single_body(feature, body)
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
        if let Some((op, key, src)) = definition.boolean_target() {
            return self.apply_boolean_replacement(backend, feature, src, key, |b, target| {
                b.evaluate_coil_boolean(feature, target, input, op)
            });
        }
        let body = backend.evaluate_coil(feature, input)?;
        self.register_single_body(feature, body)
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
        self.register_single_body(feature, body)
    }

    pub(super) fn evaluate_imported_model(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ImportedModelDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let body = backend.evaluate_imported_model(feature, definition.resolve())?;
        self.register_single_body(feature, body)
    }

    pub(super) fn evaluate_unwrap(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &UnwrapDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let (key, src) = definition.target_body();
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, src, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        let target = self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!("unwrap target {src:?}: missing"))
        })?;
        let surface = backend.evaluate_unwrap(feature, target, definition.resolve())?;
        self.register_single_body(feature, surface)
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
        let (key, src) = definition.target_body();
        self.apply_boolean_replacement(backend, feature, src, key, |b, target| {
            b.evaluate_emboss(feature, target, input)
        })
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
        let (key, src) = definition.target_body();
        self.apply_boolean_replacement(backend, feature, src, key, |b, target| {
            b.evaluate_rib(feature, target, input)
        })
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
        let (key, src) = definition.target_body();
        self.apply_boolean_replacement(backend, feature, src, key, |b, target| {
            b.evaluate_decal(feature, target, input)
        })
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
        if let Some((op, key, src)) = definition.boolean_target() {
            return self.apply_boolean_replacement(backend, feature, src, key, |b, target| {
                b.evaluate_sweep_boolean(feature, target, input, op)
            });
        }
        let body = backend.evaluate_sweep(feature, input)?;
        self.register_single_body(feature, body)
    }
}

fn prism_output_slots(
    feature_id: FeatureId,
    input: &crate::feature::sketch_prism::ResolvedSketchPrism<'_>,
) -> Vec<BodySlot> {
    std::iter::once(BodySlot::from(feature_id))
        .chain(input.additional_outputs.iter().map(|output| BodySlot {
            feature: feature_id,
            output: output.slot,
        }))
        .collect()
}

fn feature_sketches_for(
    snapshot: &DocumentSnapshot,
    id: FeatureId,
) -> Option<[Option<oblikovati_sketch::DocumentSketchId>; 3]> {
    snapshot
        .work_geometry
        .get(id)
        .ok()
        .and_then(|f| feature_sketch_ids(f.definition()))
}

fn is_wrapped_sketch(snapshot: &DocumentSnapshot, sk: oblikovati_sketch::DocumentSketchId) -> bool {
    snapshot
        .sketches
        .get(sk)
        .is_ok_and(|s| s.is_wrapped_cylinder())
}
