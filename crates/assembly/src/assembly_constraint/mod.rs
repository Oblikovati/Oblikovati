// SPDX-License-Identifier: GPL-2.0-only
//! Typed domain model, validation, and solver support for assembly constraints.
pub(crate) mod entity_ref;
pub mod reference;
pub mod solver;
#[cfg(test)]
mod tests;

pub use reference::AssemblyConstraintRef;
use serde::{Deserialize, Serialize};

/// Optional limit bounds and resting-position flag on an assembly relationship.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AssemblyRelationshipLimits {
    pub use_resting: bool,
    pub max_enabled: bool,
    pub max_value: f64,
    pub min_enabled: bool,
    pub min_value: f64,
}

impl AssemblyRelationshipLimits {
    /// Whether either limit endpoint is active.
    /// Example: `limits.any_enabled()`.
    pub fn any_enabled(&self) -> bool {
        self.max_enabled || self.min_enabled
    }

    /// Whether all fields are at their default zero/unchecked state.
    pub fn is_default(&self) -> bool {
        !self.use_resting
            && !self.max_enabled
            && !self.min_enabled
            && self.max_value == 0.0
            && self.min_value == 0.0
    }
}

/// Increment mode inside the Drive dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DriveIncrementMode {
    #[default]
    AmountOfValue,
    TotalSteps,
}

/// Repetition mode inside the Drive dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DriveRepetitionMode {
    #[default]
    StartEnd,
    StartEndStart,
}

/// Persisted or session Drive settings remembered per relationship.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AssemblyDriveSettings {
    pub start: f64,
    pub end: f64,
    pub pause_delay_s: f64,
    pub minimize_during_recording: bool,
    pub drive_adaptivity: bool,
    pub collision_detection: bool,
    pub increment_mode: DriveIncrementMode,
    pub increment_value: f64,
    pub increment_steps: u32,
    pub repetition_mode: DriveRepetitionMode,
    pub avi_rate: u32,
}

impl Default for AssemblyDriveSettings {
    fn default() -> Self {
        Self {
            start: 0.0,
            end: 10.0,
            pause_delay_s: 0.0,
            minimize_during_recording: true,
            drive_adaptivity: false,
            collision_detection: false,
            increment_mode: DriveIncrementMode::AmountOfValue,
            increment_value: 1.0,
            increment_steps: 10,
            repetition_mode: DriveRepetitionMode::StartEnd,
            avi_rate: 10,
        }
    }
}
