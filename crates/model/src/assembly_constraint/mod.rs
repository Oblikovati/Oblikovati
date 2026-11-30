// SPDX-License-Identifier: GPL-2.0-only
//! Typed domain model, validation, and solver support for assembly constraints.
pub mod solver;
#[cfg(test)]
mod tests;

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

/// Typed geometry reference accepted by assembly constraints.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssemblyConstraintRef {
    AssemblyOriginPlane(String),
    AssemblyOriginAxis(String),
    AssemblyOriginCenterPoint,
    AssemblyWorkPlane {
        name: String,
        offset_mm: f64,
    },
    OccurrenceOriginPlane {
        occurrence: String,
        plane: String,
    },
    OccurrenceOriginAxis {
        occurrence: String,
        axis: String,
    },
    OccurrenceOriginCenterPoint {
        occurrence: String,
    },
    OccurrencePlanarFace {
        occurrence: String,
        face_id: String,
        normal: [f64; 3],
        origin: [f64; 3],
    },
    OccurrenceCurvedFace {
        occurrence: String,
        face_id: String,
        axis: [f64; 3],
        center: [f64; 3],
        radius: f64,
    },
    OccurrenceCircularEdge {
        occurrence: String,
        edge_id: String,
        center: [f64; 3],
        axis: [f64; 3],
        radius: f64,
    },
    OccurrenceStraightEdge {
        occurrence: String,
        edge_id: String,
        start: [f64; 3],
        end: [f64; 3],
    },
}

impl AssemblyConstraintRef {
    /// Name of the referenced occurrence, or `None` for assembly-root geometry.
    /// Example: `reference.occurrence_name()`.
    pub fn occurrence_name(&self) -> Option<&str> {
        match self {
            Self::AssemblyOriginPlane(_)
            | Self::AssemblyOriginAxis(_)
            | Self::AssemblyOriginCenterPoint
            | Self::AssemblyWorkPlane { .. } => None,
            Self::OccurrenceOriginPlane { occurrence, .. }
            | Self::OccurrenceOriginAxis { occurrence, .. }
            | Self::OccurrenceOriginCenterPoint { occurrence }
            | Self::OccurrencePlanarFace { occurrence, .. }
            | Self::OccurrenceCurvedFace { occurrence, .. }
            | Self::OccurrenceCircularEdge { occurrence, .. }
            | Self::OccurrenceStraightEdge { occurrence, .. } => Some(occurrence.as_str()),
        }
    }

    /// Short display label for browser and inspector summaries.
    /// Example: `reference.summary_label()`.
    pub fn summary_label(&self) -> String {
        match self {
            Self::AssemblyOriginPlane(plane) => format!("Assembly {plane}"),
            Self::AssemblyOriginAxis(axis) => format!("Assembly {axis}"),
            Self::AssemblyOriginCenterPoint => "Assembly Center Point".into(),
            Self::AssemblyWorkPlane { name, .. } => name.clone(),
            Self::OccurrenceOriginPlane { occurrence, plane } => format!("{occurrence} {plane}"),
            Self::OccurrenceOriginAxis { occurrence, axis } => format!("{occurrence} {axis}"),
            Self::OccurrenceOriginCenterPoint { occurrence } => {
                format!("{occurrence} Center Point")
            }
            Self::OccurrencePlanarFace {
                occurrence,
                face_id,
                ..
            }
            | Self::OccurrenceCurvedFace {
                occurrence,
                face_id,
                ..
            } => format!("{occurrence} {face_id}"),
            Self::OccurrenceCircularEdge {
                occurrence,
                edge_id,
                ..
            }
            | Self::OccurrenceStraightEdge {
                occurrence,
                edge_id,
                ..
            } => format!("{occurrence} {edge_id}"),
        }
    }

    /// Whether this reference is a plane (origin, work, or planar face).
    pub fn is_planar(&self) -> bool {
        matches!(
            self,
            Self::AssemblyOriginPlane(_)
                | Self::AssemblyWorkPlane { .. }
                | Self::OccurrenceOriginPlane { .. }
                | Self::OccurrencePlanarFace { .. }
        )
    }

    /// Whether this reference is an axis or straight edge vector.
    pub fn is_linear_vector(&self) -> bool {
        matches!(
            self,
            Self::AssemblyOriginAxis(_)
                | Self::OccurrenceOriginAxis { .. }
                | Self::OccurrenceStraightEdge { .. }
        )
    }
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
    let clean = if value.abs() < 1e-9 { 0.0 } else { value };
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

/// Whether a candidate reference is accepted for the given constraint type and selector slot.
/// Example: `is_reference_accepted(AssemblyConstraintTab::Assembly, 0, 0, 0, None, &candidate, false)`.
pub fn is_reference_accepted(
    tab: AssemblyConstraintTab,
    type_index: u8,
    solution: u8,
    selector_index: u8,
    first_ref: Option<&AssemblyConstraintRef>,
    candidate: &AssemblyConstraintRef,
    suppressed_edit: bool,
) -> bool {
    match (tab, type_index) {
        (AssemblyConstraintTab::Assembly, 0) => {
            if !candidate.is_planar() {
                return false;
            }
            if selector_index == 1
                && let Some(first) = first_ref
                && first.occurrence_name() == candidate.occurrence_name()
            {
                return false;
            }
            true
        }
        (AssemblyConstraintTab::Assembly, 1) => match selector_index {
            0 => candidate.is_planar(),
            1 => {
                candidate.is_planar()
                    && first_ref.is_none_or(|f| f.occurrence_name() != candidate.occurrence_name())
            }
            2 => solution == 2 && candidate.is_linear_vector(),
            _ => false,
        },
        (AssemblyConstraintTab::Assembly, 2) => match selector_index {
            0 => matches!(
                candidate,
                AssemblyConstraintRef::AssemblyOriginPlane(_)
                    | AssemblyConstraintRef::OccurrenceOriginPlane { .. }
                    | AssemblyConstraintRef::OccurrencePlanarFace { .. }
                    | AssemblyConstraintRef::OccurrenceCurvedFace { .. }
            ),
            1 => {
                let Some(first) = first_ref else {
                    return false;
                };
                if first.occurrence_name() == candidate.occurrence_name() {
                    return false;
                }
                let first_is_curved =
                    matches!(first, AssemblyConstraintRef::OccurrenceCurvedFace { .. });
                let cand_is_curved = matches!(
                    candidate,
                    AssemblyConstraintRef::OccurrenceCurvedFace { .. }
                );
                (first_is_curved && candidate.is_planar())
                    || (first.is_planar() && cand_is_curved)
                    || (first_is_curved && cand_is_curved)
            }
            _ => false,
        },
        (AssemblyConstraintTab::Assembly, 3) => {
            let valid = matches!(
                candidate,
                AssemblyConstraintRef::OccurrenceCircularEdge { .. }
                    | AssemblyConstraintRef::AssemblyOriginAxis(_)
                    | AssemblyConstraintRef::OccurrenceOriginAxis { .. }
            );
            if !valid {
                return false;
            }
            if selector_index == 1
                && let Some(first) = first_ref
                && first.occurrence_name() == candidate.occurrence_name()
            {
                return false;
            }
            true
        }
        (AssemblyConstraintTab::Assembly, 4) => candidate.is_planar(),
        (AssemblyConstraintTab::Motion, 0 | 1) => {
            let valid = matches!(
                candidate,
                AssemblyConstraintRef::AssemblyOriginAxis(_)
                    | AssemblyConstraintRef::OccurrenceOriginAxis { .. }
                    | AssemblyConstraintRef::OccurrenceCurvedFace { .. }
            );
            if !valid {
                return false;
            }
            if selector_index == 1
                && let Some(first) = first_ref
                && first.occurrence_name() == candidate.occurrence_name()
            {
                return false;
            }
            true
        }
        (AssemblyConstraintTab::Transitional, _) => match selector_index {
            0 => matches!(
                candidate,
                AssemblyConstraintRef::OccurrenceCurvedFace { .. }
                    | AssemblyConstraintRef::OccurrenceCircularEdge { .. }
            ),
            1 => {
                let is_curved = matches!(
                    candidate,
                    AssemblyConstraintRef::OccurrenceCurvedFace { .. }
                        | AssemblyConstraintRef::OccurrenceCircularEdge { .. }
                );
                let is_replacement_planar = suppressed_edit
                    && matches!(
                        candidate,
                        AssemblyConstraintRef::OccurrencePlanarFace { .. }
                    );
                (is_curved || is_replacement_planar)
                    && first_ref.is_none_or(|f| f.occurrence_name() != candidate.occurrence_name())
            }
            _ => false,
        },
        (AssemblyConstraintTab::ConstraintSet, _) => false,
        _ => false,
    }
}
