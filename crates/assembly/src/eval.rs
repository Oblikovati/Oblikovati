// SPDX-License-Identifier: GPL-2.0-only
//! Immutable `AssemblyEvaluationService` & `EvaluatedAssembly` consuming `Arc<EvaluatedPart>`
//! and `Arc<EvaluatedAssembly>` snapshots with Express-to-Full loading support.

pub use crate::occurrence_frame::compose_placements;
pub(crate) use crate::occurrence_frame::transform_point;
use crate::{
    document::{AssemblyDocument, OccurrenceAssetOverride},
    express::{AssemblyLoadMode, SavedAssemblyTriangle, SavedAssemblyView},
    machining::{Failures, Machining},
    occurrence_frame::{IDENTITY, mul_mat4, parse_transform},
    tolerances::MAX_ASSEMBLY_DEPTH,
};
use oblikovati_api::{types::SectionPlane, wire::OccurrenceInfo};
use oblikovati_foundation::DomainError;
use oblikovati_part::{AssemblyBodySummary, EvaluatedPart, PrismMeshOptions};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Immutable upstream component snapshot consumed by an assembly without mutating component state.
#[derive(Clone)]
pub enum ComponentSnapshot {
    Part(Arc<EvaluatedPart>),
    SubAssembly(Arc<EvaluatedAssembly>),
}

/// Read-only registry mapping component references to immutable evaluated snapshots.
#[derive(Clone, Default)]
pub struct ComponentSnapshotRegistry {
    entries: BTreeMap<String, ComponentSnapshot>,
}

impl ComponentSnapshotRegistry {
    /// Construct an empty component snapshot registry.
    pub fn new() -> Self {
        Self::default()
    }
    /// Register an evaluated part snapshot under its component reference path.
    pub fn insert_part(&mut self, reference: impl Into<String>, part: Arc<EvaluatedPart>) {
        self.entries
            .insert(reference.into(), ComponentSnapshot::Part(part));
    }
    /// Register an evaluated sub-assembly snapshot under its component reference path.
    pub fn insert_assembly(&mut self, reference: impl Into<String>, asm: Arc<EvaluatedAssembly>) {
        self.entries
            .insert(reference.into(), ComponentSnapshot::SubAssembly(asm));
    }
    /// Look up a registered component snapshot by reference path.
    pub fn get(&self, reference: &str) -> Option<&ComponentSnapshot> {
        self.entries.get(reference)
    }
}

/// One resolved leaf part occurrence inside an [`EvaluatedAssembly`].
#[derive(Clone)]
pub struct EvaluatedOccurrence {
    pub occurrence_path: Vec<u64>,
    pub name_path: Vec<String>,
    pub component: String,
    pub world_transform: [f64; 16],
    pub part: Arc<EvaluatedPart>,
    pub bodies: Vec<AssemblyBodySummary>,
    pub asset_override: Option<OccurrenceAssetOverride>,
    /// The user hid this component, or the assembly that contains it; it keeps its mass.
    pub hidden: bool,
}

/// Immutable generation-stamped assembly evaluation snapshot.
#[derive(Clone, Default)]
pub struct EvaluatedAssembly {
    generation: u64,
    mode: AssemblyLoadMode,
    occurrences: Vec<EvaluatedOccurrence>,
    occurrence_tree: Vec<OccurrenceInfo>,
    section_planes: Vec<SectionPlane>,
    express_triangles: Vec<SavedAssemblyTriangle>,
    total_volume: f64,
    total_area: f64,
    feature_failures: Failures,
    unresolved: Vec<UnresolvedComponent>,
}

/// The path of identities of a component without a loaded document, and its name with its file.
type UnresolvedComponent = (Vec<u64>, String);

impl EvaluatedAssembly {
    /// The components that have no evaluated document, for example because the file is missing.
    /// Each row has the path of identities and the name with the file. All other components are in
    /// the evaluation (#4428).
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyDocument, AssemblyEvaluationService};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let empty = AssemblyDocument::new(id, "A");
    /// let evaluated = AssemblyEvaluationService::new().evaluate_full(&empty, &Default::default());
    /// assert!(evaluated.unwrap().unresolved_components().is_empty());
    /// ```
    pub fn unresolved_components(&self) -> &[(Vec<u64>, String)] {
        &self.unresolved
    }

    /// Why an assembly feature did not change one of its components; `None` when it is healthy.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyDocument, AssemblyEvaluationService};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let empty = AssemblyDocument::new(id, "A");
    /// let evaluated = AssemblyEvaluationService::new().evaluate_full(&empty, &Default::default());
    /// assert!(evaluated.unwrap().feature_failure(1).is_none());
    /// ```
    pub fn feature_failure(&self, feature: u64) -> Option<&str> {
        self.feature_failures.get(&feature).map(String::as_str)
    }

    /// One sentence for each assembly feature that did not change a component.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyDocument, AssemblyEvaluationService};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let empty = AssemblyDocument::new(id, "A");
    /// let evaluated = AssemblyEvaluationService::new().evaluate_full(&empty, &Default::default());
    /// assert_eq!(evaluated.unwrap().failed_features().count(), 0);
    /// ```
    pub fn failed_features(&self) -> impl Iterator<Item = String> + '_ {
        let failures = self.feature_failures.iter();
        failures.map(|(id, reason)| format!("assembly feature {id} failed: {reason}"))
    }

    /// Return the document generation captured by this evaluated snapshot.
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    /// Return whether this snapshot was produced in Express or Full mode.
    pub const fn load_mode(&self) -> AssemblyLoadMode {
        self.mode
    }
    /// Return all evaluated leaf occurrences in assembly order.
    pub fn occurrences(&self) -> &[EvaluatedOccurrence] {
        &self.occurrences
    }
    /// Return the hierarchical browser tree of occurrences, with nested subassembly children.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyDocument, AssemblyEvaluationService};
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let empty = AssemblyDocument::new(id, "A");
    /// let evaluated = AssemblyEvaluationService::new().evaluate_full(&empty, &Default::default());
    /// assert!(evaluated.unwrap().occurrence_tree().is_empty());
    /// ```
    pub fn occurrence_tree(&self) -> &[OccurrenceInfo] {
        &self.occurrence_tree
    }
    /// Return the section planes of the active Design View representation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{AssemblyDocument, AssemblyEvaluationService};
    /// let doc = AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// assert!(AssemblyEvaluationService::new().evaluate_full(&doc, &Default::default()).unwrap().section_planes().is_empty());
    /// ```
    pub fn section_planes(&self) -> &[SectionPlane] {
        &self.section_planes
    }
    /// Return cached Express-mode display triangles, if any.
    pub fn express_triangles(&self) -> &[SavedAssemblyTriangle] {
        &self.express_triangles
    }
    /// Return the combined volume across all evaluated leaf bodies.
    pub const fn total_volume(&self) -> f64 {
        self.total_volume
    }
    /// Return the combined surface area across all evaluated leaf bodies.
    pub const fn total_area(&self) -> f64 {
        self.total_area
    }

    /// Tessellate all evaluated leaf occurrences in assembly world coordinates for Viewport or Drawing.
    pub fn world_display_triangles(
        &self,
        options: PrismMeshOptions,
    ) -> Result<Vec<[[f64; 3]; 3]>, DomainError> {
        if self.mode == AssemblyLoadMode::Express && self.occurrences.is_empty() {
            return Ok(express_triangles_f64(&self.express_triangles));
        }
        let mut out = Vec::new();
        for occ in self.occurrences.iter().filter(|occ| !occ.hidden) {
            out.extend(occ.triangles_placed_at(&occ.world_transform, options)?);
        }
        Ok(out)
    }
}

/// Stateless/cached evaluator producing generation-stamped `Arc<EvaluatedAssembly>` snapshots.
#[derive(Default)]
pub struct AssemblyEvaluationService {
    cached: Option<Arc<EvaluatedAssembly>>,
    machining: Machining,
}

impl AssemblyEvaluationService {
    /// Construct a new evaluation service with an empty cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Open in Express mode from a validated cached view without evaluating child B-Reps.
    #[allow(clippy::arc_with_non_send_sync)]
    pub fn evaluate_express(
        &mut self,
        doc: &AssemblyDocument,
        view: &SavedAssemblyView,
    ) -> Result<Arc<EvaluatedAssembly>, DomainError> {
        view.validate_content()?;
        let evaluated = Arc::new(EvaluatedAssembly {
            generation: doc.generation(),
            mode: AssemblyLoadMode::Express,
            express_triangles: view.triangles.clone(),
            ..EvaluatedAssembly::default()
        });
        self.cached = Some(Arc::clone(&evaluated));
        Ok(evaluated)
    }

    /// Evaluate the full occurrence tree strictly from immutable `Arc<EvaluatedPart>` / `Arc<EvaluatedAssembly>` snapshots.
    #[allow(clippy::arc_with_non_send_sync)]
    pub fn evaluate_full(
        &mut self,
        doc: &AssemblyDocument,
        snapshots: &ComponentSnapshotRegistry,
    ) -> Result<Arc<EvaluatedAssembly>, DomainError> {
        let (mut out, mut stack, mut ctx) = (Vec::new(), BTreeSet::new(), EvalCtx::root());
        collect_doc_occurrences(doc, snapshots, &mut ctx, &mut stack, &mut out)?;
        let failures = self.machining.run(doc, &mut out)?;
        let tree = crate::slices::wire::occurrence_tree_rows(doc, snapshots)?;
        let evaluated = Arc::new(finalize_full(
            doc,
            (out, tree),
            failures,
            ctx.unresolved,
        ));
        self.cached = Some(Arc::clone(&evaluated));
        Ok(evaluated)
    }

    /// Upgrade an Express assembly to Full evaluation.
    pub fn load_full(
        &mut self,
        doc: &AssemblyDocument,
        snapshots: &ComponentSnapshotRegistry,
    ) -> Result<Arc<EvaluatedAssembly>, DomainError> {
        self.evaluate_full(doc, snapshots)
    }

    /// Return the most recently cached evaluated assembly snapshot, if any.
    pub fn cached(&self) -> Option<Arc<EvaluatedAssembly>> {
        self.cached.as_ref().map(Arc::clone)
    }
}

struct EvalCtx {
    parent_xform: [f64; 16],
    path_ids: Vec<u64>,
    path_names: Vec<String>,
    depth: usize,
    unresolved: Vec<UnresolvedComponent>,
}

impl EvalCtx {
    fn root() -> Self {
        Self {
            parent_xform: IDENTITY,
            path_ids: Vec::new(),
            path_names: Vec::new(),
            depth: 0,
            unresolved: Vec::new(),
        }
    }
}

fn collect_doc_occurrences(
    doc: &AssemblyDocument,
    snapshots: &ComponentSnapshotRegistry,
    ctx: &mut EvalCtx,
    stack: &mut BTreeSet<String>,
    out: &mut Vec<EvaluatedOccurrence>,
) -> Result<(), DomainError> {
    check_depth(ctx.depth)?;
    for row in doc
        .occurrences()
        .iter()
        .filter(|r| !r.suppressed && !r.virtual_)
    {
        eval_one_occurrence(doc, row, snapshots, ctx, stack, out)?;
    }
    Ok(())
}

fn check_depth(depth: usize) -> Result<(), DomainError> {
    (depth <= MAX_ASSEMBLY_DEPTH).then_some(()).ok_or_else(|| {
        eval_err(
            "depth",
            format!("at most {MAX_ASSEMBLY_DEPTH} nesting levels"),
        )
    })
}

fn eval_one_occurrence(
    doc: &AssemblyDocument,
    row: &crate::assembly::AssemblyOccurrenceRecipe,
    snapshots: &ComponentSnapshotRegistry,
    ctx: &mut EvalCtx,
    stack: &mut BTreeSet<String>,
    out: &mut Vec<EvaluatedOccurrence>,
) -> Result<(), DomainError> {
    let world = mul_mat4(&ctx.parent_xform, &parse_transform(&row.transform)?);
    let Some(snap) = snapshots.get(&row.component) else {
        ctx.record_unresolved(row);
        return Ok(());
    };
    enter_component(stack, &row.component)?;
    let asset = doc.effective_asset_override(row.session_id);
    push_snapshot_occurrences(snap, row, world, asset, ctx, out)?;
    stack.remove(&row.component);
    Ok(())
}

impl EvalCtx {
    fn record_unresolved(&mut self, row: &crate::assembly::AssemblyOccurrenceRecipe) {
        let path = extend_path(&self.path_ids, row.session_id);
        self.unresolved
            .push((path, format!("{} ({})", row.name, row.component)));
    }
}

fn enter_component(stack: &mut BTreeSet<String>, component: &str) -> Result<(), DomainError> {
    stack
        .insert(component.to_owned())
        .then_some(())
        .ok_or_else(|| eval_err("cycle", format!("acyclic reference for {component:?}")))
}

fn push_snapshot_occurrences(
    snap: &ComponentSnapshot,
    row: &crate::assembly::AssemblyOccurrenceRecipe,
    world: [f64; 16],
    asset: Option<OccurrenceAssetOverride>,
    ctx: &mut EvalCtx,
    out: &mut Vec<EvaluatedOccurrence>,
) -> Result<(), DomainError> {
    let ids = extend_path(&ctx.path_ids, row.session_id);
    let names = extend_path(&ctx.path_names, row.name.clone());
    match snap {
        ComponentSnapshot::Part(part) => {
            out.push(build_leaf_occurrence(ids, names, row, world, part, asset)?);
        }
        ComponentSnapshot::SubAssembly(sub) => {
            push_sub_assembly(sub, &ids, &names, (&world, row.hidden), asset, ctx, out);
        }
    }
    Ok(())
}

fn push_sub_assembly(
    sub: &EvaluatedAssembly,
    ids: &[u64],
    names: &[String],
    (world, hidden): (&[f64; 16], bool),
    asset: Option<OccurrenceAssetOverride>,
    ctx: &mut EvalCtx,
    out: &mut Vec<EvaluatedOccurrence>,
) {
    let first = out.len();
    let prefix = names.join(" / ");
    ctx.unresolved.extend(
        sub.unresolved
            .iter()
            .map(|(p, t)| ([ids, p].concat(), format!("{prefix} / {t}"))),
    );
    append_sub_assembly(sub, ids, names, world, asset, out);
    out[first..].iter_mut().for_each(|occ| occ.hidden |= hidden);
}

fn extend_path<T: Clone>(base: &[T], item: T) -> Vec<T> {
    let mut out = base.to_vec();
    out.push(item);
    out
}

fn build_leaf_occurrence(
    occurrence_path: Vec<u64>,
    name_path: Vec<String>,
    row: &crate::assembly::AssemblyOccurrenceRecipe,
    world_transform: [f64; 16],
    part: &Arc<EvaluatedPart>,
    asset_override: Option<OccurrenceAssetOverride>,
) -> Result<EvaluatedOccurrence, DomainError> {
    Ok(EvaluatedOccurrence {
        occurrence_path,
        name_path,
        component: row.component.clone(),
        world_transform,
        bodies: part.assembly_body_summaries()?,
        part: Arc::clone(part),
        asset_override,
        hidden: row.hidden,
    })
}

fn append_sub_assembly(
    sub: &EvaluatedAssembly,
    prefix_ids: &[u64],
    prefix_names: &[String],
    world: &[f64; 16],
    override_asset: Option<OccurrenceAssetOverride>,
    out: &mut Vec<EvaluatedOccurrence>,
) {
    out.extend(
        sub.occurrences
            .iter()
            .map(|c| rebase_child(c, prefix_ids, prefix_names, world, &override_asset)),
    );
}

fn rebase_child(
    child: &EvaluatedOccurrence,
    prefix_ids: &[u64],
    prefix_names: &[String],
    world: &[f64; 16],
    override_asset: &Option<OccurrenceAssetOverride>,
) -> EvaluatedOccurrence {
    EvaluatedOccurrence {
        occurrence_path: [prefix_ids, &child.occurrence_path].concat(),
        name_path: [prefix_names, &child.name_path].concat(),
        component: child.component.clone(),
        world_transform: mul_mat4(world, &child.world_transform),
        part: Arc::clone(&child.part),
        hidden: child.hidden,
        bodies: child.bodies.clone(),
        asset_override: override_asset
            .clone()
            .or_else(|| child.asset_override.clone()),
    }
}

fn finalize_full(
    doc: &AssemblyDocument,
    (occurrences, occurrence_tree): (Vec<EvaluatedOccurrence>, Vec<OccurrenceInfo>),
    feature_failures: Failures,
    unresolved: Vec<UnresolvedComponent>,
) -> EvaluatedAssembly {
    let (total_volume, total_area) = totals(&occurrences);
    EvaluatedAssembly {
        generation: doc.generation(),
        mode: AssemblyLoadMode::Full,
        occurrences,
        occurrence_tree,
        section_planes: doc.shown_sections().to_vec(),
        express_triangles: Vec::new(),
        total_volume,
        total_area,
        feature_failures,
        unresolved,
    }
}

fn totals(occurrences: &[EvaluatedOccurrence]) -> (f64, f64) {
    let bodies = || occurrences.iter().flat_map(|o| &o.bodies);
    let volume = bodies().map(|b| b.properties.geometry.volume).sum();
    let area = bodies().map(|b| b.properties.area).sum();
    (volume, area)
}

fn express_triangles_f64(tris: &[SavedAssemblyTriangle]) -> Vec<[[f64; 3]; 3]> {
    tris.iter()
        .map(|t| t.positions.map(|p| p.map(f64::from)))
        .collect()
}

fn eval_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("assembly.eval.{subject}"),
        expected: detail.to_string(),
    }
}
