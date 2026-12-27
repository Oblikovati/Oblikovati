// SPDX-License-Identifier: GPL-2.0-only
//! Immutable `AssemblyEvaluationService` & `EvaluatedAssembly` consuming `Arc<EvaluatedPart>`
//! and `Arc<EvaluatedAssembly>` snapshots with Express-to-Full loading support.

use crate::{
    document::{AssemblyDocument, OccurrenceAssetOverride},
    document_ops::is_singular,
    express::{AssemblyLoadMode, SavedAssemblyTriangle, SavedAssemblyView},
    machining::{Failures, Machining},
    tolerances::MAX_ASSEMBLY_DEPTH,
};
use martensite_tkmath::gp::Point3;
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_part(&mut self, reference: impl Into<String>, part: Arc<EvaluatedPart>) {
        self.entries
            .insert(reference.into(), ComponentSnapshot::Part(part));
    }

    pub fn insert_assembly(&mut self, reference: impl Into<String>, asm: Arc<EvaluatedAssembly>) {
        self.entries
            .insert(reference.into(), ComponentSnapshot::SubAssembly(asm));
    }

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
#[derive(Clone)]
pub struct EvaluatedAssembly {
    generation: u64,
    mode: AssemblyLoadMode,
    occurrences: Vec<EvaluatedOccurrence>,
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

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub const fn load_mode(&self) -> AssemblyLoadMode {
        self.mode
    }

    pub fn occurrences(&self) -> &[EvaluatedOccurrence] {
        &self.occurrences
    }

    pub fn express_triangles(&self) -> &[SavedAssemblyTriangle] {
        &self.express_triangles
    }

    pub const fn total_volume(&self) -> f64 {
        self.total_volume
    }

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
            occurrences: Vec::new(),
            express_triangles: view.triangles.clone(),
            total_volume: 0.0,
            total_area: 0.0,
            feature_failures: Failures::new(),
            unresolved: Vec::new(),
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
        let mut out = Vec::new();
        let mut stack = BTreeSet::new();
        let mut ctx = EvalCtx {
            parent_xform: identity_array(),
            path_ids: Vec::new(),
            path_names: Vec::new(),
            depth: 0,
            unresolved: Vec::new(),
        };
        collect_doc_occurrences(doc, snapshots, &mut ctx, &mut stack, &mut out)?;
        let failures = self.machining.run(doc, &mut out)?;
        let evaluated = Arc::new(finalize_full(
            doc.generation(),
            out,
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
        let path = extend_path(&ctx.path_ids, row.session_id);
        let text = format!("{} ({})", row.name, row.component);
        ctx.unresolved.push((path, text));
        return Ok(());
    };
    enter_component(stack, &row.component)?;
    let asset = doc.occurrence_asset_override(row.session_id).cloned();
    push_snapshot_occurrences(snap, row, world, asset, ctx, out)?;
    stack.remove(&row.component);
    Ok(())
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
            let first = out.len();
            let inner = sub.unresolved.iter();
            ctx.unresolved.extend(inner.map(|(path, text)| {
                let within = format!("{} / {text}", names.join(" / "));
                ([ids.as_slice(), path].concat(), within)
            }));
            append_sub_assembly(sub, &ids, &names, &world, asset, out);
            out[first..]
                .iter_mut()
                .for_each(|occ| occ.hidden |= row.hidden);
        }
    }
    Ok(())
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
    for child in &sub.occurrences {
        out.push(rebase_child(
            child,
            prefix_ids,
            prefix_names,
            world,
            &override_asset,
        ));
    }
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
    generation: u64,
    occurrences: Vec<EvaluatedOccurrence>,
    feature_failures: Failures,
    unresolved: Vec<UnresolvedComponent>,
) -> EvaluatedAssembly {
    let total_volume = occurrences
        .iter()
        .flat_map(|o| &o.bodies)
        .map(|b| b.properties.geometry.volume)
        .sum();
    let total_area = occurrences
        .iter()
        .flat_map(|o| &o.bodies)
        .map(|b| b.properties.area)
        .sum();
    EvaluatedAssembly {
        generation,
        mode: AssemblyLoadMode::Full,
        occurrences,
        express_triangles: Vec::new(),
        total_volume,
        total_area,
        feature_failures,
        unresolved,
    }
}

pub(crate) fn transform_point(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    let q = Point3::new(
        m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3],
        m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7],
        m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11],
    );
    [q.x(), q.y(), q.z()]
}

fn express_triangles_f64(tris: &[SavedAssemblyTriangle]) -> Vec<[[f64; 3]; 3]> {
    tris.iter()
        .map(|t| {
            t.positions
                .map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])
        })
        .collect()
}

fn parse_transform(raw: &[f64]) -> Result<[f64; 16], DomainError> {
    if raw.is_empty() {
        return Ok(identity_array());
    }
    let m = <[f64; 16]>::try_from(raw)
        .map_err(|_| eval_err("transform", "16 finite row-major floats"))?;
    if is_singular(&m) {
        return Err(eval_err(
            "transform",
            "non-singular 3x3 rotation/scale submatrix",
        ));
    }
    Ok(m)
}

fn identity_array() -> [f64; 16] {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

/// Compose two row-major placements: `parent` first, then `child` in the frame of `parent`.
/// Example: `compose_placements(&sub_assembly_world, &occurrence_local)`.
pub fn compose_placements(parent: &[f64; 16], child: &[f64; 16]) -> [f64; 16] {
    mul_mat4(parent, child)
}

fn mul_mat4(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    for r in 0..4 {
        for c in 0..4 {
            out[r * 4 + c] = (0..4).map(|k| a[r * 4 + k] * b[k * 4 + c]).sum();
        }
    }
    out
}

fn eval_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("assembly.eval.{subject}"),
        expected: detail.to_string(),
    }
}
