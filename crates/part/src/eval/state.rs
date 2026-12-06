// SPDX-License-Identifier: GPL-2.0-only
//! Generation-tagged `EvaluatedPart`, per-feature health/defects, and zero-recompute consumers.

use crate::kernel::{
    analytic_body::{AnalyticBodyProperties, integrate_system},
    datums::EvaluatedDatum,
    hlr::{PartHlrProjection, project_solids_hlr},
    provenance::{BodyTessellation, CheckedSolid, ReferenceEntry},
};
use oblikovati_foundation::{BodyKey, Defect, DomainError, FeatureId, ReferenceKey};
use std::collections::{BTreeMap, BTreeSet};

/// Per-feature evaluation health tracked in [`EvaluatedPart`].
#[derive(Clone, Debug, PartialEq)]
pub enum FeatureHealth {
    Healthy,
    Suppressed,
    Quarantined(FeatureId),
    Failed(Defect),
}

/// Replay and cache counters reported on every [`EvaluatedPart`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EvaluationStats {
    pub evaluated_features: usize,
    pub reused_prefix_features: usize,
    pub cache_hit: bool,
    pub total_service_evaluations: u64,
}

/// Immutable body summary exposed to Assembly consumers without triggering Part re-evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct AssemblyBodySummary {
    pub generation: u64,
    pub producer: FeatureId,
    pub body_key: BodyKey,
    pub properties: AnalyticBodyProperties,
    pub bounding_box: [[f64; 3]; 2],
    pub face_count: usize,
    pub edge_count: usize,
}

/// Internal checkpoint state retained after each feature boundary.
#[derive(Clone, Default)]
pub(super) struct ReplayState {
    pub(super) bodies: BTreeMap<FeatureId, CheckedSolid>,
    pub(super) datums: BTreeMap<FeatureId, EvaluatedDatum>,
    pub(super) health: BTreeMap<FeatureId, FeatureHealth>,
    pub(super) failed_features: BTreeSet<FeatureId>,
}

/// Generation-tagged immutable Part evaluation output for zero-recompute consumption by
/// Preview, Viewport, Drawing HLR, Assembly, and Wire Queries.
#[derive(Clone)]
pub struct EvaluatedPart {
    generation: u64,
    bodies: BTreeMap<FeatureId, CheckedSolid>,
    datums: BTreeMap<FeatureId, EvaluatedDatum>,
    references: BTreeMap<ReferenceKey, ReferenceEntry>,
    analytic_properties: Option<AnalyticBodyProperties>,
    health: BTreeMap<FeatureId, FeatureHealth>,
    stats: EvaluationStats,
}

impl EvaluatedPart {
    pub(super) fn from_state(
        generation: u64,
        state: &ReplayState,
        stats: EvaluationStats,
    ) -> Result<Self, DomainError> {
        let mut references = BTreeMap::new();
        for body in state.bodies.values() {
            for (k, v) in body.references() {
                references.insert(k.clone(), v.clone());
            }
        }
        let analytic_properties = integrate_system(state.bodies.values().map(CheckedSolid::shape))
            .map_err(|e| DomainError::Validation {
                subject: "AnalyticPartProperties".into(),
                expected: e,
            })?;
        Ok(Self {
            generation,
            bodies: state.bodies.clone(),
            datums: state.datums.clone(),
            references,
            analytic_properties,
            health: state.health.clone(),
            stats,
        })
    }

    pub(super) fn with_stats(&self, stats: EvaluationStats) -> Self {
        let mut next = self.clone();
        next.stats = stats;
        next
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub const fn stats(&self) -> EvaluationStats {
        self.stats
    }

    pub fn body(&self, producer: FeatureId) -> Option<&CheckedSolid> {
        self.bodies.get(&producer)
    }

    pub fn bodies(&self) -> &BTreeMap<FeatureId, CheckedSolid> {
        &self.bodies
    }

    pub fn body_count(&self) -> usize {
        self.bodies.len()
    }

    pub fn datum(&self, id: FeatureId) -> Option<&EvaluatedDatum> {
        self.datums.get(&id)
    }

    pub fn datums(&self) -> &BTreeMap<FeatureId, EvaluatedDatum> {
        &self.datums
    }

    pub fn health(&self) -> &BTreeMap<FeatureId, FeatureHealth> {
        &self.health
    }

    pub fn feature_health(&self, id: FeatureId) -> Option<&FeatureHealth> {
        self.health.get(&id)
    }

    pub fn analytic_properties(&self) -> Option<&AnalyticBodyProperties> {
        self.analytic_properties.as_ref()
    }

    pub fn references(&self) -> &BTreeMap<ReferenceKey, ReferenceEntry> {
        &self.references
    }

    pub fn resolve_reference(&self, key: &ReferenceKey) -> Option<&ReferenceEntry> {
        self.references.get(key)
    }

    /// Zero-recompute Viewport tessellation over one cached solid body.
    pub fn tessellate_body(
        &self,
        producer: FeatureId,
        deflection: Option<f64>,
    ) -> Result<BodyTessellation, DomainError> {
        let body = self
            .bodies
            .get(&producer)
            .ok_or_else(|| DomainError::Validation {
                subject: format!("{producer}"),
                expected: "evaluated solid body for tessellation".into(),
            })?;
        body.tessellate(deflection)
    }

    /// Zero-recompute analytic face pick over one cached solid body.
    pub fn pick_face(&self, producer: FeatureId, probe: [f64; 3]) -> Option<ReferenceKey> {
        self.bodies.get(&producer)?.pick_face(probe)
    }

    /// Zero-recompute analytic edge pick over one cached solid body.
    pub fn pick_edge(&self, producer: FeatureId, probe: [f64; 3]) -> Option<ReferenceKey> {
        self.bodies.get(&producer)?.pick_edge(probe)
    }

    /// Zero-recompute Drawing HLR projection directly over cached Martensite B-Rep shapes.
    pub fn project_hlr(
        &self,
        view_direction: [f64; 3],
        up_hint: [f64; 3],
    ) -> Result<PartHlrProjection, DomainError> {
        let solids: Vec<&CheckedSolid> = self.bodies.values().collect();
        project_solids_hlr(self.generation, &solids, view_direction, up_hint)
    }

    /// Zero-recompute generation-tagged body snapshots for Assembly consumers.
    pub fn assembly_body_summaries(&self) -> Vec<AssemblyBodySummary> {
        self.bodies
            .iter()
            .map(|(&producer, body)| AssemblyBodySummary {
                generation: self.generation,
                producer,
                body_key: body.body_key().clone(),
                properties: body.properties().clone(),
                bounding_box: body.bounding_box(),
                face_count: body.face_keys().len(),
                edge_count: body.edge_keys().len(),
            })
            .collect()
    }
}
