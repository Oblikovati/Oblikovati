// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `PartDocument` Aggregate Root, `ModelStateMembers`, `PartDesignViews`,
//! and single checkpointed `PartEvaluationService` over Martensite (ADR-0046, ADR-0047).

use crate::{
    graph::{PartFeatureGraph, PartFeaturePayload},
    martensite_ops::apply_feature_step,
    martensite_primitives::EvaluatedBody,
};
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    BodyKey, Defect, Document, DocumentBase, DocumentId, DocumentKind, DomainError, FeatureId,
    ParameterId, RawPackageSections,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketches;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    hash::{Hash, Hasher},
    sync::Arc,
};

/// Model State member table tracking active member overrides (ADR-0038).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelStateMembers {
    active_member: String,
    members: BTreeMap<String, BTreeSet<FeatureId>>,
    revision: u64,
}

impl Default for ModelStateMembers {
    fn default() -> Self {
        let mut members = BTreeMap::new();
        members.insert("Primary".into(), BTreeSet::new());
        Self {
            active_member: "Primary".into(),
            members,
            revision: 0,
        }
    }
}

impl ModelStateMembers {
    pub fn active_member(&self) -> &str {
        &self.active_member
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn add_member(&mut self, name: impl Into<String>) -> Result<(), DomainError> {
        let name = name.into();
        if self.members.contains_key(&name) {
            return Err(DomainError::Duplicate {
                kind: "ModelStateMember",
                key: name,
            });
        }
        self.members.insert(name, BTreeSet::new());
        Ok(())
    }

    pub fn activate(&mut self, name: &str) -> Result<(), DomainError> {
        if !self.members.contains_key(name) {
            return Err(DomainError::NotFound {
                kind: "ModelStateMember",
                key: name.to_owned(),
            });
        }
        self.active_member = name.to_owned();
        self.revision = self.revision.saturating_add(1);
        Ok(())
    }

    pub(crate) fn on_parameters_changed(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }
}

/// Part Design View representations storing hidden body and collection visibility overrides.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PartDesignViews {
    active_view: String,
    hidden_bodies: BTreeMap<String, BTreeSet<BodyKey>>,
    hidden_collections: BTreeMap<String, BTreeSet<String>>,
}

impl PartDesignViews {
    pub fn new() -> Self {
        Self {
            active_view: "Primary".into(),
            hidden_bodies: BTreeMap::new(),
            hidden_collections: BTreeMap::new(),
        }
    }

    pub fn active_view(&self) -> &str {
        &self.active_view
    }

    pub fn set_body_hidden(&mut self, body: BodyKey, hidden: bool) {
        let entry = self
            .hidden_bodies
            .entry(self.active_view.clone())
            .or_default();
        if hidden {
            entry.insert(body);
        } else {
            entry.remove(&body);
        }
    }

    pub fn set_collection_hidden(&mut self, collection_id: String, hidden: bool) {
        let entry = self
            .hidden_collections
            .entry(self.active_view.clone())
            .or_default();
        if hidden {
            entry.insert(collection_id);
        } else {
            entry.remove(&collection_id);
        }
    }
}

/// Encapsulated `PartDocument` Aggregate Root with ZERO `pub` mutable fields (T06 #4269).
#[derive(Clone, Debug, PartialEq)]
pub struct PartDocument {
    base: DocumentBase,
    parameters: ParameterSheet,
    sketches: DocumentSketches,
    features: PartFeatureGraph,
    assets: DocumentAssets,
    model_states: ModelStateMembers,
    design_views: PartDesignViews,
    body_names: BTreeMap<BodyKey, String>,
}

impl PartDocument {
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self {
            base: DocumentBase::new(id, display_name),
            parameters: ParameterSheet::new(),
            sketches: DocumentSketches::new(),
            features: PartFeatureGraph::new(),
            assets: DocumentAssets::default(),
            model_states: ModelStateMembers::default(),
            design_views: PartDesignViews::new(),
            body_names: BTreeMap::new(),
        }
    }

    pub fn parameters(&self) -> &ParameterSheet {
        &self.parameters
    }

    pub fn parameters_mut(&mut self) -> &mut ParameterSheet {
        self.base.mark_dirty();
        &mut self.parameters
    }

    pub fn sketches(&self) -> &DocumentSketches {
        &self.sketches
    }

    pub fn sketches_mut(&mut self) -> &mut DocumentSketches {
        self.base.mark_dirty();
        &mut self.sketches
    }

    pub fn features(&self) -> &PartFeatureGraph {
        &self.features
    }

    pub fn features_mut(&mut self) -> &mut PartFeatureGraph {
        self.base.mark_dirty();
        &mut self.features
    }

    pub fn assets(&self) -> &DocumentAssets {
        &self.assets
    }

    pub fn assets_mut(&mut self) -> &mut DocumentAssets {
        self.base.mark_dirty();
        &mut self.assets
    }

    pub fn model_states(&self) -> &ModelStateMembers {
        &self.model_states
    }

    pub fn model_states_mut(&mut self) -> &mut ModelStateMembers {
        self.base.mark_dirty();
        &mut self.model_states
    }

    pub fn design_views(&self) -> &PartDesignViews {
        &self.design_views
    }

    pub fn design_views_mut(&mut self) -> &mut PartDesignViews {
        self.base.mark_dirty();
        &mut self.design_views
    }

    pub fn rename_body(&mut self, key: BodyKey, name: impl Into<String>) {
        self.body_names.insert(key, name.into());
        self.base.mark_dirty();
    }

    pub fn body_name(&self, key: &BodyKey) -> Option<&str> {
        self.body_names.get(key).map(String::as_str)
    }

    /// Update a parameter expression and atomically enforce ModelStates + Sketch + Feature invalidation.
    pub fn update_parameter_expression(
        &mut self,
        name: &str,
        expression: impl Into<String>,
    ) -> Result<Vec<ParameterId>, DomainError> {
        let changed = self.parameters.set_expression(name, expression)?;
        self.on_parameters_changed(&changed)?;
        Ok(changed)
    }

    pub fn add_feature(
        &mut self,
        name: Option<String>,
        payload: PartFeaturePayload,
        parameter_reads: BTreeSet<ParameterId>,
    ) -> Result<FeatureId, DomainError> {
        self.base.mark_dirty();
        self.features.add_feature(name, payload, parameter_reads)
    }
}

#[derive(Serialize, Deserialize)]
struct PartSectionCodec {
    features: PartFeatureGraph,
    #[serde(default)]
    model_states: ModelStateMembers,
    #[serde(default)]
    design_views: PartDesignViews,
    #[serde(default)]
    body_names: BTreeMap<BodyKey, String>,
}

impl Document for PartDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Part
    }

    fn base(&self) -> &DocumentBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }

    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError> {
        self.model_states.on_parameters_changed();
        let _ = self.sketches.invalidate_for_parameters(changed);
        let _ = self.features.invalidate_for_parameters(changed);
        self.base.mark_dirty();
        Ok(())
    }

    fn encode_package(&self) -> Result<RawPackageSections, DomainError> {
        let mut raw = RawPackageSections::new(3, DocumentKind::Part, self.base.display_name());
        self.parameters.encode_section(&mut raw)?;
        self.sketches.encode_section(&mut raw)?;
        self.assets.encode_section(&mut raw)?;
        let part_yaml = serde_yaml_ng::to_string(&PartSectionCodec {
            features: self.features.clone(),
            model_states: self.model_states.clone(),
            design_views: self.design_views.clone(),
            body_names: self.body_names.clone(),
        })
        .map_err(|e| DomainError::codec("partFeatures", format!("YAML encode failed: {e}")))?;
        raw.sections.insert("partFeatures".into(), part_yaml);
        Ok(raw)
    }

    fn decode_package(id: DocumentId, raw: &RawPackageSections) -> Result<Self, DomainError> {
        let parameters = ParameterSheet::decode_section(raw)?;
        let sketches = DocumentSketches::decode_section(raw)?;
        let assets = DocumentAssets::decode_section(raw)?;
        // Accept both canonical `partFeatures` and legacy `.opd` `workGeometry` YAML keys!
        let part_yaml = raw
            .sections
            .get("partFeatures")
            .or_else(|| raw.sections.get("workGeometry"));
        let codec = match part_yaml {
            Some(yaml) => serde_yaml_ng::from_str::<PartSectionCodec>(yaml).map_err(|e| {
                DomainError::codec("partFeatures", format!("YAML decode failed: {e}"))
            })?,
            None => PartSectionCodec {
                features: PartFeatureGraph::new(),
                model_states: ModelStateMembers::default(),
                design_views: PartDesignViews::new(),
                body_names: BTreeMap::new(),
            },
        };
        Ok(Self {
            base: DocumentBase::new(id, raw.display_name.clone()),
            parameters,
            sketches,
            features: codec.features,
            assets,
            model_states: codec.model_states,
            design_views: codec.design_views,
            body_names: codec.body_names,
        })
    }
}

/// Per-feature evaluation health status.
#[derive(Clone, Debug, PartialEq)]
pub enum FeatureHealth {
    Healthy,
    Suppressed,
    Failed(Defect),
}

/// Generation-stamped immutable evaluation snapshot consumed zero-recompute by
/// Viewport, Preview, Drawing HLR, Assembly, and Wire Queries.
#[derive(Clone, Debug)]
pub struct EvaluatedPart {
    pub generation: u64,
    pub bodies: BTreeMap<BodyKey, EvaluatedBody>,
    pub health: BTreeMap<FeatureId, FeatureHealth>,
    pub features_replayed_this_pass: usize,
}

impl EvaluatedPart {
    pub fn total_volume_cm3(&self) -> f64 {
        self.bodies
            .values()
            .map(|b| b.mass_properties.volume_cm3)
            .sum()
    }

    pub fn is_healthy(&self) -> bool {
        self.health
            .values()
            .all(|h| !matches!(h, FeatureHealth::Failed(_)))
    }
}

#[derive(Clone)]
struct FeatureCheckpoint {
    input_digest: u64,
    bodies: BTreeMap<BodyKey, EvaluatedBody>,
    health: FeatureHealth,
}

/// Single checkpointed Part evaluation service over Martensite Shared Kernel (ADR-0046).
/// Replays strictly from the earliest dirty feature whose checkpoint digest changed.
#[derive(Default)]
pub struct PartEvaluationService {
    checkpoints: Vec<(FeatureId, FeatureCheckpoint)>,
    last_snapshot: Option<Arc<EvaluatedPart>>,
    total_feature_executions: usize,
}

impl PartEvaluationService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn total_feature_executions(&self) -> usize {
        self.total_feature_executions
    }

    pub fn last_snapshot(&self) -> Option<Arc<EvaluatedPart>> {
        self.last_snapshot.clone()
    }

    /// Evaluate `part`, reusing every clean prefix checkpoint and returning an immutable `Arc<EvaluatedPart>`.
    pub fn evaluate(&mut self, part: &mut PartDocument) -> Arc<EvaluatedPart> {
        let ordered = part.features().ordered();
        let mut prefix_len = 0usize;
        let mut rolling_hash = hash_sketches(part.sketches());
        let mut prefix_digests = Vec::with_capacity(ordered.len());

        for feat in &ordered {
            rolling_hash = hash_step(rolling_hash, feat);
            prefix_digests.push(rolling_hash);
        }
        while prefix_len < ordered.len() && prefix_len < self.checkpoints.len() {
            let (cp_id, cp) = &self.checkpoints[prefix_len];
            if *cp_id == ordered[prefix_len].id && cp.input_digest == prefix_digests[prefix_len] {
                prefix_len += 1;
            } else {
                break;
            }
        }
        if let Some(dirty) = part.features().earliest_dirty_index() {
            prefix_len = prefix_len.min(dirty);
        }

        self.checkpoints.truncate(prefix_len);
        let mut bodies = if prefix_len > 0 {
            self.checkpoints[prefix_len - 1].1.bodies.clone()
        } else {
            BTreeMap::new()
        };
        let mut health = BTreeMap::new();
        for (id, cp) in &self.checkpoints {
            health.insert(*id, cp.health.clone());
        }

        let mut replayed = 0usize;
        for (idx, feat) in ordered.iter().enumerate().skip(prefix_len) {
            let status = if feat.suppressed {
                FeatureHealth::Suppressed
            } else {
                replayed += 1;
                self.total_feature_executions += 1;
                match apply_feature_step(feat, part.sketches(), &mut bodies) {
                    Ok(()) => FeatureHealth::Healthy,
                    Err(err) => FeatureHealth::Failed(Defect::new(
                        feat.name.clone(),
                        format!("{:?}", feat.kind()),
                        err.to_string(),
                    )),
                }
            };
            health.insert(feat.id, status.clone());
            self.checkpoints.push((
                feat.id,
                FeatureCheckpoint {
                    input_digest: prefix_digests[idx],
                    bodies: bodies.clone(),
                    health: status,
                },
            ));
        }

        part.features_mut().clear_dirty();
        let snapshot = Arc::new(EvaluatedPart {
            generation: part.base().generation(),
            bodies,
            health,
            features_replayed_this_pass: replayed,
        });
        self.last_snapshot = Some(Arc::clone(&snapshot));
        snapshot
    }
}

fn hash_sketches(sketches: &DocumentSketches) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let encoded = serde_json::to_string(sketches).unwrap_or_default();
    encoded.hash(&mut hasher);
    hasher.finish()
}

fn hash_step(prev: u64, feat: &crate::graph::PartFeatureRecipe) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    prev.hash(&mut hasher);
    feat.id.hash(&mut hasher);
    feat.suppressed.hash(&mut hasher);
    let payload = serde_json::to_string(&feat.payload).unwrap_or_default();
    payload.hash(&mut hasher);
    hasher.finish()
}
