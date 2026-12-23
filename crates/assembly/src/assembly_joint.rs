// SPDX-License-Identifier: GPL-2.0-only
//! Typed domain model for Assembly Joints (Place/Edit Joint, Limits, Drive, Modify, and Conflicts).
use serde::{Deserialize, Serialize};

/// Selected origin point and local frame on a component occurrence.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct JointOriginRef {
    pub occurrence: String,
    pub label: String,
    pub local_point: [f64; 3],
    pub normal: [f64; 3],
    pub x_axis: [f64; 3],
}

/// Angular and linear motion limits stored on an assembly joint.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AssemblyJointLimits {
    pub angular_start_enabled: bool,
    pub angular_start_deg: f64,
    pub angular_end_enabled: bool,
    pub angular_end_deg: f64,
    pub angular_current_deg: f64,
    pub linear_start_enabled: bool,
    pub linear_start_mm: f64,
    pub linear_end_enabled: bool,
    pub linear_end_mm: f64,
    pub linear_current_mm: f64,
}

/// Persisted in-session Drive range overrides for a joint's angular and linear parameters.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AssemblyJointDriveMemory {
    pub angular_start_deg: Option<f64>,
    pub angular_end_deg: Option<f64>,
    pub linear_start_mm: Option<f64>,
    pub linear_end_mm: Option<f64>,
}

/// Joint-specific metadata attached to an `AssemblyRelationshipRecipe`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AssemblyJointRecipe {
    pub first_origin: Option<JointOriginRef>,
    pub second_origin: Option<JointOriginRef>,
    pub connect_flip: bool,
    pub align_flip: bool,
    pub locked: bool,
    pub protected: bool,
    pub limits: AssemblyJointLimits,
    #[serde(skip)]
    pub drive_memory: AssemblyJointDriveMemory,
}
