// SPDX-License-Identifier: GPL-2.0-only
//! Shared persisted state and geometry/occurrence helpers for `assembly_api`.

use oblikovati_api::{Error, wire::*};
use oblikovati_model::{
    assembly::AssemblyOccurrenceRecipe,
    history::DocumentSnapshot,
    resource::{DocumentResource, ResourceContents},
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(super) const ASSEMBLY_STATE_KEY: &str = "__oblikovati_assembly_api_state__";
pub(super) const DERIVE_META_KEY: &str = "__oblikovati_derive_meta__";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct AssemblyApiState {
    pub options: StoredAssemblyOptions,
    pub end_of_features: i64,
    pub next_pattern_id: u64,
    pub patterns: Vec<StoredPattern>,
    pub next_constraint_id: u64,
    pub constraints: Vec<StoredConstraint>,
    pub next_joint_id: u64,
    pub joints: Vec<StoredJoint>,
}

impl Default for AssemblyApiState {
    fn default() -> Self {
        Self {
            options: StoredAssemblyOptions::default(),
            end_of_features: -1,
            next_pattern_id: 1,
            patterns: Vec::new(),
            next_constraint_id: 1,
            constraints: Vec::new(),
            next_joint_id: 1,
            joints: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredAssemblyOptions {
    pub part_features_initially_adaptive: bool,
    pub defer_update: bool,
    pub only_active_component_is_opaque: bool,
    pub place_and_ground_first_component_at_origin: bool,
    pub enable_constraint_redundancy_analysis: bool,
    pub delete_component_pattern_sources: bool,
    pub section_all_parts: bool,
    pub use_last_occurrence_orientation_for_placement: bool,
    pub default_level_of_detail: String,
    pub default_design_view: String,
}

impl Default for StoredAssemblyOptions {
    fn default() -> Self {
        Self {
            part_features_initially_adaptive: false,
            defer_update: false,
            only_active_component_is_opaque: false,
            place_and_ground_first_component_at_origin: true,
            enable_constraint_redundancy_analysis: true,
            delete_component_pattern_sources: false,
            section_all_parts: false,
            use_last_occurrence_orientation_for_placement: false,
            default_level_of_detail: String::new(),
            default_design_view: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredPattern {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub seed_id: u64,
    pub elements: Vec<StoredPatternElement>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredPatternElement {
    pub index: i64,
    pub occurrence_id: u64,
    pub suppressed: bool,
    pub repositioned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredGeomRef {
    pub occurrence: u64,
    pub entity: String,
}

impl StoredGeomRef {
    pub(crate) fn from_wire(r: &ConstraintGeomRef) -> Self {
        Self {
            occurrence: r.occurrence,
            entity: r.entity.clone(),
        }
    }

    pub(crate) fn to_wire(&self) -> ConstraintGeomRef {
        ConstraintGeomRef {
            occurrence: self.occurrence,
            entity: self.entity.clone(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredConstraintLimits {
    pub has_min: bool,
    pub min: f64,
    pub has_max: bool,
    pub max: f64,
    pub has_resting: bool,
    pub resting: f64,
}

impl StoredConstraintLimits {
    pub(super) fn from_wire(l: &ConstraintLimits) -> Self {
        Self {
            has_min: l.has_min,
            min: l.min,
            has_max: l.has_max,
            max: l.max,
            has_resting: l.has_resting,
            resting: l.resting,
        }
    }

    pub(super) fn to_wire(&self) -> ConstraintLimits {
        ConstraintLimits {
            has_min: self.has_min,
            min: self.min,
            has_max: self.has_max,
            max: self.max,
            has_resting: self.has_resting,
            resting: self.resting,
        }
    }

    pub(super) fn any(&self) -> bool {
        self.has_min || self.has_max || self.has_resting
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredConstraint {
    pub id: u64,
    pub kind: String,
    pub name: String,
    pub a: StoredGeomRef,
    pub b: StoredGeomRef,
    pub extra: Option<StoredGeomRef>,
    pub value: f64,
    pub solution: String,
    pub custom_kind: String,
    pub custom_params: Vec<f64>,
    pub limits: Option<StoredConstraintLimits>,
    pub health: String,
    pub suppressed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredJointLimits {
    pub has_linear_min: bool,
    pub linear_min: f64,
    pub has_linear_max: bool,
    pub linear_max: f64,
    pub has_angular_min: bool,
    pub angular_min: f64,
    pub has_angular_max: bool,
    pub angular_max: f64,
}

impl StoredJointLimits {
    pub(super) fn from_wire(l: &JointLimits) -> Self {
        Self {
            has_linear_min: l.has_linear_min,
            linear_min: l.linear_min,
            has_linear_max: l.has_linear_max,
            linear_max: l.linear_max,
            has_angular_min: l.has_angular_min,
            angular_min: l.angular_min,
            has_angular_max: l.has_angular_max,
            angular_max: l.angular_max,
        }
    }

    pub(super) fn to_wire(&self) -> JointLimits {
        JointLimits {
            has_linear_min: self.has_linear_min,
            linear_min: self.linear_min,
            has_linear_max: self.has_linear_max,
            linear_max: self.linear_max,
            has_angular_min: self.has_angular_min,
            angular_min: self.angular_min,
            has_angular_max: self.has_angular_max,
            angular_max: self.angular_max,
        }
    }

    pub(super) fn any(&self) -> bool {
        self.has_linear_min || self.has_linear_max || self.has_angular_min || self.has_angular_max
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredJoint {
    pub id: u64,
    pub kind: String,
    pub name: String,
    pub a: StoredGeomRef,
    pub b: StoredGeomRef,
    pub flip: bool,
    pub gap: f64,
    pub linear_position: f64,
    pub angular_position: f64,
    pub locked: bool,
    pub protected: bool,
    pub limits: Option<StoredJointLimits>,
    pub origin_one_mode: String,
    pub origin_two_mode: String,
    pub origin_one_x_offset: f64,
    pub origin_one_y_offset: f64,
    pub origin_two_x_offset: f64,
    pub origin_two_y_offset: f64,
    pub health: String,
    pub suppressed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct PartDeriveMeta {
    pub entries: BTreeMap<u64, DeriveEntryMeta>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct DeriveEntryMeta {
    pub source_document: String,
    pub saved_revision: String,
    pub shrinkwrap: bool,
    pub remove_style: i32,
    pub min_part_volume: f64,
    pub envelope_style: i32,
    pub patch_holes: bool,
    pub max_hole_diameter: f64,
}

pub(crate) fn read_state(snapshot: &DocumentSnapshot) -> Result<AssemblyApiState, Error> {
    let Some(resource) = snapshot.resources.get(ASSEMBLY_STATE_KEY) else {
        return Ok(AssemblyApiState::default());
    };
    let ResourceContents::Utf8(json) = &resource.contents else {
        return Err(Error(
            "assembly API state resource: expected UTF-8 JSON".into(),
        ));
    };
    serde_json::from_str(json).map_err(|cause| Error(format!("decode assembly API state: {cause}")))
}

pub(crate) fn write_state(
    snapshot: &mut DocumentSnapshot,
    state: &AssemblyApiState,
) -> Result<(), Error> {
    let json = serde_json::to_string(state)
        .map_err(|cause| Error(format!("encode assembly API state: {cause}")))?;
    snapshot.resources.insert(
        ASSEMBLY_STATE_KEY.into(),
        DocumentResource {
            kind: "OblikovatiAssemblyState".into(),
            origin: String::new(),
            contents: ResourceContents::Utf8(json),
        },
    );
    super::constraints_health::sync_relationships_to_occurrences(snapshot, state);
    Ok(())
}

pub(super) fn read_derive_meta(snapshot: &DocumentSnapshot) -> Result<PartDeriveMeta, Error> {
    let Some(resource) = snapshot.resources.get(DERIVE_META_KEY) else {
        return Ok(PartDeriveMeta::default());
    };
    let ResourceContents::Utf8(json) = &resource.contents else {
        return Err(Error(
            "derive metadata resource: expected UTF-8 JSON".into(),
        ));
    };
    serde_json::from_str(json).map_err(|cause| Error(format!("decode derive metadata: {cause}")))
}

pub(super) fn write_derive_meta(
    snapshot: &mut DocumentSnapshot,
    meta: &PartDeriveMeta,
) -> Result<(), Error> {
    let json = serde_json::to_string(meta)
        .map_err(|cause| Error(format!("encode derive metadata: {cause}")))?;
    snapshot.resources.insert(
        DERIVE_META_KEY.into(),
        DocumentResource {
            kind: "OblikovatiDeriveMeta".into(),
            origin: String::new(),
            contents: ResourceContents::Utf8(json),
        },
    );
    Ok(())
}

pub(crate) fn active_assembly<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
) -> Result<u64, Error> {
    let owner = files
        .workspace()
        .active_document()
        .ok_or_else(|| Error(format!("{method}: expected an active assembly")))?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    if session.snapshot().assembly.is_none() {
        return Err(Error(format!(
            "{method}: active document {owner} is not an assembly"
        )));
    }
    Ok(owner)
}

pub(super) fn locate_occurrence<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    id: u64,
    method: &str,
) -> Result<(u64, usize, AssemblyOccurrenceRecipe), Error> {
    let owner = active_assembly(files, method)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let records = session
        .snapshot()
        .assembly
        .as_deref()
        .ok_or_else(|| Error(format!("{method}: document {owner} is not an assembly")))?;
    let ordinal = records
        .iter()
        .position(|row| row.session_id == id)
        .ok_or_else(|| {
            Error(format!(
                "{method}: no occurrence with id {id} in the assembly"
            ))
        })?;
    Ok((owner, ordinal, records[ordinal].clone()))
}

pub(crate) fn commit_occurrence<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: u64,
    ordinal: usize,
    candidate: AssemblyOccurrenceRecipe,
    label: &str,
) -> Result<(), Error> {
    files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run(label, |snapshot, _| {
            let row = snapshot
                .assembly
                .as_mut()
                .and_then(|rows| rows.get_mut(ordinal))
                .filter(|row| row.session_id == candidate.session_id)
                .ok_or_else(|| {
                    Error(format!(
                        "assembly {owner} index {ordinal}: expected occurrence {}",
                        candidate.session_id
                    ))
                })?;
            *row = candidate;
            Ok::<(), Error>(())
        })
        .map_err(|cause| Error(cause.to_string()))
}

pub(super) fn next_occurrence_id(
    rows: &[AssemblyOccurrenceRecipe],
    ids: &mut oblikovati_model::history::RecipeReservations<'_>,
) -> Result<u64, Error> {
    let max_existing = rows.iter().map(|r| r.session_id).max().unwrap_or(0);
    let mut id = ids
        .allocate_occurrence()
        .map_err(|cause| Error(cause.to_string()))?;
    while id <= max_existing {
        id = ids
            .allocate_occurrence()
            .map_err(|cause| Error(cause.to_string()))?;
    }
    Ok(id)
}
