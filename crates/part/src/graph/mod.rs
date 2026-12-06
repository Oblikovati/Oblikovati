// SPDX-License-Identifier: GPL-2.0-only
//! Ordered `PartFeatureGraph` replacing legacy `work_geometry` (`FeatureSequence<WorkGeometryDefinition>`).

pub mod kind;
mod reads;
pub mod recipe;

pub use kind::{BooleanOp, ExtendedFeatureKind, PartFeatureKind, ScalarExpr};
pub use recipe::{
    ChamferRecipe, CircularPatternRecipe, CombineRecipe, DeleteBodyRecipe, DraftRecipe,
    ExtendedFeatureRecipe, ExtrudeRecipe, FilletRecipe, HoleRecipe, LoftRecipe, MirrorRecipe,
    MoveBodyRecipe, PartFeatureNodeRecipe, PartFeatureProgramRecipe, PartFeatureRecipe,
    RectangularPatternRecipe, RevolveRecipe, ShellRecipe, SplitRecipe, SweepRecipe,
    ThickenOffsetRecipe, WorkAxisRecipe, WorkPlaneRecipe, WorkPointRecipe,
};

use oblikovati_foundation::{
    DependencyGraph, DomainError, FeatureId, FeatureReadFootprint, FeatureReadKey, ParameterId,
    SketchId,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketches;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// One ordered authored feature node inside [`PartFeatureGraph`].
#[derive(Clone, Debug, PartialEq)]
pub struct PartFeatureNode {
    id: FeatureId,
    name: String,
    recipe: PartFeatureRecipe,
    suppressed: bool,
    visible: bool,
    construction: bool,
    normal_flipped: bool,
    reads: FeatureReadFootprint,
    owned_scalars: Vec<ParameterId>,
}

impl PartFeatureNode {
    /// Construct a validated authored Part feature node with extracted read dependencies.
    pub fn new(id: FeatureId, name: impl Into<String>, recipe: PartFeatureRecipe) -> Self {
        let reads = reads::recipe_reads(&recipe);
        Self {
            id,
            name: name.into(),
            recipe,
            suppressed: false,
            visible: true,
            construction: false,
            normal_flipped: false,
            reads,
            owned_scalars: Vec::new(),
        }
    }

    pub const fn id(&self) -> FeatureId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn kind(&self) -> PartFeatureKind {
        self.recipe.kind()
    }

    pub fn recipe(&self) -> &PartFeatureRecipe {
        &self.recipe
    }

    pub const fn suppressed(&self) -> bool {
        self.suppressed
    }

    pub const fn visible(&self) -> bool {
        self.visible
    }

    pub const fn construction(&self) -> bool {
        self.construction
    }

    pub const fn normal_flipped(&self) -> bool {
        self.normal_flipped
    }

    pub fn reads(&self) -> &FeatureReadFootprint {
        &self.reads
    }

    pub fn owned_scalars(&self) -> &[ParameterId] {
        &self.owned_scalars
    }

    pub(crate) fn set_recipe(&mut self, recipe: PartFeatureRecipe) {
        self.reads = reads::recipe_reads(&recipe);
        self.recipe = recipe;
    }

    pub(crate) fn set_suppressed(&mut self, suppressed: bool) {
        self.suppressed = suppressed;
    }

    pub(crate) fn set_metadata(&mut self, visible: bool, construction: bool, normal_flipped: bool) {
        self.visible = visible;
        self.construction = construction;
        self.normal_flipped = normal_flipped;
    }

    pub(crate) fn set_owned_scalars(&mut self, scalars: Vec<ParameterId>) {
        self.owned_scalars = scalars;
    }

    pub(crate) fn to_recipe(&self) -> PartFeatureNodeRecipe {
        PartFeatureNodeRecipe {
            id: self.id,
            name: self.name.clone(),
            recipe: self.recipe.clone(),
            suppressed: self.suppressed,
            visible: self.visible,
            construction: self.construction,
            normal_flipped: self.normal_flipped,
            owned_scalars: self.owned_scalars.clone(),
        }
    }

    pub(crate) fn from_recipe(rec: &PartFeatureNodeRecipe) -> Self {
        let mut node = Self::new(rec.id, rec.name.clone(), rec.recipe.clone());
        node.suppressed = rec.suppressed;
        node.visible = rec.visible;
        node.construction = rec.construction;
        node.normal_flipped = rec.normal_flipped;
        node.owned_scalars = rec.owned_scalars.clone();
        node
    }
}

/// Ordered Part feature graph with DAG dependency checking, End-of-Part, and checkpoint digests.
#[derive(Clone, Debug, Default)]
pub struct PartFeatureGraph {
    features: Vec<PartFeatureNode>,
    dependencies: DependencyGraph<FeatureId>,
    end_of_part: Option<usize>,
}

impl PartialEq for PartFeatureGraph {
    fn eq(&self, other: &Self) -> bool {
        self.features == other.features && self.end_of_part == other.end_of_part
    }
}

impl PartFeatureGraph {
    pub fn features(&self) -> &[PartFeatureNode] {
        &self.features
    }

    pub fn len(&self) -> usize {
        self.features.len()
    }

    pub fn is_empty(&self) -> bool {
        self.features.is_empty()
    }

    pub fn end_of_part(&self) -> Option<usize> {
        self.end_of_part
    }

    /// Number of active features up to the clamped End-of-Part marker.
    pub fn effective_len(&self) -> usize {
        self.end_of_part
            .map_or(self.features.len(), |cut| cut.min(self.features.len()))
    }

    /// Slice of features evaluated up to End-of-Part.
    pub fn effective_features(&self) -> &[PartFeatureNode] {
        &self.features[..self.effective_len()]
    }

    pub fn get(&self, id: FeatureId) -> Option<&PartFeatureNode> {
        self.features.iter().find(|f| f.id == id)
    }

    pub fn index_of(&self, id: FeatureId) -> Option<usize> {
        self.features.iter().position(|f| f.id == id)
    }

    /// Append a feature node after validating uniqueness and backward-only feature references.
    pub fn add_feature(&mut self, node: PartFeatureNode) -> Result<usize, DomainError> {
        if self.index_of(node.id).is_some() {
            return Err(validation("PartFeatureGraph", "duplicate FeatureId"));
        }
        validate_forward_refs(&self.features, &node)?;
        let idx = self.features.len();
        self.features.push(node);
        self.rebuild_dependencies()?;
        Ok(idx)
    }

    /// Replace an existing feature's recipe in place and revalidate ordering/DAG invariants.
    pub fn edit_feature(
        &mut self,
        id: FeatureId,
        recipe: PartFeatureRecipe,
    ) -> Result<usize, DomainError> {
        let idx = self
            .index_of(id)
            .ok_or_else(|| not_found(&format!("{id}")))?;
        let mut candidate = self.features[idx].clone();
        candidate.set_recipe(recipe);
        validate_forward_refs(&self.features[..idx], &candidate)?;
        self.features[idx] = candidate;
        self.rebuild_dependencies()?;
        Ok(idx)
    }

    /// Delete an unused Part feature or datum (`delete_feature` replaces legacy `delete_datum`).
    pub fn delete_feature(
        &mut self,
        id: FeatureId,
    ) -> Result<(usize, PartFeatureNode), DomainError> {
        let idx = self
            .index_of(id)
            .ok_or_else(|| not_found(&format!("{id}")))?;
        let dependents = self.direct_dependents(id);
        if !dependents.is_empty() {
            return Err(DomainError::Validation {
                subject: format!("delete_feature({id})"),
                expected: format!("no downstream dependents, found {dependents:?}"),
            });
        }
        let removed = self.features.remove(idx);
        self.rebuild_dependencies()?;
        Ok((idx, removed))
    }

    /// Toggle authored suppression on a feature and return its index.
    pub fn set_suppressed(
        &mut self,
        id: FeatureId,
        suppressed: bool,
    ) -> Result<usize, DomainError> {
        let idx = self
            .index_of(id)
            .ok_or_else(|| not_found(&format!("{id}")))?;
        self.features[idx].set_suppressed(suppressed);
        Ok(idx)
    }

    /// Set or clear the End-of-Part cutoff index.
    pub fn set_end_of_part(&mut self, cutoff: Option<usize>) -> Result<usize, DomainError> {
        if let Some(c) = cutoff
            && c > self.features.len()
        {
            return Err(validation("end_of_part", "cutoff within feature count"));
        }
        let prev = self.effective_len();
        self.end_of_part = cutoff;
        Ok(prev.min(self.effective_len()))
    }

    /// Move a feature to `target_index` if all dependency ordering invariants remain acyclic.
    pub fn reorder_feature(
        &mut self,
        id: FeatureId,
        target_index: usize,
    ) -> Result<usize, DomainError> {
        let from = self
            .index_of(id)
            .ok_or_else(|| not_found(&format!("{id}")))?;
        if target_index >= self.features.len() {
            return Err(validation("reorder_feature", "target_index in range"));
        }
        let mut candidate = self.features.clone();
        let node = candidate.remove(from);
        candidate.insert(target_index, node);
        validate_sequence_order(&candidate)?;
        self.features = candidate;
        self.rebuild_dependencies()?;
        Ok(from.min(target_index))
    }

    /// Direct downstream features that read `id`.
    pub fn direct_dependents(&self, id: FeatureId) -> Vec<FeatureId> {
        self.features
            .iter()
            .filter(|f| f.id != id && feature_reads_feature(f, id))
            .map(|f| f.id)
            .collect()
    }

    /// Earliest feature index whose reads depend on any changed parameter or dirty sketch.
    pub fn earliest_dependent_index(
        &self,
        changed_params: &[ParameterId],
        dirty_sketches: &BTreeSet<SketchId>,
    ) -> Option<usize> {
        self.features
            .iter()
            .position(|node| node_reads_any(node, changed_params, dirty_sketches))
    }

    /// True if any feature in the graph references `sketch_id`.
    pub fn references_sketch(&self, sketch_id: SketchId) -> bool {
        let key = FeatureReadKey::Sketch(sketch_id.raw());
        self.features.iter().any(|f| f.reads.keys().contains(&key))
    }

    /// Deterministic SHA-256 input digest of feature `idx` given resolved parameter and sketch state.
    pub fn feature_input_digest(
        &self,
        idx: usize,
        parameters: &ParameterSheet,
        sketches: &DocumentSketches,
    ) -> [u8; 32] {
        let node = &self.features[idx];
        let mut hasher = Sha256::new();
        hash_node_recipe(&mut hasher, node);
        hash_referenced_inputs(&mut hasher, node, parameters, sketches);
        hasher.finalize().into()
    }

    /// Export canonical [`PartFeatureProgramRecipe`] (replaces `WorkPlaneProgramRecipe`).
    pub fn to_program_recipe(&self) -> PartFeatureProgramRecipe {
        PartFeatureProgramRecipe {
            version: 1,
            features: self
                .features
                .iter()
                .map(PartFeatureNode::to_recipe)
                .collect(),
            end_of_part: self.end_of_part,
        }
    }

    /// Restore a validated [`PartFeatureGraph`] from a [`PartFeatureProgramRecipe`].
    pub fn from_program_recipe(recipe: &PartFeatureProgramRecipe) -> Result<Self, DomainError> {
        let mut graph = Self::default();
        for rec in &recipe.features {
            graph.add_feature(PartFeatureNode::from_recipe(rec))?;
        }
        graph.end_of_part = recipe.end_of_part;
        Ok(graph)
    }

    fn rebuild_dependencies(&mut self) -> Result<(), DomainError> {
        let mut dag = DependencyGraph::default();
        for node in &self.features {
            dag.insert(node.id)
                .map_err(|e| validation("PartFeatureGraph", &e.to_string()))?;
        }
        for node in &self.features {
            let drivers: Vec<FeatureId> = node
                .reads
                .keys()
                .iter()
                .filter_map(|k| match k {
                    FeatureReadKey::Feature(dep) => FeatureId::new(dep.0).ok(),
                    _ => None,
                })
                .collect();
            dag.replace_drivers(node.id, &drivers)
                .map_err(|e| validation("PartFeatureGraph", &e.to_string()))?;
        }
        self.dependencies = dag;
        Ok(())
    }
}

fn feature_reads_feature(node: &PartFeatureNode, id: FeatureId) -> bool {
    node.reads.keys().contains(&FeatureReadKey::Feature(
        oblikovati_foundation::DatumFeatureId(id.raw()),
    ))
}

fn node_reads_any(
    node: &PartFeatureNode,
    params: &[ParameterId],
    sketches: &BTreeSet<SketchId>,
) -> bool {
    node.reads.keys().iter().any(|k| match k {
        FeatureReadKey::Parameter(p) => params.iter().any(|id| id.raw() == *p),
        FeatureReadKey::Sketch(s) => sketches.iter().any(|id| id.raw() == *s),
        FeatureReadKey::Feature(_) => false,
    })
}

fn validate_forward_refs(
    prior: &[PartFeatureNode],
    node: &PartFeatureNode,
) -> Result<(), DomainError> {
    for key in node.reads.keys() {
        if let FeatureReadKey::Feature(dep) = key
            && !prior.iter().any(|f| f.id.raw() == dep.0)
        {
            return Err(DomainError::Validation {
                subject: format!("PartFeatureNode({})", node.id),
                expected: format!("prior feature FeatureId({})", dep.0),
            });
        }
    }
    Ok(())
}

fn validate_sequence_order(nodes: &[PartFeatureNode]) -> Result<(), DomainError> {
    for (idx, node) in nodes.iter().enumerate() {
        validate_forward_refs(&nodes[..idx], node)?;
    }
    Ok(())
}

fn hash_node_recipe(hasher: &mut Sha256, node: &PartFeatureNode) {
    hasher.update(node.id.raw().to_le_bytes());
    hasher.update([u8::from(node.suppressed), u8::from(node.normal_flipped)]);
    if let Ok(json) = serde_json::to_vec(&node.recipe) {
        hasher.update(json);
    }
}

fn hash_referenced_inputs(
    hasher: &mut Sha256,
    node: &PartFeatureNode,
    parameters: &ParameterSheet,
    sketches: &DocumentSketches,
) {
    for key in node.reads.keys() {
        match key {
            FeatureReadKey::Parameter(p) => {
                hasher.update(p.to_le_bytes());
                if let Some(state) = parameters.get(*p)
                    && let Some(oblikovati_parameters::ParameterValue::Numeric(q)) =
                        &state.last_good_value
                {
                    hasher.update(q.value.to_bits().to_le_bytes());
                }
            }
            FeatureReadKey::Sketch(s) => {
                hasher.update(s.to_le_bytes());
                if let Ok(placed) = sketches.get(oblikovati_sketch::DocumentSketchId(*s))
                    && let Ok(json) = serde_json::to_vec(&placed.geometry().recipe())
                {
                    hasher.update(json);
                }
            }
            FeatureReadKey::Feature(f) => hasher.update(f.0.to_le_bytes()),
        }
    }
}

fn not_found(entity: &str) -> DomainError {
    DomainError::Validation {
        subject: entity.into(),
        expected: "existing feature in PartFeatureGraph".into(),
    }
}

fn validation(subject: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
