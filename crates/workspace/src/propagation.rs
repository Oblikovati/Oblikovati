// SPDX-License-Identifier: GPL-2.0-only
//! Cross-document dependency graph and generation-stamped evaluation snapshot cache.

use oblikovati_assembly::{
    AssemblyDocument, AssemblyEvaluationService, ComponentSnapshotRegistry, EvaluatedAssembly,
    SavedAssemblyView,
};
use oblikovati_drawing::{DrawingDocument, DrawingProjectionService, ProjectedDrawingView};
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_workspace::WorkspaceDependencies;
    /// let deps = WorkspaceDependencies::new();
    /// assert!(deps.edges().is_empty());
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let mut deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// deps.link(oblikovati_foundation::DocumentId::new(1).unwrap(), oblikovati_foundation::DocumentId::new(2).unwrap(), "part.opd");
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let mut deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// deps.remove_document(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let mut deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// deps.clear_consumer_edges(oblikovati_foundation::DocumentId::new(2).unwrap());
    /// ```
    pub fn clear_consumer_edges(&mut self, consumer: DocumentId) {
        self.edges.retain(|e| e.consumer != consumer);
    }

    /// List all registered cross-document dependency edges.
    ///
    /// # Example
    /// ```no_run
    /// let deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// assert!(deps.edges().is_empty());
    /// ```
    pub fn edges(&self) -> Vec<DependencyEdge> {
        self.edges.iter().cloned().collect()
    }

    /// Return the document that `consumer` loads for `reference`, if it is linked.
    ///
    /// # Example
    /// ```
    /// let deps = oblikovati_workspace::WorkspaceDependencies::default();
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(deps.source_of(id, "Bracket.opd").is_none());
    /// ```
    pub fn source_of(&self, consumer: DocumentId, reference: &str) -> Option<DocumentId> {
        let mut edges = self.edges.iter();
        edges
            .find(|edge| edge.consumer == consumer && edge.reference == reference)
            .map(|edge| edge.source)
    }

    /// Return all direct and transitive consumers of `source` in breadth-first topological order.
    ///
    /// # Example
    /// ```no_run
    /// let deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// let _ = deps.transitive_consumers(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// let deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// assert!(deps.primary_source_of(oblikovati_foundation::DocumentId::new(2).unwrap()).is_none());
    /// ```
    pub fn primary_source_of(&self, consumer: DocumentId) -> Option<DocumentId> {
        self.edges
            .iter()
            .find(|e| e.consumer == consumer)
            .map(|e| e.source)
    }

    /// Borrow the latest immutable evaluated Part snapshot for `id`.
    ///
    /// # Example
    /// ```no_run
    /// let deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// assert!(deps.part_snapshot(oblikovati_foundation::DocumentId::new(1).unwrap()).is_none());
    /// ```
    pub fn part_snapshot(&self, id: DocumentId) -> Option<&Arc<EvaluatedPart>> {
        self.part_snapshots.get(&id)
    }

    /// Borrow the latest immutable evaluated Assembly snapshot for `id`.
    ///
    /// # Example
    /// ```no_run
    /// let deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// assert!(deps.assembly_snapshot(oblikovati_foundation::DocumentId::new(1).unwrap()).is_none());
    /// ```
    pub fn assembly_snapshot(&self, id: DocumentId) -> Option<&Arc<EvaluatedAssembly>> {
        self.assembly_snapshots.get(&id)
    }

    /// Borrow the latest projected Drawing views for `id`.
    ///
    /// # Example
    /// ```no_run
    /// let deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// assert!(deps.drawing_views(oblikovati_foundation::DocumentId::new(1).unwrap()).is_none());
    /// ```
    pub fn drawing_views(&self, id: DocumentId) -> Option<&[ProjectedDrawingView]> {
        self.drawing_views.get(&id).map(Vec::as_slice)
    }

    /// Return the upstream source generation stamped when `drawing_id` was last projected.
    ///
    /// # Example
    /// ```no_run
    /// let deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// assert!(deps.drawing_source_generation(oblikovati_foundation::DocumentId::new(1).unwrap()).is_none());
    /// ```
    pub fn drawing_source_generation(&self, drawing_id: DocumentId) -> Option<u64> {
        self.drawing_source_generations.get(&drawing_id).copied()
    }

    /// Borrow or lazily create the per-document [`PartEvaluationService`].
    ///
    /// # Example
    /// ```no_run
    /// let mut deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// let _svc = deps.part_service_mut(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn part_service_mut(&mut self, id: DocumentId) -> &mut PartEvaluationService {
        self.part_services.entry(id).or_default()
    }

    /// Evaluate `doc` and cache its immutable `Arc<EvaluatedPart>` snapshot.
    ///
    /// # Example
    /// ```no_run
    /// let mut deps = oblikovati_workspace::WorkspaceDependencies::new();
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let mut part = oblikovati_part::PartDocument::new(id, "Part1");
    /// let _ = deps.evaluate_part(id, &mut part);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// fn eval(deps: &mut oblikovati_workspace::WorkspaceDependencies, id: oblikovati_foundation::DocumentId, doc: &oblikovati_assembly::AssemblyDocument) {
    ///     let _ = deps.evaluate_assembly(id, doc);
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// fn eval_express(
    ///     deps: &mut oblikovati_workspace::WorkspaceDependencies,
    ///     id: oblikovati_foundation::DocumentId,
    ///     doc: &oblikovati_assembly::AssemblyDocument,
    ///     view: &oblikovati_assembly::SavedAssemblyView,
    /// ) {
    ///     let _ = deps.evaluate_assembly_express(id, doc, view);
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// fn load_full(deps: &mut oblikovati_workspace::WorkspaceDependencies, id: oblikovati_foundation::DocumentId, doc: &oblikovati_assembly::AssemblyDocument) {
    ///     let _ = deps.load_full_assembly(id, doc);
    /// }
    /// ```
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

    /// Project all active-sheet views of `drawing` from its linked Part or Assembly snapshot.
    ///
    /// # Example
    /// ```no_run
    /// fn project(deps: &mut oblikovati_workspace::WorkspaceDependencies, id: oblikovati_foundation::DocumentId, doc: &oblikovati_drawing::DrawingDocument) {
    ///     let _ = deps.project_drawing(id, doc);
    /// }
    /// ```
    pub fn project_drawing(
        &mut self,
        drawing_id: DocumentId,
        doc: &DrawingDocument,
    ) -> Result<Vec<ProjectedDrawingView>, DomainError> {
        let Some(source_id) = self.primary_source_of(drawing_id) else {
            return Ok(Vec::new());
        };
        let (views, src_gen) = self.project_from_source(doc, source_id)?;
        self.drawing_views.insert(drawing_id, views.clone());
        self.drawing_source_generations.insert(drawing_id, src_gen);
        Ok(views)
    }

    pub(crate) fn project_from_source(
        &self,
        doc: &DrawingDocument,
        source_id: DocumentId,
    ) -> Result<(Vec<ProjectedDrawingView>, u64), DomainError> {
        if let Some(part) = self.part_snapshots.get(&source_id) {
            let views = project_sheet_part(doc, part)?;
            return Ok((views, part.generation()));
        }
        if let Some(asm) = self.assembly_snapshots.get(&source_id) {
            let views = project_sheet_assembly(doc, asm)?;
            return Ok((views, asm.generation()));
        }
        Ok((Vec::new(), 0))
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

fn project_sheet_part(
    doc: &DrawingDocument,
    part: &EvaluatedPart,
) -> Result<Vec<ProjectedDrawingView>, DomainError> {
    let active = &doc.sheets()[doc.active_sheet()];
    active
        .views
        .iter()
        .map(|view| DrawingProjectionService::project_part_on_sheet(&active.views, view, part))
        .collect()
}

fn project_sheet_assembly(
    doc: &DrawingDocument,
    asm: &EvaluatedAssembly,
) -> Result<Vec<ProjectedDrawingView>, DomainError> {
    let active = &doc.sheets()[doc.active_sheet()];
    active
        .views
        .iter()
        .map(|view| DrawingProjectionService::project_assembly_on_sheet(&active.views, view, asm))
        .collect()
}
