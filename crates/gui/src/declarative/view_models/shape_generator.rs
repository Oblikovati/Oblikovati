// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs for Shape Generator dialogs and study browser (#4308).

/// Mass target strategy for topology optimization.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMassTargetMode {
    #[default]
    ReduceByPercent,
    TargetMass,
}

/// Core Shape Generator study settings.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiShapeGeneratorSettings {
    pub target_mode: GuiMassTargetMode,
    pub target_reduction_percent: f64,
    pub target_mass_kg: f64,
    pub minimum_member_size_enabled: bool,
    pub minimum_member_size_mm: f64,
    pub mesh_resolution_percent: f64,
}

impl Default for GuiShapeGeneratorSettings {
    fn default() -> Self {
        Self {
            target_mode: GuiMassTargetMode::ReduceByPercent,
            target_reduction_percent: 60.0,
            target_mass_kg: 0.050,
            minimum_member_size_enabled: false,
            minimum_member_size_mm: 0.0,
            mesh_resolution_percent: 50.0,
        }
    }
}

impl GuiShapeGeneratorSettings {
    pub fn minimum_member_size_invalid(&self) -> bool {
        self.minimum_member_size_enabled
            && (!self.minimum_member_size_mm.is_finite() || self.minimum_member_size_mm <= 0.0)
    }
}

/// Mesh generation controls for a Shape Generator study.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiShapeGeneratorMeshSettings {
    pub average_element_size: f64,
    pub minimum_element_size: f64,
    pub grading_factor: f64,
    pub maximum_turn_angle_deg: f64,
}

impl Default for GuiShapeGeneratorMeshSettings {
    fn default() -> Self {
        Self {
            average_element_size: 0.100,
            minimum_element_size: 0.200,
            grading_factor: 1.500,
            maximum_turn_angle_deg: 60.0,
        }
    }
}

/// Shape kind for a preserved region volume.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiPreserveRegionShape {
    #[default]
    Box,
    Cylinder,
}

/// A preserved region excluded from material removal.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiPreserveRegionEntry {
    pub id: u64,
    pub name: String,
    pub shape: GuiPreserveRegionShape,
    pub face_ref: String,
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub radius_mm: f64,
    pub length_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub display_glyph: bool,
}

/// A symmetry plane set applied to the optimization domain.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSymmetryPlaneEntry {
    pub id: u64,
    pub name: String,
    pub origin: [f64; 3],
    pub active_planes: [bool; 3],
    pub display_glyph: bool,
}

/// Structural constraint variants supported by Shape Generator.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiStudyConstraintKind {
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
#[derive(Clone, Debug, PartialEq)]
pub struct GuiStudyConstraint {
    pub id: u64,
    pub name: String,
    pub kind: GuiStudyConstraintKind,
}

/// Structural load variants supported by Shape Generator.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiStudyLoadKind {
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
#[derive(Clone, Debug, PartialEq)]
pub struct GuiStudyLoad {
    pub id: u64,
    pub name: String,
    pub kind: GuiStudyLoadKind,
}

/// Computed topology optimization summary and promotion state.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiShapeGeneratorResult {
    pub original_mass_kg: f64,
    pub new_mass_kg: f64,
    pub mass_reduction_percent: f64,
    pub mesh_vertex_count: usize,
    pub mesh_triangle_count: usize,
    pub promoted_to_part: bool,
    pub promoted_name: Option<String>,
}

/// Readiness evaluation shown in the Generate Shape dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiStudyReadiness {
    pub run_enabled: bool,
    pub status: String,
    pub warnings: Vec<String>,
}

/// Result of running Shape Generator optimization.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiStudyRunOutcome {
    Solved(GuiShapeGeneratorResult),
    NoResults { summary: String, warning: String },
}

/// Report content scope.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiReportScope {
    #[default]
    Complete,
    Custom,
}

/// Export format for Shape Generator reports.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiReportFormat {
    #[default]
    WebPageSingleFile,
    Html,
    Rtf,
    Pdf,
    WordDocument,
}

impl GuiReportFormat {
    pub fn label(self) -> &'static str {
        match self {
            Self::WebPageSingleFile => "Web Page (single file)",
            Self::Html => "HTML",
            Self::Rtf => "RTF",
            Self::Pdf => "PDF",
            Self::WordDocument => "Word Document",
        }
    }

    pub fn supports_dynamic_content(self) -> bool {
        matches!(self, Self::WebPageSingleFile | Self::Html)
    }
}

/// Options for report generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiReportOptions {
    pub scope: GuiReportScope,
    pub format: GuiReportFormat,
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

impl Default for GuiReportOptions {
    fn default() -> Self {
        Self {
            scope: GuiReportScope::Complete,
            format: GuiReportFormat::WebPageSingleFile,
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

/// Target destination for Promote Shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiPromoteDestination {
    #[default]
    CurrentPartFile,
    StlFile,
}

/// Read-only GUI snapshot of a Shape Generator study.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiShapeGeneratorStudy {
    pub name: String,
    pub settings: GuiShapeGeneratorSettings,
    pub mesh_settings: GuiShapeGeneratorMeshSettings,
    pub preserve_regions: Vec<GuiPreserveRegionEntry>,
    pub symmetry_planes: Vec<GuiSymmetryPlaneEntry>,
    pub constraints: Vec<GuiStudyConstraint>,
    pub loads: Vec<GuiStudyLoad>,
    pub result: Option<GuiShapeGeneratorResult>,
    pub next_id: u64,
}

impl Default for GuiShapeGeneratorStudy {
    fn default() -> Self {
        Self {
            name: "Shape Generator Study 1".into(),
            settings: GuiShapeGeneratorSettings::default(),
            mesh_settings: GuiShapeGeneratorMeshSettings::default(),
            preserve_regions: Vec::new(),
            symmetry_planes: Vec::new(),
            constraints: Vec::new(),
            loads: Vec::new(),
            result: None,
            next_id: 1,
        }
    }
}

impl GuiShapeGeneratorStudy {
    pub fn next_numbered_name(&self, prefix: &str) -> String {
        let mut index = 1usize;
        loop {
            let candidate = format!("{prefix}:{index}");
            let used = self.constraints.iter().any(|c| c.name == candidate)
                || self.loads.iter().any(|l| l.name == candidate)
                || self.preserve_regions.iter().any(|r| r.name == candidate)
                || self.symmetry_planes.iter().any(|s| s.name == candidate);
            if !used {
                return candidate;
            }
            index += 1;
        }
    }
}

/// Evaluate basic default readiness when no solid bodies exist yet.
pub fn default_study_readiness() -> GuiStudyReadiness {
    GuiStudyReadiness {
        run_enabled: false,
        status: "Not ready to run.".into(),
        warnings: vec![
            "No solid body is available for topology optimization.".into(),
            "Add at least one structural constraint.".into(),
            "Add at least one structural load.".into(),
        ],
    }
}
