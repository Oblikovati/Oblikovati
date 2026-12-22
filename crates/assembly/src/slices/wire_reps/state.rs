// SPDX-License-Identifier: GPL-2.0-only
//! Persisted state for representations, contact sets, and DS joints (#4308).

use oblikovati_api::{
    types::SectionPlane,
    wire::{ConstraintGeomRef, DSDOFInfo, DSJointInfo},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Persisted geometry reference pairing an occurrence ID with its topology entity key.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredGeomRef {
    pub occurrence: u64,
    pub entity: String,
}

impl StoredGeomRef {
    pub(super) fn from_wire(r: &ConstraintGeomRef) -> Self {
        Self {
            occurrence: r.occurrence,
            entity: r.entity.clone(),
        }
    }

    pub(super) fn to_wire(&self) -> ConstraintGeomRef {
        ConstraintGeomRef {
            occurrence: self.occurrence,
            entity: self.entity.clone(),
        }
    }
}

/// Complete document-scoped state for Wave 3B reps, contact sets, and DS joints.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct AssemblyRepsState {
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
pub(crate) struct StoredDesignView {
    pub id: u64,
    pub name: String,
    pub active: bool,
    pub hidden: BTreeSet<String>,
    pub appearance: BTreeMap<String, String>,
    pub sections: Vec<SectionPlane>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredPositional {
    pub id: u64,
    pub name: String,
    pub active: bool,
    pub constraint_values: BTreeMap<u64, f64>,
    pub joint_values: BTreeMap<u64, f64>,
    pub flexible: BTreeMap<String, bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredLod {
    pub id: u64,
    pub name: String,
    pub active: bool,
    pub suppressed: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredContactSet {
    pub id: u64,
    pub name: String,
    pub members: Vec<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct StoredDsDof {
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
pub(crate) struct StoredDsJoint {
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
