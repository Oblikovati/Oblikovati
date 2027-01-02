// SPDX-License-Identifier: GPL-2.0-only
//! Assembly wire-level state (options, constraints, joints, patterns) and occurrence
//! helper methods on [`AssemblyDocument`] (#4302).

use crate::tolerances::TRANSFORM_DET_TOL;
use crate::{
    assembly::{AssemblyOccurrenceRecipe, assign_open_occurrence_ids},
    document::{AssemblyDocument, identity_transform},
    positioning::extras::{ConstraintExtras, JointExtras},
};
use oblikovati_api::{
    types::Matrix,
    wire::{AssemblyConstraintInfo, AssemblyFeatureInfo, AssemblyOptions, JointInfo, PatternInfo},
};
use oblikovati_foundation::{DocumentBase, DocumentGuid, DocumentId, DomainError};
use oblikovati_sketch::{DocumentSketchId, DocumentSketches};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Pattern record pairing wire [`PatternInfo`] with its per-element occurrence IDs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredWirePattern {
    pub(crate) info: PatternInfo,
    pub(crate) element_occurrences: Vec<u64>,
    /// One list like `element_occurrences` for each more component that the pattern repeats (#4378).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) others: Vec<Vec<u64>>,
    /// The source of the places; a pattern of the API has none (#4433).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) layout: Option<crate::slices::PatternLayout>,
    /// The components of elements that the pattern no longer moves.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub(crate) independent: std::collections::BTreeSet<u64>,
    /// Why the pattern cannot follow its part pattern now; the next evaluation finds it again.
    #[serde(skip)]
    pub(crate) lost: String,
}

/// Stored derive or shrinkwrap link tracked for assembly derive wire endpoints (#4302).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredWireDerive {
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) kind: String,
    pub(crate) source_id: u64,
    pub(crate) source_document: String,
    pub(crate) linked: bool,
    pub(crate) saved_revision: String,
    pub(crate) current_revision: String,
    pub(crate) remove_style: i64,
    pub(crate) min_part_volume: f64,
    pub(crate) envelope_style: i64,
    pub(crate) patch_holes: bool,
    pub(crate) max_hole_diameter: f64,
}

/// Persisted geometric specification for an assembly-level feature operation (#4302).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum StoredAssemblyFeatureOp {
    BoxCut {
        operation: String,
        tool_min: [f64; 3],
        tool_max: [f64; 3],
    },
    Extrude {
        operation: String,
        #[serde(rename = "sketchIndex")]
        sketch: DocumentSketchId,
        profile_index: i64,
        distance: f64,
        /// Against the normal of the sketch, as a cut from the face of a component needs it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reversed: bool,
    },
    Revolve {
        operation: String,
        #[serde(rename = "sketchIndex")]
        sketch: DocumentSketchId,
        profile_index: i64,
        /// A document from before the evaluation of this feature has no origin.
        #[serde(default)]
        origin: [f64; 3],
        axis: [f64; 3],
        /// In radians.
        angle: f64,
    },
    Sweep {
        operation: String,
        #[serde(rename = "sketchIndex")]
        sketch: DocumentSketchId,
        profile_index: i64,
        path: Vec<[f64; 3]>,
        twist: f64,
    },
    Hole {
        origin: [f64; 3],
        axis: [f64; 3],
        diameter: f64,
        depth: f64,
    },
    Fillet {
        radius: f64,
        edges: Vec<(u64, String)>,
    },
    Chamfer {
        distance: f64,
        edges: Vec<(u64, String)>,
    },
    MoveFace {
        faces: Vec<(u64, String)>,
        translation: [f64; 3],
    },
    ProxyCut {
        operation: String,
        source: u64,
    },
}

/// Document-scoped Assembly wire collections preserved across transactions & undo/redo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct AssemblyWireState {
    pub(crate) options: AssemblyOptions,
    pub(crate) next_constraint_id: u64,
    pub(crate) constraints: Vec<AssemblyConstraintInfo>,
    pub(crate) next_joint_id: u64,
    pub(crate) joints: Vec<JointInfo>,
    /// The inputs that the wire records do not have, by the identity of the row.
    pub(crate) constraint_extras: BTreeMap<u64, ConstraintExtras>,
    pub(crate) joint_extras: BTreeMap<u64, JointExtras>,
    /// The number of the next relationship in the order of creation.
    pub(crate) next_sequence: u64,
    pub(crate) next_pattern_id: u64,
    pub(crate) patterns: Vec<StoredWirePattern>,
    pub(crate) next_feature_id: u64,
    pub(crate) features: Vec<AssemblyFeatureInfo>,
    pub(crate) feature_ops: BTreeMap<u64, StoredAssemblyFeatureOp>,
    pub(crate) next_derive_id: u64,
    pub(crate) derives: Vec<StoredWireDerive>,
    /// Serialized inline by `wire_state_codec` to avoid `#[serde(flatten)]` buffering
    /// YAML-tagged enums in `work_features` and `feature_ops` (#4428).
    #[serde(skip)]
    pub(crate) aux: WireAuxState,
}

/// Optional and default-empty document wire state flattened into [`AssemblyWireState`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct WireAuxState {
    pub(crate) end_of_features: Option<usize>,
    /// The work planes, axes, and points that belong to the assembly itself (#4428).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) work_features: Option<oblikovati_part::PartFeatureProgramRecipe>,
    /// The origin planes and axes that keep a constant size in the view (#4432).
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) origin_fixed_sizes: BTreeSet<oblikovati_part::OriginItem>,
    pub(crate) reps: crate::slices::wire_reps::AssemblyRepsState,
    #[serde(skip_serializing_if = "crate::bill::BillState::is_new")]
    pub(crate) bill: crate::bill::BillState,
    #[serde(with = "crate::wire_state_codec::child_placements")]
    pub(crate) flexible_children: BTreeMap<(u64, String), Matrix>,
}

impl Default for AssemblyWireState {
    fn default() -> Self {
        Self {
            options: default_assembly_options(),
            next_constraint_id: 1,
            constraints: Vec::new(),
            next_joint_id: 1,
            joints: Vec::new(),
            constraint_extras: BTreeMap::new(),
            joint_extras: BTreeMap::new(),
            next_sequence: 1,
            next_pattern_id: 1,
            patterns: Vec::new(),
            next_feature_id: 1,
            features: Vec::new(),
            feature_ops: BTreeMap::new(),
            next_derive_id: 1,
            derives: Vec::new(),
            aux: WireAuxState::default(),
        }
    }
}

fn default_assembly_options() -> AssemblyOptions {
    AssemblyOptions {
        place_and_ground_first_component_at_origin: true,
        enable_constraint_redundancy_analysis: true,
        ..AssemblyOptions::default()
    }
}

impl AssemblyDocument {
    /// Read the assembly options persisted on this document.
    pub(crate) fn wire_state(&self) -> &AssemblyWireState {
        &self.wire_state
    }

    /// True when a constraint or a joint positions the components.
    ///
    /// # Example
    /// ```
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let doc = oblikovati_assembly::AssemblyDocument::new(id, "A");
    /// assert!(!doc.has_live_relationships());
    /// ```
    pub fn has_live_relationships(&self) -> bool {
        !self.wire_state.constraints.is_empty() || !self.wire_state.joints.is_empty()
    }

    /// Mutate wire state and bump document generation.
    pub(crate) fn mutate_wire_state<R>(
        &mut self,
        f: impl FnOnce(&mut AssemblyWireState) -> R,
    ) -> R {
        let out = f(&mut self.wire_state);
        self.touch_public();
        out
    }

    /// Mutate representation, contact, and DS joint state together with occurrences and relations.
    pub(crate) fn mutate_reps_state<R>(
        &mut self,
        f: impl FnOnce(
            &mut crate::slices::wire_reps::AssemblyRepsState,
            &mut [AssemblyOccurrenceRecipe],
            &mut [(u64, f64)],
            &mut [(u64, String, u64, f64, f64)],
        ) -> Result<R, DomainError>,
    ) -> Result<R, DomainError> {
        let (occs, wire) = self.occurrences_and_wire_mut();
        let (mut cs, mut js) = snapshot_rep_relations(wire);
        let out = f(&mut wire.aux.reps, occs, &mut cs, &mut js)?;
        apply_rep_relations(wire, &cs, &js);
        self.touch_public();
        Ok(out)
    }

    /// Add a virtual component occurrence and return its assigned `session_id`.
    pub(crate) fn add_virtual_occurrence(
        &mut self,
        name: String,
        part_number: String,
        structure: String,
        transform: Vec<f64>,
    ) -> Result<u64, DomainError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(DomainError::Validation {
                subject: "virtual occurrence name".into(),
                expected: "non-empty string".into(),
            });
        }
        let id = self.allocate_occurrence_id();
        let recipe =
            build_virtual_recipe(id, trimmed.to_owned(), part_number, structure, transform);
        self.push_occurrence_recipe(recipe)?;
        Ok(id)
    }

    /// Mutate one occurrence by `session_id` and mark the assembly dirty.
    pub(crate) fn edit_occurrence_by_id<R>(
        &mut self,
        session_id: u64,
        f: impl FnOnce(&mut AssemblyOccurrenceRecipe) -> R,
    ) -> Result<R, DomainError> {
        let out = self.with_occurrence_mut(session_id, f)?;
        self.touch_public();
        Ok(out)
    }

    /// Clone an existing occurrence recipe with a new transform and unique instance name.
    pub(crate) fn clone_occurrence_with_transform(
        &mut self,
        source_id: u64,
        transform: Vec<f64>,
    ) -> Result<u64, DomainError> {
        let src = self.find_occurrence(source_id)?.clone();
        let id = self.allocate_occurrence_id();
        let name = next_instance_name(self.occurrences(), &src.name);
        let mut copy = src;
        copy.session_id = id;
        copy.name = name;
        copy.transform = transform;
        copy.relationships.clear();
        self.push_occurrence_recipe(copy)?;
        Ok(id)
    }
}

/// Generate the next unique `:N` suffixed occurrence name for a copied or patterned instance.
pub(crate) fn next_instance_name(existing: &[AssemblyOccurrenceRecipe], source: &str) -> String {
    free_instance_name(existing, instance_stem(source), 2)
}

/// The name without its `:N` suffix.
pub(crate) fn instance_stem(name: &str) -> &str {
    match name.rsplit_once(':') {
        Some((stem, suffix)) if suffix.chars().all(|c| c.is_ascii_digit()) => stem,
        _ => name,
    }
}

/// The first name `stem:N` from `first` on that no occurrence has.
pub(crate) fn free_instance_name(
    existing: &[AssemblyOccurrenceRecipe],
    stem: &str,
    first: u64,
) -> String {
    let mut n = first;
    loop {
        let candidate = format!("{stem}:{n}");
        if !existing.iter().any(|r| r.name == candidate) {
            return candidate;
        }
        n += 1;
    }
}

pub(crate) fn next_sketch_after(sketches: &DocumentSketches, floor: u64) -> u64 {
    let max_existing = sketches.sketch_ids().into_iter().max().unwrap_or(0);
    floor.max(max_existing + 1)
}

pub(crate) fn ensure_base_guid(base: &mut DocumentBase) {
    if base.guid().is_none() {
        let id = base.id();
        base.set_guid(default_guid(id));
    }
}

pub(crate) fn ensure_occurrence_ids(
    occurrences: &mut [AssemblyOccurrenceRecipe],
    high_water: &mut u64,
) -> Result<(), DomainError> {
    if occurrences.iter().any(|row| row.session_id == 0) {
        assign_open_occurrence_ids(occurrences).map_err(|e| doc_err("occurrenceIds", e))?;
    }
    let max_id = occurrences.iter().map(|r| r.session_id).max().unwrap_or(0);
    *high_water = (*high_water).max(max_id);
    Ok(())
}

pub(crate) fn init_base(id: DocumentId, name: impl Into<String>) -> DocumentBase {
    let mut base = DocumentBase::new(id, name);
    base.set_guid(default_guid(id));
    base
}

/// Refuse a placement without volume: the component would have no geometry, and the evaluation
/// would fail for the complete assembly.
pub(crate) fn require_placement(row: &AssemblyOccurrenceRecipe) -> Result<(), DomainError> {
    let cells = row.placement().map_err(|e| doc_err("occurrence", e))?.cells;
    if is_singular(&cells) {
        return Err(doc_err(
            "transform",
            format!(
                "occurrence {:?} {cells:?}: expected a rotation or scale that has an inverse",
                row.name
            ),
        ));
    }
    Ok(())
}

/// True when the 3 by 3 part of the row-major matrix has no usable inverse.
pub(crate) fn is_singular(m: &[f64; 16]) -> bool {
    let determinant = m[0] * (m[5] * m[10] - m[6] * m[9]) - m[1] * (m[4] * m[10] - m[6] * m[8])
        + m[2] * (m[4] * m[9] - m[5] * m[8]);
    !determinant.is_finite() || determinant.abs() < TRANSFORM_DET_TOL
}

/// A client that sends no transform gives an empty or a zero matrix: use the origin.
pub(crate) fn normalize_transform(transform: Vec<f64>) -> Vec<f64> {
    if transform.iter().all(|&cell| cell == 0.0) {
        identity_transform()
    } else {
        transform
    }
}

pub(crate) fn default_guid(id: DocumentId) -> DocumentGuid {
    let mut bytes = [0u8; 16];
    bytes[..3].copy_from_slice(b"ASM");
    bytes[8..].copy_from_slice(&id.raw().to_be_bytes());
    DocumentGuid::from_bytes(bytes)
}

type RepJointRow = (u64, String, u64, f64, f64);
type RepRelationSnapshot = (Vec<(u64, f64)>, Vec<RepJointRow>);

fn snapshot_rep_relations(w: &AssemblyWireState) -> RepRelationSnapshot {
    let cs = w.constraints.iter().map(|c| (c.id, c.value)).collect();
    let js = w
        .joints
        .iter()
        .map(|j| {
            (
                j.id,
                j.type_.clone(),
                j.b.occurrence,
                j.linear_position,
                j.angular_position,
            )
        })
        .collect();
    (cs, js)
}

fn apply_rep_relations(
    w: &mut AssemblyWireState,
    constraints: &[(u64, f64)],
    joints: &[(u64, String, u64, f64, f64)],
) {
    for (c, (_, value)) in w.constraints.iter_mut().zip(constraints) {
        c.value = *value;
    }
    for (j, (_, _, _, linear, angular)) in w.joints.iter_mut().zip(joints) {
        j.linear_position = *linear;
        j.angular_position = *angular;
    }
}

fn build_virtual_recipe(
    id: u64,
    name: String,
    part_number: String,
    structure: String,
    transform: Vec<f64>,
) -> AssemblyOccurrenceRecipe {
    AssemblyOccurrenceRecipe {
        session_id: id,
        name,
        transform: valid_or_identity(transform),
        virtual_: true,
        virtual_part_number: part_number,
        virtual_structure: structure,
        ..AssemblyOccurrenceRecipe::default()
    }
}

fn valid_or_identity(transform: Vec<f64>) -> Vec<f64> {
    if transform.len() == 16 {
        transform
    } else {
        identity_transform()
    }
}

pub(crate) fn doc_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("assembly.{subject}"),
        expected: detail.to_string(),
    }
}
