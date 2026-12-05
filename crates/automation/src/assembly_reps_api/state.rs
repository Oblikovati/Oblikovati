// SPDX-License-Identifier: GPL-2.0-only
//! Persisted state for assembly features, representations, contact sets, and DS joints.

use crate::assembly_api::state::StoredGeomRef;
use oblikovati_api::{
    Error,
    types::SectionPlane,
    wire::{AssemblyFeatureInfo, DSDOFInfo, DSJointInfo, FeatureScalar},
};
use oblikovati_model::{
    history::DocumentSnapshot,
    resource::{DocumentResource, ResourceContents},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const ASSEMBLY_REPS_STATE_KEY: &str = "__oblikovati_assembly_reps_state__";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct AssemblyRepsState {
    pub next_feature_id: u64,
    pub features: Vec<StoredAssemblyFeature>,
    pub next_rep_id: u64,
    pub design_views: Vec<StoredDesignView>,
    pub positionals: Vec<StoredPositional>,
    pub lods: Vec<StoredLod>,
    pub contact_enabled: bool,
    pub next_contact_set_id: u64,
    pub contact_sets: Vec<StoredContactSet>,
    pub next_ds_joint_id: u64,
    pub ds_joints: Vec<StoredDsJoint>,
}

impl Default for AssemblyRepsState {
    fn default() -> Self {
        Self {
            next_feature_id: 1,
            features: Vec::new(),
            next_rep_id: 1,
            design_views: Vec::new(),
            positionals: Vec::new(),
            lods: Vec::new(),
            contact_enabled: false,
            next_contact_set_id: 1,
            contact_sets: Vec::new(),
            next_ds_joint_id: 1,
            ds_joints: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredScalar {
    pub index: i64,
    pub label: String,
    pub unit: String,
    pub value: f64,
    pub integer: bool,
}

impl StoredScalar {
    pub(super) fn to_wire(&self) -> FeatureScalar {
        FeatureScalar {
            index: self.index,
            label: self.label.clone(),
            unit: self.unit.clone(),
            value: self.value,
            integer: self.integer,
            expression: String::new(),
            parameter_id: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredAssemblyFeature {
    pub id: u64,
    pub kind: String,
    pub name: String,
    pub suppressed: bool,
    pub health: String,
    pub participants: Vec<u64>,
    pub participant_paths: Vec<Vec<String>>,
    pub scalars: Vec<StoredScalar>,
}

impl StoredAssemblyFeature {
    pub(super) fn to_wire(&self) -> AssemblyFeatureInfo {
        let participants = if self.participants.is_empty() {
            None
        } else {
            Some(self.participants.clone())
        };
        let participant_paths = if self.participant_paths.is_empty() {
            None
        } else {
            Some(
                self.participant_paths
                    .iter()
                    .map(|p| Some(p.clone()))
                    .collect(),
            )
        };
        let scalars = if self.scalars.is_empty() {
            None
        } else {
            Some(self.scalars.iter().map(StoredScalar::to_wire).collect())
        };
        AssemblyFeatureInfo {
            id: self.id,
            kind: self.kind.clone(),
            name: self.name.clone(),
            suppressed: self.suppressed,
            health: self.health.clone(),
            participants,
            participant_paths,
            scalars,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredDesignView {
    pub id: u64,
    pub name: String,
    pub active: bool,
    pub hidden: BTreeSet<String>,
    pub appearance: BTreeMap<String, String>,
    pub sections: Vec<SectionPlane>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredPositional {
    pub id: u64,
    pub name: String,
    pub active: bool,
    pub constraint_values: BTreeMap<u64, f64>,
    pub joint_values: BTreeMap<u64, f64>,
    pub flexible: BTreeMap<String, bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredLod {
    pub id: u64,
    pub name: String,
    pub active: bool,
    pub suppressed: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredContactSet {
    pub id: u64,
    pub name: String,
    pub members: Vec<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredDsDof {
    pub rotational: bool,
    pub imposed_motion: String,
    pub value: f64,
}

impl StoredDsDof {
    pub(super) fn to_wire(&self) -> DSDOFInfo {
        DSDOFInfo {
            rotational: self.rotational,
            imposed_motion: self.imposed_motion.clone(),
            value: self.value,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct StoredDsJoint {
    pub id: u64,
    pub kind: String,
    pub name: String,
    pub a: StoredGeomRef,
    pub b: StoredGeomRef,
    pub dofs: Vec<StoredDsDof>,
}

impl StoredDsJoint {
    pub(super) fn to_wire(&self) -> DSJointInfo {
        DSJointInfo {
            id: self.id,
            type_: self.kind.clone(),
            name: self.name.clone(),
            a: self.a.to_wire(),
            b: self.b.to_wire(),
            degrees_of_freedom: Some(self.dofs.iter().map(StoredDsDof::to_wire).collect()),
        }
    }
}

pub(super) fn read_reps_state(snapshot: &DocumentSnapshot) -> Result<AssemblyRepsState, Error> {
    let Some(resource) = snapshot.resources.get(ASSEMBLY_REPS_STATE_KEY) else {
        return Ok(AssemblyRepsState::default());
    };
    let ResourceContents::Utf8(json) = &resource.contents else {
        return Err(Error(
            "assembly reps state resource: expected UTF-8 JSON".into(),
        ));
    };
    serde_json::from_str(json)
        .map_err(|cause| Error(format!("decode assembly reps state: {cause}")))
}

pub(super) fn write_reps_state(
    snapshot: &mut DocumentSnapshot,
    state: &AssemblyRepsState,
) -> Result<(), Error> {
    let json = serde_json::to_string(state)
        .map_err(|cause| Error(format!("encode assembly reps state: {cause}")))?;
    snapshot.resources.insert(
        ASSEMBLY_REPS_STATE_KEY.into(),
        DocumentResource {
            kind: "OblikovatiAssemblyRepsState".into(),
            origin: String::new(),
            contents: ResourceContents::Utf8(json),
        },
    );
    Ok(())
}
