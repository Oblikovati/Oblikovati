// SPDX-License-Identifier: GPL-2.0-only
//! Resolve an exact body or face name without accepting ambiguous matches.
use super::body_lineage::{BodyLineageIndex, BodySlot};
use crate::feature::surfacing_feature::{is_old_form_name, old_form_cause};
use crate::feature::{
    FeatureId, work_geometry::WorkGeometryError, work_plane::WorkPlaneFaceReference,
};
use crate::kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator, body_queries::hex_key};
use std::collections::BTreeMap;

pub(super) fn resolve_body_slot(
    bodies: &BTreeMap<BodySlot, NamedSolid>,
    lineage: &BodyLineageIndex,
    backend: &PartKernelEvaluator<'_>,
    source: FeatureId,
    key: &[u8],
) -> Result<BodySlot, String> {
    resolve_reference(bodies, lineage, source, key, |body| {
        backend.verify_body_reference(body, key)
    })
    .map(|(id, ())| id)
    .map_err(|cause| cause_of_form(bodies, backend, (source, key), cause))
}

/// A form that got a new shape has other names than before (#4405). The user reads this instead of
/// the bytes of the name.
fn cause_of_form(
    bodies: &BTreeMap<BodySlot, NamedSolid>,
    backend: &PartKernelEvaluator<'_>,
    (source, key): (FeatureId, &[u8]),
    cause: String,
) -> String {
    let body = bodies.get(&source.into());
    let present = body.map(|body| body.body_reference_key(backend.history, backend.document));
    match present {
        Some(Ok(present)) if is_old_form_name(&present, key) => {
            old_form_cause(&format!("{source:?}"), &hex_key(key))
        }
        _ => cause,
    }
}

pub(super) fn resolve_body_face_slot(
    bodies: &BTreeMap<BodySlot, NamedSolid>,
    lineage: &BodyLineageIndex,
    backend: &PartKernelEvaluator<'_>,
    reference: &WorkPlaneFaceReference,
) -> Result<BodySlot, String> {
    resolve_reference(
        bodies,
        lineage,
        reference.source(),
        reference.key(),
        |body| backend.verify_face_reference(body, reference.key()),
    )
    .map(|(slot, ())| slot)
    .map_err(|cause| {
        cause_of_form(
            bodies,
            backend,
            (reference.source(), reference.key()),
            cause,
        )
    })
}

pub(super) fn resolve_body_face(
    bodies: &BTreeMap<BodySlot, NamedSolid>,
    lineage: &BodyLineageIndex,
    backend: &PartKernelEvaluator<'_>,
    reference: &WorkPlaneFaceReference,
) -> Result<crate::sketch::SketchPlane, WorkGeometryError> {
    resolve_reference(
        bodies,
        lineage,
        reference.source(),
        reference.key(),
        |body| backend.resolve_planar_face(body, reference.key()),
    )
    .map(|(_, plane)| plane)
    .map_err(|cause| {
        cause_of_form(
            bodies,
            backend,
            (reference.source(), reference.key()),
            cause,
        )
    })
    .map_err(WorkGeometryError::BodyReference)
}

pub(super) fn resolve_named_entity<Body, Value>(
    bodies: &BTreeMap<BodySlot, Body>,
    lineage: &BodyLineageIndex,
    source: FeatureId,
    key: &[u8],
    resolve: impl Fn(&Body) -> Result<Value, String>,
) -> Result<Value, String> {
    resolve_reference(bodies, lineage, source, key, resolve).map(|(_, value)| value)
}

pub(super) fn resolve_body_frame_origin(
    bodies: &BTreeMap<BodySlot, NamedSolid>,
    lineage: &BodyLineageIndex,
    backend: &PartKernelEvaluator<'_>,
    reference: &crate::document_sketch::SketchFrameTopologyOrigin,
) -> Result<[f64; 3], WorkGeometryError> {
    resolve_reference(
        bodies,
        lineage,
        reference.source(),
        reference.key(),
        |body| backend.resolve_frame_origin(body, reference.key()),
    )
    .map(|(_, point)| point)
    .map_err(WorkGeometryError::BodyReference)
}

impl<Body, Failure> super::PartFeatureEvaluation<Body, Failure> {
    /// Enumerate each live body with its producer and output slot, in Part replay order.
    pub fn ordered_body_slots(&self) -> impl Iterator<Item = ((FeatureId, u32), &Body)> {
        self.health.iter().flat_map(|record| {
            self.bodies
                .range(BodySlot::feature_range(record.feature))
                .map(|(slot, body)| ((slot.feature, slot.output), body))
        })
    }

    /// The live bodies that later features made from the bodies of `feature`.
    /// Example: `let now = evaluation.successors(surface_id).next();`
    pub(crate) fn successors(&self, feature: FeatureId) -> impl Iterator<Item = &Body> {
        let slots = self.body_lineage.candidates(feature);
        let later = slots.filter(move |slot| slot.feature != feature);
        later.filter_map(|slot| self.bodies.get(&slot))
    }

    /// Copy this evaluation with other bodies in the same slots; an assembly machines the copy.
    /// Example: `evaluation.map_bodies(|body| machine(body))?`.
    pub(crate) fn map_bodies(
        &self,
        mut change: impl FnMut(&Body) -> Result<Body, String>,
    ) -> Result<Self, String>
    where
        Self: Clone,
    {
        let mut copy = self.clone();
        for body in copy.bodies.values_mut() {
            *body = change(body)?;
        }
        Ok(copy)
    }

    /// Inspect an exact named reference in the current outputs of a producer.
    /// Example: `evaluation.inspect_body_reference(feature, key, |body| verify(body, key))?`.
    pub fn inspect_body_reference<Value>(
        &self,
        feature: FeatureId,
        key: &[u8],
        inspect: impl Fn(&Body) -> Result<Value, String>,
    ) -> Result<Value, String> {
        resolve_reference(&self.bodies, &self.body_lineage, feature, key, inspect)
            .map(|(_, value)| value)
    }
}

impl super::PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn resolve_slot(
        &self,
        backend: &PartKernelEvaluator<'_>,
        source: FeatureId,
        key: &[u8],
    ) -> Result<BodySlot, super::PartFeatureFailure<EvaluationFailure>> {
        resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
            .map_err(super::PartFeatureFailure::BodyReference)
    }

    pub(super) fn require_body(
        &self,
        slot: BodySlot,
        label: &str,
    ) -> Result<&NamedSolid, super::PartFeatureFailure<EvaluationFailure>> {
        self.bodies.get(&slot).ok_or_else(|| {
            super::PartFeatureFailure::BodyReference(format!(
                "{label} {slot:?}: expected an active body"
            ))
        })
    }

    pub(super) fn require_opt_body(
        &self,
        slot: Option<BodySlot>,
        label: &str,
    ) -> Result<Option<&NamedSolid>, super::PartFeatureFailure<EvaluationFailure>> {
        slot.map(|s| self.require_body(s, label)).transpose()
    }

    pub(super) fn load_bodies(
        &self,
        slots: &[BodySlot],
        label: &str,
    ) -> Result<Vec<&NamedSolid>, super::PartFeatureFailure<EvaluationFailure>> {
        slots.iter().map(|&s| self.require_body(s, label)).collect()
    }

    pub(super) fn retire_slots(&mut self, slots: impl IntoIterator<Item = BodySlot>) {
        for slot in slots {
            self.bodies.remove(&slot);
            self.body_lineage.retire(slot);
        }
    }

    pub(super) fn verify_and_commit_replaced(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        slot: BodySlot,
        feature: FeatureId,
        key: &[u8],
        body: NamedSolid,
    ) -> Result<(), super::PartFeatureFailure<EvaluationFailure>> {
        backend
            .verify_body_reference(&body, key)
            .map_err(super::PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(slot, feature, body)
    }

    pub(super) fn resolve_distinct_slots<'a>(
        &self,
        backend: &PartKernelEvaluator<'_>,
        pairs: impl IntoIterator<Item = (FeatureId, &'a [u8])>,
        seen: &mut std::collections::BTreeSet<BodySlot>,
        label: &str,
    ) -> Result<Vec<BodySlot>, super::PartFeatureFailure<EvaluationFailure>> {
        let mut slots = Vec::new();
        for (source, key) in pairs {
            let slot = self.resolve_slot(backend, source, key)?;
            if !seen.insert(slot) {
                return Err(super::PartFeatureFailure::BodyReference(format!(
                    "{label} {slot:?}: expected distinct bodies"
                )));
            }
            slots.push(slot);
        }
        Ok(slots)
    }
}

impl<Body, Failure> super::PartFeatureEvaluation<Body, Failure> {
    pub(super) fn commit_replaced_body(
        &mut self,
        slot: BodySlot,
        feature: FeatureId,
        result: Body,
    ) -> Result<(), super::PartFeatureFailure<Failure>> {
        self.body_lineage
            .replace(slot, feature)
            .map_err(super::PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&slot);
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}

impl super::PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn replace_resolved_body(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        body_source: FeatureId,
        body_key: &[u8],
        label: &str,
        evaluate: impl FnOnce(
            &mut PartKernelEvaluator<'_>,
            &NamedSolid,
        )
            -> Result<NamedSolid, super::PartFeatureFailure<EvaluationFailure>>,
    ) -> Result<(), super::PartFeatureFailure<EvaluationFailure>> {
        let slot = self.resolve_slot(backend, body_source, body_key)?;
        let before = self.require_body(slot, &format!("{label}body slot"))?;
        let result = evaluate(backend, before)?;
        self.verify_and_commit_replaced(backend, slot, feature, body_key, result)
    }
}

fn resolve_reference<Body, Value>(
    bodies: &BTreeMap<BodySlot, Body>,
    lineage: &BodyLineageIndex,
    source: FeatureId,
    key: &[u8],
    resolve: impl Fn(&Body) -> Result<Value, String>,
) -> Result<(BodySlot, Value), String> {
    let candidates: Vec<_> = lineage.candidates(source).collect();
    if let [slot] = candidates.as_slice() {
        return resolve_single_candidate(bodies, source, key, *slot, &resolve);
    }
    if !lineage.has_grouped_outputs(source) || candidates.is_empty() {
        return Err(format!(
            "reference {key:?}, source {source:?}, candidates {candidates:?}: expected one available unconsumed body"
        ));
    }
    resolve_grouped_candidates(bodies, source, key, candidates, &resolve)
}

fn resolve_single_candidate<Body, Value>(
    bodies: &BTreeMap<BodySlot, Body>,
    source: FeatureId,
    key: &[u8],
    slot: BodySlot,
    resolve: &impl Fn(&Body) -> Result<Value, String>,
) -> Result<(BodySlot, Value), String> {
    let body = bodies.get(&slot).ok_or_else(|| {
        format!("reference {key:?}, source {source:?}, missing body {slot:?}: expected one available unconsumed body")
    })?;
    resolve(body)
        .map(|value| (slot, value))
        .map_err(|cause| format!("reference {key:?}, source {source:?}, body {slot:?}: {cause}"))
}

fn resolve_grouped_candidates<Body, Value>(
    bodies: &BTreeMap<BodySlot, Body>,
    source: FeatureId,
    key: &[u8],
    candidates: Vec<BodySlot>,
    resolve: &impl Fn(&Body) -> Result<Value, String>,
) -> Result<(BodySlot, Value), String> {
    let (mut matched, mut declined) = (None, Vec::new());
    for slot in candidates {
        let body = require_grouped_body(bodies, source, key, slot)?;
        match resolve(body) {
            Ok(v) if matched.is_none() => matched = Some((slot, v)),
            Ok(_) => return Err(duplicate_grouped_err(key, source)),
            Err(cause) => declined.push((slot, cause)),
        }
    }
    matched.ok_or_else(|| format!("reference {key:?}, source {source:?}, declines {declined:?}: expected a name in a current output"))
}

fn duplicate_grouped_err(key: &[u8], source: FeatureId) -> String {
    format!(
        "reference {key:?}, source {source:?}: expected a name belonging to only one current output"
    )
}

fn require_grouped_body<'a, Body>(
    bodies: &'a BTreeMap<BodySlot, Body>,
    source: FeatureId,
    key: &[u8],
    slot: BodySlot,
) -> Result<&'a Body, String> {
    bodies.get(&slot).ok_or_else(|| {
        format!(
            "reference {key:?}, source {source:?}, missing body {slot:?}: expected a current output"
        )
    })
}

#[cfg(test)]
#[path = "body_resolution_tests.rs"]
mod tests;
