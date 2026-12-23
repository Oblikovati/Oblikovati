// SPDX-License-Identifier: GPL-2.0-only
//! Typed domain model for Assembly Joints (Place/Edit Joint, Limits, Drive, Modify, and Conflicts).
use crate::assembly::{AssemblyRelationshipKind, AssemblyRelationshipRecipe};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// All selectable joint types in canonical dropdown order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssemblyJointType {
    #[default]
    Automatic,
    Rigid,
    Rotational,
    Slider,
    Cylindrical,
    Planar,
    Ball,
}

impl AssemblyJointType {
    /// Convert from a persisted `AssemblyRelationshipKind`.
    pub fn from_kind(kind: AssemblyRelationshipKind) -> Option<Self> {
        match kind {
            AssemblyRelationshipKind::Rigid => Some(Self::Rigid),
            AssemblyRelationshipKind::Rotational => Some(Self::Rotational),
            AssemblyRelationshipKind::Slider => Some(Self::Slider),
            AssemblyRelationshipKind::Cylindrical => Some(Self::Cylindrical),
            AssemblyRelationshipKind::Planar => Some(Self::Planar),
            AssemblyRelationshipKind::Ball => Some(Self::Ball),
            _ => None,
        }
    }

    /// Whether the Angular Limits section is active for this joint type.
    pub fn supports_angular_limits(self) -> bool {
        matches!(self, Self::Rotational | Self::Cylindrical)
    }

    /// Whether the Linear Limits section is active for this joint type.
    pub fn supports_linear_limits(self) -> bool {
        matches!(self, Self::Slider | Self::Cylindrical)
    }
}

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

impl JointOriginRef {
    /// Construct a corner origin on `occurrence` at `local_point` (mm) with default +Z normal.
    pub fn corner(occurrence: impl Into<String>, local_point: [f64; 3]) -> Self {
        let occ = occurrence.into();
        let label = format!(
            "{occ}: ({:.0}, {:.0}, {:.0}) mm",
            local_point[0], local_point[1], local_point[2]
        );
        Self {
            occurrence: occ,
            label,
            local_point,
            normal: [0.0, 0.0, 1.0],
            x_axis: [1.0, 0.0, 0.0],
        }
    }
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

impl AssemblyJointLimits {
    /// Whether any angular or linear limit endpoint is enabled.
    pub fn any_enabled(&self) -> bool {
        self.angular_start_enabled
            || self.angular_end_enabled
            || self.linear_start_enabled
            || self.linear_end_enabled
    }

    /// Check whether `deg` falls inside the enabled angular limit range.
    pub fn is_angular_within_limits(&self, deg: f64) -> bool {
        if !(self.angular_start_enabled && self.angular_end_enabled) {
            return true;
        }
        let lo = self.angular_start_deg.min(self.angular_end_deg) - crate::tolerances::LIMIT_TOL;
        let hi = self.angular_start_deg.max(self.angular_end_deg) + crate::tolerances::LIMIT_TOL;
        deg >= lo && deg <= hi
    }

    /// Apply commit-time normalization for `kind` matching Inventor's joint limits behavior.
    pub fn normalize_on_commit(&mut self, kind: AssemblyRelationshipKind) {
        let jt = AssemblyJointType::from_kind(kind).unwrap_or(AssemblyJointType::Rigid);
        if !jt.supports_angular_limits() {
            self.angular_start_enabled = false;
            self.angular_end_enabled = false;
            self.angular_start_deg = 0.0;
            self.angular_end_deg = 0.0;
        } else if self.angular_start_enabled && self.angular_end_enabled {
            let lo = self.angular_start_deg.min(self.angular_end_deg);
            let hi = self.angular_start_deg.max(self.angular_end_deg);
            let was_outside = self.angular_current_deg < lo - crate::tolerances::LIMIT_TOL
                || self.angular_current_deg > hi + crate::tolerances::LIMIT_TOL;
            self.angular_current_deg = self.angular_current_deg.clamp(lo, hi);
            if was_outside
                && kind == AssemblyRelationshipKind::Cylindrical
                && !self.linear_start_enabled
                && self.linear_end_enabled
                && (self.linear_current_mm - self.linear_end_mm).abs()
                    < crate::tolerances::LIMIT_TOL
            {
                self.linear_current_mm = 0.0;
            }
        } else {
            self.angular_start_deg = 0.0;
            self.angular_end_deg = 0.0;
        }

        if !jt.supports_linear_limits() {
            self.linear_start_enabled = false;
            self.linear_end_enabled = false;
            self.linear_start_mm = 0.0;
            self.linear_end_mm = 0.0;
        } else {
            if !self.linear_start_enabled {
                self.linear_start_mm = 0.0;
            }
            if !self.linear_end_enabled {
                self.linear_end_mm = 0.0;
            }
            if self.linear_start_enabled && self.linear_end_enabled {
                let lo = self.linear_start_mm.min(self.linear_end_mm);
                let hi = self.linear_start_mm.max(self.linear_end_mm);
                self.linear_current_mm = self.linear_current_mm.clamp(lo, hi);
            }
        }
    }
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

/// Format a joint browser label with optional gap and `(+/-)` limit marker.
pub fn format_joint_browser_label(recipe: &AssemblyRelationshipRecipe) -> String {
    let has_limits = recipe
        .joint
        .as_ref()
        .is_some_and(|j| j.limits.any_enabled())
        || recipe.limits.any_enabled();
    let has_gap = recipe.offset.abs() > crate::tolerances::LIMIT_TOL;
    match (has_gap, has_limits) {
        (true, true) => format!("{} ({}, +/-)", recipe.name, format_joint_mm(recipe.offset)),
        (true, false) => format!("{} ({})", recipe.name, format_joint_mm(recipe.offset)),
        (false, true) => format!("{} (+/-)", recipe.name),
        (false, false) => recipe.name.clone(),
    }
}

/// Format a millimeter value with 3 decimal places (`0.000 mm`).
pub fn format_joint_mm(value: f64) -> String {
    let clean = if value.abs() < crate::tolerances::ZERO_NORM_TOL {
        0.0
    } else {
        value
    };
    format!("{clean:.3} mm")
}
