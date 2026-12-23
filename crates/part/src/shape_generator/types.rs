// SPDX-License-Identifier: GPL-2.0-only
//! Shape Generator study types, settings, constraints, loads, and results (#3918).
use serde::{Deserialize, Serialize};

/// Mass target strategy for topology optimization.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MassTargetMode {
    #[default]
    ReduceByPercent,
    TargetMass,
}

/// Core Shape Generator study settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeGeneratorSettings {
    #[serde(default)]
    pub target_mode: MassTargetMode,
    #[serde(default = "default_reduction_percent")]
    pub target_reduction_percent: f64,
    #[serde(default = "default_target_mass_kg")]
    pub target_mass_kg: f64,
    #[serde(default)]
    pub minimum_member_size_enabled: bool,
    #[serde(default)]
    pub minimum_member_size_mm: f64,
    #[serde(default = "default_mesh_resolution")]
    pub mesh_resolution_percent: f64,
}

fn default_reduction_percent() -> f64 {
    60.0
}

fn default_target_mass_kg() -> f64 {
    0.050
}

fn default_mesh_resolution() -> f64 {
    50.0
}

impl Default for ShapeGeneratorSettings {
    fn default() -> Self {
        Self {
            target_mode: MassTargetMode::ReduceByPercent,
            target_reduction_percent: default_reduction_percent(),
            target_mass_kg: default_target_mass_kg(),
            minimum_member_size_enabled: false,
            minimum_member_size_mm: 0.0,
            mesh_resolution_percent: default_mesh_resolution(),
        }
    }
}

impl ShapeGeneratorSettings {
    /// Returns true when minimum member size is checked with a non-positive value.
    /// Example: `assert!(settings.minimum_member_size_invalid());`
    pub fn minimum_member_size_invalid(&self) -> bool {
        self.minimum_member_size_enabled
            && (!self.minimum_member_size_mm.is_finite() || self.minimum_member_size_mm <= 0.0)
    }
}

/// Mesh generation controls for a Shape Generator study.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeGeneratorMeshSettings {
    #[serde(default = "default_avg_element_size")]
    pub average_element_size: f64,
    #[serde(default = "default_min_element_size")]
    pub minimum_element_size: f64,
    #[serde(default = "default_grading_factor")]
    pub grading_factor: f64,
    #[serde(default = "default_max_turn_angle")]
    pub maximum_turn_angle_deg: f64,
}

fn default_avg_element_size() -> f64 {
    0.100
}
fn default_min_element_size() -> f64 {
    0.200
}
fn default_grading_factor() -> f64 {
    1.500
}
fn default_max_turn_angle() -> f64 {
    60.0
}

impl Default for ShapeGeneratorMeshSettings {
    fn default() -> Self {
        Self {
            average_element_size: default_avg_element_size(),
            minimum_element_size: default_min_element_size(),
            grading_factor: default_grading_factor(),
            maximum_turn_angle_deg: default_max_turn_angle(),
        }
    }
}

/// Shape kind for a preserved region volume.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PreserveRegionShape {
    #[default]
    Box,
    Cylinder,
}

/// A preserved region excluded from material removal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreserveRegionEntry {
    pub id: u64,
    pub name: String,
    pub shape: PreserveRegionShape,
    pub face_ref: String,
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub radius_mm: f64,
    pub length_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    #[serde(default = "default_true")]
    pub display_glyph: bool,
}

/// A symmetry plane set applied to the optimization domain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymmetryPlaneEntry {
    pub id: u64,
    pub name: String,
    pub origin: [f64; 3],
    pub active_planes: [bool; 3],
    #[serde(default = "default_true")]
    pub display_glyph: bool,
}

fn default_true() -> bool {
    true
}

/// Structural constraint variants supported by Shape Generator.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum StudyConstraintKind {
    Fixed {
        face_ref: String,
        face_center: [f64; 3],
        face_normal: [f64; 3],
    },
    Frictionless {
        face_ref: String,
        face_center: [f64; 3],
        face_normal: [f64; 3],
    },
    Pin {
        face_ref: String,
        face_center: [f64; 3],
        axis: [f64; 3],
        fix_radial: bool,
        fix_axial: bool,
        fix_tangential: bool,
    },
}

/// Named constraint entry in the study browser.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudyConstraint {
    pub id: u64,
    pub name: String,
    pub kind: StudyConstraintKind,
}

impl StudyConstraint {
    /// Returns the constrained face reference if this is a fixed constraint.
    pub fn fixed_face_ref(&self) -> Option<&str> {
        match &self.kind {
            StudyConstraintKind::Fixed { face_ref, .. } => Some(face_ref.as_str()),
            _ => None,
        }
    }
}

/// Structural load variants supported by Shape Generator.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum StudyLoadKind {
    Force {
        face_ref: String,
        face_center: [f64; 3],
        face_normal: [f64; 3],
        magnitude_n: f64,
        use_vector_components: bool,
        components_n: [f64; 3],
        display_glyph: bool,
        glyph_scale: f64,
    },
    Pressure {
        face_ref: String,
        face_center: [f64; 3],
        face_normal: [f64; 3],
        magnitude_mpa: f64,
        display_glyph: bool,
        glyph_scale: f64,
    },
    Gravity {
        direction_edge_ref: String,
        direction: [f64; 3],
        reversed: bool,
        magnitude_mm_s2: f64,
        use_vector_components: bool,
        components_mm_s2: [f64; 3],
        display_glyph: bool,
    },
    Moment {
        face_ref: String,
        face_center: [f64; 3],
        direction_edge_ref: String,
        axis: [f64; 3],
        magnitude_n_mm: f64,
        display_glyph: bool,
        glyph_scale: f64,
    },
    Bearing {
        face_ref: String,
        face_center: [f64; 3],
        axis: [f64; 3],
        magnitude_n: f64,
        display_glyph: bool,
        glyph_scale: f64,
    },
}

/// Named load entry in the study browser.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudyLoad {
    pub id: u64,
    pub name: String,
    pub kind: StudyLoadKind,
}

impl StudyLoad {
    /// Returns the target face reference for face-based loads.
    pub fn face_ref(&self) -> Option<&str> {
        match &self.kind {
            StudyLoadKind::Force { face_ref, .. }
            | StudyLoadKind::Pressure { face_ref, .. }
            | StudyLoadKind::Moment { face_ref, .. }
            | StudyLoadKind::Bearing { face_ref, .. } => Some(face_ref.as_str()),
            StudyLoadKind::Gravity { .. } => None,
        }
    }
}

/// Computed topology optimization summary and promotion state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeGeneratorResult {
    pub original_mass_kg: f64,
    pub new_mass_kg: f64,
    pub mass_reduction_percent: f64,
    pub mesh_vertex_count: usize,
    pub mesh_triangle_count: usize,
    #[serde(default)]
    pub promoted_to_part: bool,
    #[serde(default)]
    pub promoted_name: Option<String>,
}

/// Readiness evaluation shown in the Generate Shape dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyReadiness {
    pub run_enabled: bool,
    pub status: String,
    pub warnings: Vec<String>,
}

/// Result of running Shape Generator optimization.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub enum StudyRunOutcome {
    Solved(ShapeGeneratorResult),
    NoResults { summary: String, warning: String },
}

/// Report content scope.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReportScope {
    #[default]
    Complete,
}

/// Export format for Shape Generator reports.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub enum ReportFormat {
    #[default]
    WebPageSingleFile,
    Pdf,
}

impl ReportFormat {
    /// Returns whether dynamic interactive content is supported for this format.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn supports_dynamic_content(self) -> bool {
        matches!(self, Self::WebPageSingleFile)
    }
}

/// Options for report generation.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub struct ReportOptions {
    pub scope: ReportScope,
    pub format: ReportFormat,
    pub dynamic_content: bool,
    pub include_author: bool,
    pub include_summary: bool,
    pub include_material: bool,
    pub include_mesh: bool,
    pub include_loads_constraints: bool,
    pub include_results: bool,
    pub output_dir: String,
    pub title: String,
}

impl Default for ReportOptions {
    fn default() -> Self {
        Self {
            scope: ReportScope::Complete,
            format: ReportFormat::WebPageSingleFile,
            dynamic_content: true,
            include_author: true,
            include_summary: true,
            include_material: true,
            include_mesh: true,
            include_loads_constraints: true,
            include_results: true,
            output_dir: String::new(),
            title: "Shape Generator Report".into(),
        }
    }
}
