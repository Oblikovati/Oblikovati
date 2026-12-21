// SPDX-License-Identifier: GPL-2.0-only
//! Typed domain model, validation, and solver support for assembly constraints.
pub mod constraint_set;
pub(crate) mod entity_ref;
pub mod reference;
pub mod solver;
#[cfg(test)]
mod tests;

pub use reference::{AssemblyConstraintRef, UcsFrame, is_reference_accepted};
use serde::{Deserialize, Serialize};

/// Top-level tab in the Place / Edit Constraint dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssemblyConstraintTab {
    #[default]
    Assembly,
    Motion,
    Transitional,
    ConstraintSet,
}

/// Unit kind for a constraint's primary numeric parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssemblyConstraintUnit {
    Millimeters,
    Degrees,
    Unitless,
    None,
}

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

impl AssemblyDriveSettings {
    /// Build default Drive bounds for an initial constraint value (`start = value`, `end = value + 10`).
    /// Example: `AssemblyDriveSettings::for_value(5.0)`.
    pub fn for_value(value: f64) -> Self {
        Self {
            start: value,
            end: value + 10.0,
            ..Self::default()
        }
    }
}

/// Assembly-level work plane offset from an assembly origin plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssemblyWorkPlane {
    pub name: String,
    pub base_plane: String,
    pub offset_mm: f64,
}

/// Which numeric input failed limit range validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitViolationField {
    Value,
    Minimum,
    Maximum,
}

/// Validate a constraint value and its enabled limits.
/// Example: `validate_limits(40.0, &limits)`.
pub fn validate_limits(
    value: f64,
    limits: &AssemblyRelationshipLimits,
) -> Result<(), LimitViolationField> {
    if limits.min_enabled && limits.max_enabled && limits.min_value > limits.max_value {
        return Err(LimitViolationField::Minimum);
    }
    if limits.use_resting {
        if limits.min_enabled && value < limits.min_value {
            return Err(LimitViolationField::Value);
        }
        if limits.max_enabled && value > limits.max_value {
            return Err(LimitViolationField::Value);
        }
    }
    Ok(())
}

/// Validate limits when the user specifically edited Maximum or Minimum.
/// Example: `validate_limits_with_focus(40.0, &limits, Some(LimitViolationField::Maximum))`.
pub fn validate_limits_with_focus(
    value: f64,
    limits: &AssemblyRelationshipLimits,
    edited: Option<LimitViolationField>,
) -> Result<(), LimitViolationField> {
    if limits.min_enabled && limits.max_enabled && limits.min_value > limits.max_value {
        return Err(match edited {
            Some(LimitViolationField::Maximum) => LimitViolationField::Maximum,
            _ => LimitViolationField::Minimum,
        });
    }
    validate_limits(value, limits)
}

/// Parse a user-entered constraint expression with optional unit suffix.
/// Example: `parse_constraint_expression("30 deg", AssemblyConstraintUnit::Degrees)`.
pub fn parse_constraint_expression(
    text: &str,
    unit: AssemblyConstraintUnit,
) -> Result<f64, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(format!(
            "expression {text:?}: expected a numeric value for {unit:?}"
        ));
    }
    let stripped = match unit {
        AssemblyConstraintUnit::Millimeters => trimmed.strip_suffix("mm").unwrap_or(trimmed).trim(),
        AssemblyConstraintUnit::Degrees => trimmed
            .strip_suffix("degrees")
            .or_else(|| trimmed.strip_suffix("deg"))
            .or_else(|| trimmed.strip_suffix('°'))
            .unwrap_or(trimmed)
            .trim(),
        AssemblyConstraintUnit::Unitless => trimmed.strip_suffix("ul").unwrap_or(trimmed).trim(),
        AssemblyConstraintUnit::None => trimmed,
    };
    let parsed: f64 = stripped.parse().map_err(|_| {
        format!("expression {text:?}: cannot be evaluated as a finite {unit:?} value")
    })?;
    if !parsed.is_finite() {
        return Err(format!("expression {text:?}: expected a finite number"));
    }
    Ok(parsed)
}

/// Format a constraint parameter value with its canonical unit suffix.
/// Example: `format_constraint_value(5.0, AssemblyConstraintUnit::Millimeters)`.
pub fn format_constraint_value(value: f64, unit: AssemblyConstraintUnit) -> String {
    let clean = if value.abs() < crate::tolerances::ZERO_NORM_TOL {
        0.0
    } else {
        value
    };
    match unit {
        AssemblyConstraintUnit::Millimeters => format!("{clean:.3} mm"),
        AssemblyConstraintUnit::Degrees => format!("{clean:.3} deg"),
        AssemblyConstraintUnit::Unitless => format!("{clean:.3} ul"),
        AssemblyConstraintUnit::None => String::new(),
    }
}

/// Determine the parameter unit for a given `(tab, type_index)` pair.
/// Example: `constraint_unit(AssemblyConstraintTab::Assembly, 1)`.
pub fn constraint_unit(tab: AssemblyConstraintTab, type_index: u8) -> AssemblyConstraintUnit {
    match (tab, type_index) {
        (AssemblyConstraintTab::Assembly, 0 | 2 | 3) => AssemblyConstraintUnit::Millimeters,
        (AssemblyConstraintTab::Assembly, 1) => AssemblyConstraintUnit::Degrees,
        (AssemblyConstraintTab::Motion, 0) => AssemblyConstraintUnit::Unitless,
        (AssemblyConstraintTab::Motion, 1) => AssemblyConstraintUnit::Millimeters,
        _ => AssemblyConstraintUnit::None,
    }
}
