// SPDX-License-Identifier: GPL-2.0-only
//! Cross-document dependency graph and generation-stamped evaluation snapshot cache.

use oblikovati_assembly::{
    AssemblyDocument, AssemblyEvaluationService, ComponentSnapshotRegistry, EvaluatedAssembly,
    SavedAssemblyView,
};
use oblikovati_drawing::ProjectedDrawingView;
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::Arc,
};

/// Directed reference from an upstream source document to a downstream consumer document.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DependencyEdge {
    pub source: DocumentId,
    pub consumer: DocumentId,
    pub reference: String,
}

/// Summary of downstream documents refreshed after an upstream commit, undo, or redo.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DownstreamRefreshReport {
    pub source: Option<DocumentId>,
    pub source_generation: u64,
    pub refreshed_assemblies: Vec<DocumentId>,
    pub refreshed_drawings: Vec<DocumentId>,
}

impl DownstreamRefreshReport {
    /// Return the deduplicated list of assembly and drawing document IDs refreshed by this update.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let part = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let (_, report) = ws.edit_part(part, "Edit", |_| Ok(())).unwrap();
    /// assert!(report.affected_documents().is_empty());
    /// ```
    pub fn affected_documents(&self) -> Vec<DocumentId> {
        let mut all = self.refreshed_assemblies.clone();
        for id in &self.refreshed_drawings {
            if !all.contains(id) {
                all.push(*id);
            }
        }
        all
    }
}

/// Cross-document dependency graph + immutable generation-stamped evaluation snapshot cache.
pub struct WorkspaceDependencies {
    edges: BTreeSet<DependencyEdge>,
    part_services: BTreeMap<DocumentId, PartEvaluationService>,
    assembly_services: BTreeMap<DocumentId, AssemblyEvaluationService>,
    part_snapshots: BTreeMap<DocumentId, Arc<EvaluatedPart>>,
    assembly_snapshots: BTreeMap<DocumentId, Arc<EvaluatedAssembly>>,
    drawing_views: BTreeMap<DocumentId, Vec<ProjectedDrawingView>>,
    drawing_source_generations: BTreeMap<DocumentId, u64>,
}

impl Default for WorkspaceDependencies {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceDependencies {
    /// Create an empty cross-document dependency graph and evaluation snapshot cache.
    pub fn new() -> Self {
        Self {
            edges: BTreeSet::new(),
            part_services: BTreeMap::new(),
            assembly_services: BTreeMap::new(),
            part_snapshots: BTreeMap::new(),
            assembly_snapshots: BTreeMap::new(),
            drawing_views: BTreeMap::new(),
            drawing_source_generations: BTreeMap::new(),
        }
    }

    /// Record a directed dependency edge `source -> consumer` keyed by `reference`.
    pub fn link(&mut self, source: DocumentId, consumer: DocumentId, reference: impl Into<String>) {
        if source == consumer {
            return;
        }
        self.edges.insert(DependencyEdge {
            source,
            consumer,
            reference: reference.into(),
        });
    }

    /// Remove all edges and cached evaluation artifacts involving `id`.
    pub fn remove_document(&mut self, id: DocumentId) {
        self.edges.retain(|e| e.source != id && e.consumer != id);
        self.part_services.remove(&id);
        self.assembly_services.remove(&id);
        self.part_snapshots.remove(&id);
        self.assembly_snapshots.remove(&id);
        self.drawing_views.remove(&id);
        self.drawing_source_generations.remove(&id);
    }

    /// Remove all outgoing consumer dependency edges for `consumer` prior to live re-linking.
    pub fn clear_consumer_edges(&mut self, consumer: DocumentId) {
        self.edges.retain(|e| e.consumer != consumer);
    }

    /// List all registered cross-document dependency edges.
    pub fn edges(&self) -> Vec<DependencyEdge> {
        self.edges.iter().cloned().collect()
    }

    /// Return the document that `consumer` loads for `reference`, if it is linked.
    pub fn source_of(&self, consumer: DocumentId, reference: &str) -> Option<DocumentId> {
        let mut edges = self.edges.iter();
        edges
            .find(|edge| edge.consumer == consumer && edge.reference == reference)
            .map(|edge| edge.source)
    }

    /// Return all direct and transitive consumers of `source` in breadth-first topological order.
    pub fn transitive_consumers(&self, source: DocumentId) -> Vec<DocumentId> {
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::from([source]);
        let mut ordered = Vec::new();
        while let Some(current) = queue.pop_front() {
            enqueue_direct_consumers(&self.edges, current, &mut visited, &mut ordered, &mut queue);
        }
        ordered
    }

    /// Return the direct upstream source linked to `consumer`, if any.
    pub fn primary_source_of(&self, consumer: DocumentId) -> Option<DocumentId> {
        self.edges
            .iter()
            .find(|e| e.consumer == consumer)
            .map(|e| e.source)
    }

    /// Borrow the latest immutable evaluated Part snapshot for `id`.
    pub fn part_snapshot(&self, id: DocumentId) -> Option<&Arc<EvaluatedPart>> {
        self.part_snapshots.get(&id)
    }

    /// Borrow the latest immutable evaluated Assembly snapshot for `id`.
    pub fn assembly_snapshot(&self, id: DocumentId) -> Option<&Arc<EvaluatedAssembly>> {
        self.assembly_snapshots.get(&id)
    }

    /// Borrow the latest projected Drawing views for `id`.
    pub fn drawing_views(&self, id: DocumentId) -> Option<&[ProjectedDrawingView]> {
        self.drawing_views.get(&id).map(Vec::as_slice)
    }

    /// Return the upstream source generation stamped when `drawing_id` was last projected.
    pub fn drawing_source_generation(&self, drawing_id: DocumentId) -> Option<u64> {
        self.drawing_source_generations.get(&drawing_id).copied()
    }

    /// Borrow or lazily create the per-document [`PartEvaluationService`].
    pub fn part_service_mut(&mut self, id: DocumentId) -> &mut PartEvaluationService {
        self.part_services.entry(id).or_default()
    }

    /// Evaluate `doc` and cache its immutable `Arc<EvaluatedPart>` snapshot.
    #[allow(clippy::arc_with_non_send_sync)]
    pub fn evaluate_part(
        &mut self,
        id: DocumentId,
        doc: &mut PartDocument,
    ) -> Result<Arc<EvaluatedPart>, DomainError> {
        let evaluated = self.part_service_mut(id).evaluate(doc)?;
        let snapshot = Arc::new(evaluated);
        self.part_snapshots.insert(id, Arc::clone(&snapshot));
        Ok(snapshot)
    }

    /// Evaluate `assembly` against currently cached upstream Part and sub-assembly snapshots.
    pub fn evaluate_assembly(
        &mut self,
        id: DocumentId,
        doc: &AssemblyDocument,
    ) -> Result<Arc<EvaluatedAssembly>, DomainError> {
        let registry = self.build_component_registry(id);
        let service = self.assembly_services.entry(id).or_default();
        let evaluated = service.evaluate_full(doc, &registry)?;
        self.assembly_snapshots.insert(id, Arc::clone(&evaluated));
        Ok(evaluated)
    }

    /// Evaluate a changed copy of the document `id`. The kept snapshot stays the one of the document.
    pub(crate) fn evaluate_assembly_copy(
        &mut self,
        id: DocumentId,
        copy: &AssemblyDocument,
    ) -> Result<Arc<EvaluatedAssembly>, DomainError> {
        let registry = self.build_component_registry(id);
        let service = self.assembly_services.entry(id).or_default();
        service.evaluate_full(copy, &registry)
    }

    /// Evaluate `doc` in Express mode from a validated [`SavedAssemblyView`] without loading children.
    pub fn evaluate_assembly_express(
        &mut self,
        id: DocumentId,
        doc: &AssemblyDocument,
        view: &SavedAssemblyView,
    ) -> Result<Arc<EvaluatedAssembly>, DomainError> {
        let service = self.assembly_services.entry(id).or_default();
        let evaluated = service.evaluate_express(doc, view)?;
        self.assembly_snapshots.insert(id, Arc::clone(&evaluated));
        Ok(evaluated)
    }

    /// Upgrade an Express assembly to Full live B-Rep evaluation over cached component snapshots.
    pub fn load_full_assembly(
        &mut self,
        id: DocumentId,
        doc: &AssemblyDocument,
    ) -> Result<Arc<EvaluatedAssembly>, DomainError> {
        let registry = self.build_component_registry(id);
        let service = self.assembly_services.entry(id).or_default();
        let evaluated = service.load_full(doc, &registry)?;
        self.assembly_snapshots.insert(id, Arc::clone(&evaluated));
        Ok(evaluated)
    }

    /// Keep the views of a drawing for its readers, with the version of its own model.
    pub(crate) fn keep_drawing_views(
        &mut self,
        drawing: DocumentId,
        views: Vec<ProjectedDrawingView>,
        source_generation: u64,
    ) {
        self.drawing_views.insert(drawing, views);
        self.drawing_source_generations
            .insert(drawing, source_generation);
    }

    pub(crate) fn build_component_registry(
        &self,
        consumer: DocumentId,
    ) -> ComponentSnapshotRegistry {
        let mut registry = ComponentSnapshotRegistry::new();
        for edge in self.edges.iter().filter(|e| e.consumer == consumer) {
            self.insert_component_snapshot(&mut registry, edge);
        }
        registry
    }

    fn insert_component_snapshot(
        &self,
        registry: &mut ComponentSnapshotRegistry,
        edge: &DependencyEdge,
    ) {
        if let Some(part) = self.part_snapshots.get(&edge.source) {
            registry.insert_part(&edge.reference, Arc::clone(part));
        } else if let Some(asm) = self.assembly_snapshots.get(&edge.source) {
            registry.insert_assembly(&edge.reference, Arc::clone(asm));
        }
    }
}

fn enqueue_direct_consumers(
    edges: &BTreeSet<DependencyEdge>,
    current: DocumentId,
    visited: &mut BTreeSet<DocumentId>,
    ordered: &mut Vec<DocumentId>,
    queue: &mut VecDeque<DocumentId>,
) {
    for edge in edges.iter().filter(|e| e.source == current) {
        if !visited.insert(edge.consumer) {
            continue;
        }
        ordered.push(edge.consumer);
        queue.push_back(edge.consumer);
    }
}
