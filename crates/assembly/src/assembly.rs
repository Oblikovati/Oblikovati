// SPDX-License-Identifier: GPL-2.0-only
//! Persisted assembly occurrence definitions without resolved component ownership.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::assembly_constraint::{
    AssemblyConstraintRef, AssemblyConstraintTab, AssemblyConstraintUnit, AssemblyDriveSettings,
    AssemblyRelationshipLimits, format_constraint_value,
};

/// Supported assembly relationship kinds listed in the model browser.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssemblyRelationshipKind {
    Mate,
    #[default]
    Flush,
    Angle,
    Tangent,
    Insert,
    Symmetry,
    Rotation,
    RotationTranslation,
    Transitional,
    Rigid,
    Rotational,
    Slider,
    Cylindrical,
    Planar,
    Ball,
}

impl AssemblyRelationshipKind {
    /// Whether this relationship kind represents an Assembly Joint.
    pub fn is_joint(self) -> bool {
        matches!(
            self,
            Self::Rigid
                | Self::Rotational
                | Self::Slider
                | Self::Cylindrical
                | Self::Planar
                | Self::Ball
        )
    }

    /// Dialog tab and type index corresponding to this relationship kind.
    pub fn dialog_tab_and_type(self) -> (AssemblyConstraintTab, u8) {
        match self {
            Self::Mate
            | Self::Flush
            | Self::Rigid
            | Self::Rotational
            | Self::Slider
            | Self::Cylindrical
            | Self::Planar
            | Self::Ball => (AssemblyConstraintTab::Assembly, 0),
            Self::Angle => (AssemblyConstraintTab::Assembly, 1),
            Self::Tangent => (AssemblyConstraintTab::Assembly, 2),
            Self::Insert => (AssemblyConstraintTab::Assembly, 3),
            Self::Symmetry => (AssemblyConstraintTab::Assembly, 4),
            Self::Rotation => (AssemblyConstraintTab::Motion, 0),
            Self::RotationTranslation => (AssemblyConstraintTab::Motion, 1),
            Self::Transitional => (AssemblyConstraintTab::Transitional, 0),
        }
    }

    /// Parses a stored or wire constraint type name (`"mate"`, `"angle"`, ...),
    /// case-insensitively. Unknown names fall back to `Flush`, the default kind,
    /// so one parser serves both the wire DTO and the legacy automation state.
    ///
    /// # Example
    ///
    /// ```
    /// use oblikovati_assembly::AssemblyRelationshipKind;
    /// assert_eq!(AssemblyRelationshipKind::from_constraint_type_name("Angle"), AssemblyRelationshipKind::Angle);
    /// ```
    pub fn from_constraint_type_name(raw: &str) -> Self {
        match raw.to_ascii_lowercase().as_str() {
            "mate" => Self::Mate,
            "angle" => Self::Angle,
            "tangent" => Self::Tangent,
            "insert" => Self::Insert,
            "symmetry" => Self::Symmetry,
            "rotaterotate" | "rotation" | "motion" => Self::Rotation,
            "rotatetranslate" => Self::RotationTranslation,
            "transitional" => Self::Transitional,
            _ => Self::Flush,
        }
    }

    /// Maps a named constraint solution (`"undirected"`, `"outside"`, `"aligned"`, ...)
    /// to the dialog solution index of this kind. Unknown names select solution 0.
    ///
    /// # Example
    ///
    /// ```
    /// use oblikovati_assembly::AssemblyRelationshipKind;
    /// assert_eq!(AssemblyRelationshipKind::Tangent.solution_index("Outside"), 1);
    /// ```
    pub fn solution_index(self, raw: &str) -> u8 {
        match (self, raw.to_ascii_lowercase().as_str()) {
            (Self::Angle, "undirected") => 1,
            (Self::Angle, "explicit" | "explicit_reference") => 2,
            (Self::Tangent, "outside") => 1,
            (Self::Insert | Self::Mate, "aligned") => 1,
            _ => 0,
        }
    }

    /// Primary parameter unit for this relationship kind.
    pub fn unit(self) -> AssemblyConstraintUnit {
        match self {
            Self::Mate | Self::Flush | Self::Tangent | Self::Insert | Self::RotationTranslation => {
                AssemblyConstraintUnit::Millimeters
            }
            Self::Angle => AssemblyConstraintUnit::Degrees,
            Self::Rotation => AssemblyConstraintUnit::Unitless,
            Self::Symmetry
            | Self::Transitional
            | Self::Rigid
            | Self::Rotational
            | Self::Slider
            | Self::Cylindrical
            | Self::Planar
            | Self::Ball => AssemblyConstraintUnit::None,
        }
    }

    /// Default name prefix when numbering newly created relationships.
    pub fn name_prefix(self) -> &'static str {
        match self {
            Self::Mate => "Mate",
            Self::Flush => "Flush",
            Self::Angle => "Angle",
            Self::Tangent => "Tangent",
            Self::Insert => "Insert",
            Self::Symmetry => "Symmetry",
            Self::Rotation => "Rotation",
            Self::RotationTranslation => "Rotation-Translation",
            Self::Transitional => "Transitional",
            Self::Rigid => "Rigid",
            Self::Rotational => "Rotational",
            Self::Slider => "Slider",
            Self::Cylindrical => "Cylindrical",
            Self::Planar => "Planar",
            Self::Ball => "Ball",
        }
    }
}

/// One authored assembly relationship attached to an occurrence.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct AssemblyRelationshipRecipe {
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub id: u64,
    pub name: String,
    pub kind: AssemblyRelationshipKind,
    pub plane: String,
    pub offset: f64,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub solution: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<AssemblyConstraintRef>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub suppressed: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lock_rotation: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inconsistent: bool,
    #[serde(
        default,
        skip_serializing_if = "AssemblyRelationshipLimits::is_default"
    )]
    pub limits: AssemblyRelationshipLimits,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive_history: Option<AssemblyDriveSettings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<crate::assembly_joint::AssemblyJointRecipe>,
}

fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

fn is_zero_f64(v: &f64) -> bool {
    *v == 0.0
}

impl AssemblyRelationshipRecipe {
    /// Browser display label including value or `+/-` limit marker when applicable.
    /// Example: `recipe.browser_label()`.
    pub fn browser_label(&self) -> String {
        if self.kind.is_joint() {
            return crate::assembly_joint::format_joint_browser_label(self);
        }
        if self.limits.any_enabled() {
            return format!("{} (+/-)", self.name);
        }
        let unit = self.kind.unit();
        if unit == AssemblyConstraintUnit::None {
            return self.name.clone();
        }
        format!(
            "{} ({})",
            self.name,
            format_constraint_value(self.offset, unit)
        )
    }
}

/// One Go-compatible occurrence recipe; example: `AssemblyOccurrenceRecipe::default()`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct AssemblyOccurrenceRecipe {
    /// Session identity; it is assigned on open and is not stored in Go packages.
    #[serde(skip)]
    pub session_id: u64,
    /// Assembly relationships attached to this occurrence; omitted when empty for Go compatibility.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relationships: Vec<AssemblyRelationshipRecipe>,
    pub name: String,
    pub component: String,
    pub transform: Vec<f64>,
    pub suppressed: bool,
    /// Display visibility override; omitted when visible for Go package compatibility.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Disabled state override; omitted when enabled for Go package compatibility.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
    /// Transparent display override; omitted when false for Go package compatibility.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transparent: bool,
    /// Per-occurrence opacity override (0.0 means default); omitted when zero.
    #[serde(default, skip_serializing_if = "is_zero_f64")]
    pub opacity: f64,
    /// Excluded from BOM and mass properties; omitted when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub excluded: bool,
    /// Reference-only occurrence; omitted when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reference: bool,
    /// Member of the assembly contact set; omitted when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub contact_set: bool,
    pub grounded: bool,
    pub adaptive: bool,
    pub flexible: bool,
    pub child_transforms: BTreeMap<String, Vec<f64>>,
    pub substitute: bool,
    pub bom_structure: String,
    #[serde(rename = "virtual")]
    pub virtual_: bool,
    pub virtual_part_number: String,
    pub virtual_description: String,
    pub virtual_structure: String,
}

/// Assign session IDs in saved placement order when an assembly is opened.
/// Example: `assign_open_occurrence_ids(&mut records)?` before creating history.
pub fn assign_open_occurrence_ids(records: &mut [AssemblyOccurrenceRecipe]) -> Result<(), String> {
    if let Some(record) = records.iter().find(|record| record.session_id != 0) {
        return Err(format!(
            "occurrence {:?} session ID {}: expected an unassigned record",
            record.name, record.session_id
        ));
    }
    let count = u64::try_from(records.len()).map_err(|_| {
        format!(
            "occurrence count {}: expected an available session ID",
            records.len()
        )
    })?;
    for (id, record) in (1..=count).zip(records.iter_mut()) {
        record.session_id = id;
    }
    Ok(())
}

impl AssemblyOccurrenceRecipe {
    /// Read the external component reference, if any; example: `occurrence.component_reference()`.
    pub fn component_reference(&self) -> Option<&str> {
        (!self.virtual_ && !self.component.is_empty()).then_some(self.component.as_str())
    }
    /// Validate saved matrices before resolving the component; example: `occurrence.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        validate_cells(&self.name, "transform", &self.transform, true)?;
        for (child, cells) in &self.child_transforms {
            validate_cells(&self.name, &format!("child {child:?}"), cells, false)?;
        }
        Ok(())
    }
    /// Resolve an omitted transform to identity; example: `let matrix = occurrence.placement()?`.
    pub fn placement(&self) -> Result<oblikovati_api::types::Matrix, String> {
        self.validate()?;
        let cells = if self.transform.is_empty() {
            [
                1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
            ]
        } else {
            self.transform
                .as_slice()
                .try_into()
                .expect("validated matrix length")
        };
        Ok(oblikovati_api::types::Matrix { cells })
    }
}

/// Return each external component once, in placement order; example: `component_references(&occurrences)`.
pub fn component_references(records: &[AssemblyOccurrenceRecipe]) -> Vec<&str> {
    let mut seen = std::collections::BTreeSet::new();
    records
        .iter()
        .filter_map(AssemblyOccurrenceRecipe::component_reference)
        .filter(|name| seen.insert(*name))
        .collect()
}
fn validate_cells(
    name: &str,
    field: &str,
    cells: &[f64],
    allow_identity: bool,
) -> Result<(), String> {
    if (cells.len() == 16 || allow_identity && cells.is_empty())
        && cells.iter().all(|v| v.is_finite())
    {
        return Ok(());
    }
    Err(format!(
        "occurrence {name:?} {field} {cells:?}: expected {}finite row-major cells",
        if allow_identity { "zero or 16 " } else { "16 " }
    ))
}

#[cfg(test)]
#[path = "assembly_tests.rs"]
mod tests;
