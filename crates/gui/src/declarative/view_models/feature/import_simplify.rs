// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for Finish, Mark, Copy Object, Derive, Import, Repair, and Simplify dialogs (#4308).

use std::fmt;

/// The five finish categories exposed by the Part Modify Finish command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FinishType {
    Appearance,
    MaterialCoating,
    HeatTreatment,
    SurfaceTexture,
    #[default]
    Paint,
}

impl FinishType {
    pub const ALL: [Self; 5] = [
        Self::Appearance,
        Self::MaterialCoating,
        Self::HeatTreatment,
        Self::SurfaceTexture,
        Self::Paint,
    ];

    pub const fn ordinal(self) -> u8 {
        match self {
            Self::Appearance => 1,
            Self::MaterialCoating => 2,
            Self::HeatTreatment => 3,
            Self::SurfaceTexture => 4,
            Self::Paint => 5,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::MaterialCoating => "Material Coating",
            Self::HeatTreatment => "Heat Treatment",
            Self::SurfaceTexture => "Surface Texture",
            Self::Paint => "Paint",
        }
    }
}

/// Projection direction relative to the source sketch plane normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkDirection {
    #[default]
    Positive,
    Negative,
    Symmetric,
}

/// Target surface projection method for Mark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkMethod {
    #[default]
    ProjectToClosestFace,
    WrapToFace,
}

impl MarkMethod {
    pub fn label(self) -> &'static str {
        match self {
            Self::ProjectToClosestFace => "Project to Closest Face",
            Self::WrapToFace => "Wrap to Face",
        }
    }
}

/// Marking depth mode applied to one geometry set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkType {
    #[default]
    MarkSurface,
    MarkThrough,
}

impl MarkType {
    pub fn label(self) -> &'static str {
        match self {
            Self::MarkSurface => "Mark Surface",
            Self::MarkThrough => "Mark Through",
        }
    }
}

/// Output method for Part Modify Copy Object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CopyObjectMethod {
    #[default]
    CreateObject,
    JoinExisting,
}

impl CopyObjectMethod {
    pub const fn label(self) -> &'static str {
        match self {
            Self::CreateObject => "Create Object",
            Self::JoinExisting => "Join Existing",
        }
    }
}

impl fmt::Display for CopyObjectMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Output object kind for `CopyObjectMethod::CreateObject`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CopyObjectOutput {
    #[default]
    Surface,
    Composite,
    RepairedGeometry,
}

impl CopyObjectOutput {
    pub const ALL: [Self; 3] = [Self::Surface, Self::Composite, Self::RepairedGeometry];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Surface => "Surface",
            Self::Composite => "Composite",
            Self::RepairedGeometry => "Repaired Geometry",
        }
    }

    pub const fn feature_prefix(self) -> &'static str {
        match self {
            Self::Surface => "CopyObject",
            Self::Composite => "Composite",
            Self::RepairedGeometry => "Repair",
        }
    }
}

impl fmt::Display for CopyObjectOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Origin mirror plane offered when Mirror part is enabled in Options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeriveMirrorPlane {
    #[default]
    XY,
    YZ,
    XZ,
}

/// Derive style options offered in the Derived Part Objects tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeriveStyle {
    #[default]
    SingleSolid,
    SolidWithSeams,
    MaintainSolids,
    SingleComposite,
}

/// STEP import mode selected in the Import dialog Options tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImportMode {
    #[default]
    ConvertModel,
    ReferenceModel,
}

/// Exchange file format handled by Import.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImportedFileKind {
    #[default]
    Stl,
    Step,
}

/// Unit interpretation choices offered in STL Import Options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StlImportUnits {
    #[default]
    TemplateUnits,
    Inch,
    Foot,
    Centimeter,
    Millimeter,
    Meter,
    Micron,
}

impl StlImportUnits {
    pub const ALL: [Self; 7] = [
        Self::TemplateUnits,
        Self::Inch,
        Self::Foot,
        Self::Centimeter,
        Self::Millimeter,
        Self::Meter,
        Self::Micron,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::TemplateUnits => "Template Units",
            Self::Inch => "inch",
            Self::Foot => "foot",
            Self::Centimeter => "centimeter",
            Self::Millimeter => "millimeter",
            Self::Meter => "meter",
            Self::Micron => "micron",
        }
    }

    pub fn scale_to_cm(self, template_working_scale_cm: f64) -> f64 {
        match self {
            Self::TemplateUnits => template_working_scale_cm,
            Self::Inch => 2.54,
            Self::Foot => 30.48,
            Self::Centimeter => 1.0,
            Self::Millimeter => 0.1,
            Self::Meter => 100.0,
            Self::Micron => 0.0001,
        }
    }
}

/// Authored STEP object filters and Part Options persisted with an imported STEP feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepImportOptions {
    pub import_solids: bool,
    pub import_surfaces: bool,
    pub import_wires: bool,
    pub import_points: bool,
    pub surfaces_mode: String,
}

impl Default for StepImportOptions {
    fn default() -> Self {
        Self {
            import_solids: true,
            import_surfaces: true,
            import_wires: false,
            import_points: false,
            surfaces_mode: "Composite".into(),
        }
    }
}

/// Authored STL import options persisted with an imported mesh feature.
#[derive(Clone, Debug, PartialEq)]
pub struct StlImportOptions {
    pub units: StlImportUnits,
    pub template_units: String,
    pub bounding_box: [f64; 3],
    pub translation_report: bool,
    pub color_enabled: bool,
    pub color_rgb: [u8; 3],
}

impl Default for StlImportOptions {
    fn default() -> Self {
        Self {
            units: StlImportUnits::TemplateUnits,
            template_units: "millimeter".into(),
            bounding_box: [0.0; 3],
            translation_report: false,
            color_enabled: false,
            color_rgb: [192, 192, 192],
        }
    }
}

/// Diagnostic health badge persisted on a Repair Bodies entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RepairBodyStatus {
    #[default]
    Unchecked,
    Valid,
    Warning {
        orientation_issues: usize,
    },
}
