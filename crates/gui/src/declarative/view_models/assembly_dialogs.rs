// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs for Assembly In-Place, Constraint, Mirror, and Pattern dialogs (#4308).

/// Canonical error message shown when the component name field is empty.
pub const EMPTY_COMPONENT_NAME_MESSAGE: &str = "The new file name cannot be empty.";
/// Default file-name rule applied to newly created mirrored components and assemblies.
pub const DEFAULT_MIRROR_FILE_NAME_RULE: &str = "<Source File Name>_MIR";
/// Default rectangular spacing in millimeters.
pub const DEFAULT_RECTANGULAR_SPACING_MM: f64 = 2.0;
/// Default rectangular column/row count when creating a new pattern.
pub const DEFAULT_RECTANGULAR_COUNT: u32 = 2;
/// Default circular instance count.
pub const DEFAULT_CIRCULAR_COUNT: u32 = 4;
/// Default circular angle in degrees.
pub const DEFAULT_CIRCULAR_ANGLE_DEG: f64 = 90.0;

/// Supported Default BOM Structure values offered by Create In-Place Component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiBomStructure {
    #[default]
    Normal,
    Inseparable,
    Purchased,
    Phantom,
    Reference,
}

impl GuiBomStructure {
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Inseparable,
        Self::Purchased,
        Self::Phantom,
        Self::Reference,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Inseparable => "Inseparable",
            Self::Purchased => "Purchased",
            Self::Phantom => "Phantom",
            Self::Reference => "Reference",
        }
    }
}

/// Kind of native template selected for in-place component creation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiInPlaceComponentKind {
    #[default]
    Part,
    SheetMetal,
    Assembly,
}

impl GuiInPlaceComponentKind {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Part | Self::SheetMetal => "opd",
            Self::Assembly => "oad",
        }
    }

    pub fn name_prefix(self) -> &'static str {
        match self {
            Self::Part | Self::SheetMetal => "Part",
            Self::Assembly => "Assembly",
        }
    }

    pub fn supports_plane_constraint(self) -> bool {
        matches!(self, Self::Part | Self::SheetMetal)
    }
}

/// Validate a component name, rejecting empty or whitespace-only input.
pub fn validate_component_name(name: &str) -> Result<&str, &'static str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        Err(EMPTY_COMPONENT_NAME_MESSAGE)
    } else {
        Ok(trimmed)
    }
}

/// Generate the next unused name with `prefix` (e.g. `Part1`, `Component1`, `Assembly1`).
pub fn next_generated_name(prefix: &str, existing_occurrences: &[&str]) -> String {
    let mut index = 1u64;
    loop {
        let candidate = format!("{prefix}{index}");
        let used = existing_occurrences.iter().any(|existing| {
            let stem = existing
                .rsplit_once(':')
                .map_or(*existing, |(left, _)| left);
            stem.eq_ignore_ascii_case(&candidate)
        });
        if !used {
            return candidate;
        }
        index = index.saturating_add(1);
    }
}

/// Availability of Return targets derived from the current in-place edit depth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiInPlaceReturnAvailability {
    depth: usize,
}

impl GuiInPlaceReturnAvailability {
    pub fn for_depth(depth: usize) -> Self {
        Self { depth }
    }

    pub fn depth(self) -> usize {
        self.depth
    }

    pub fn can_return_to_parent(self) -> bool {
        self.depth >= 1
    }

    pub fn can_return_to_top(self) -> bool {
        self.depth >= 2
    }
}

/// Top-level tab in the Place / Edit Constraint dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiAssemblyConstraintTab {
    #[default]
    Assembly,
    Motion,
    Transitional,
    ConstraintSet,
}

/// Unit kind for a constraint's primary numeric parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAssemblyConstraintUnit {
    Millimeters,
    Degrees,
    Unitless,
    None,
}

/// Increment mode inside the Drive dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDriveIncrementMode {
    #[default]
    AmountOfValue,
    TotalSteps,
}

/// Repetition mode inside the Drive dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiDriveRepetitionMode {
    #[default]
    StartEnd,
    StartEndStart,
}

/// Assembly-level work plane offset from an assembly origin plane.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiAssemblyWorkPlane {
    pub name: String,
    pub base_plane: String,
    pub offset_mm: f64,
}

/// Which numeric input failed limit range validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiLimitViolationField {
    Value,
    Minimum,
    Maximum,
}

/// Typed geometry reference accepted by assembly constraints.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiAssemblyConstraintRef {
    AssemblyOriginPlane(String),
    AssemblyOriginAxis(String),
    AssemblyOriginCenterPoint,
    AssemblyWorkPlane {
        name: String,
        offset_mm: f64,
    },
    AssemblyUcs {
        name: String,
        origin: [f64; 3],
        x_dir: [f64; 3],
        y_dir: [f64; 3],
        z_dir: [f64; 3],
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
    OccurrenceUcs {
        occurrence: String,
        name: String,
        origin: [f64; 3],
        x_dir: [f64; 3],
        y_dir: [f64; 3],
        z_dir: [f64; 3],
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

/// Origin mirror plane options supported by Assembly Mirror Components.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiAssemblyMirrorPlane {
    Yz,
    Xz,
    Xy,
}

impl GuiAssemblyMirrorPlane {
    pub fn label(self) -> &'static str {
        match self {
            Self::Yz => "YZ Plane",
            Self::Xz => "XZ Plane",
            Self::Xy => "XY Plane",
        }
    }

    pub fn origin_row_index(self) -> usize {
        match self {
            Self::Yz => 0,
            Self::Xz => 1,
            Self::Xy => 2,
        }
    }
}

/// Per-component mirror disposition in the Mirror Components status hierarchy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GuiAssemblyMirrorStatus {
    #[default]
    Mirror,
    Reuse,
    Exclude,
}

/// Token values used to evaluate a Mirror Components file-name rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiMirrorFileNameTokens<'a> {
    pub assembly_name: &'a str,
    pub project_name: &'a str,
    pub source_file_name: &'a str,
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub unique_number: u32,
}

/// Evaluate a file-name rule and append `extension` (without leading dot) when non-empty.
pub fn evaluate_file_name_rule(
    rule: &str,
    tokens: &GuiMirrorFileNameTokens<'_>,
    extension: &str,
) -> Result<String, String> {
    let trimmed = rule.trim();
    if trimmed.is_empty() {
        return Err("file-name rule \"\": expected a non-empty rule".into());
    }
    let expanded = trimmed
        .replace("<Assembly Name>", tokens.assembly_name)
        .replace("<Project Name>", tokens.project_name)
        .replace("<Source File Name>", tokens.source_file_name)
        .replace("<Year>", &format!("{:04}", tokens.year))
        .replace("<Month>", &format!("{:02}", tokens.month))
        .replace("<Day>", &format!("{:02}", tokens.day))
        .replace("<Unique Number>", &format!("{:03}", tokens.unique_number));
    let stem = expanded.trim();
    if stem.is_empty() {
        return Err(format!(
            "file-name rule {rule:?}: expected a non-empty output file name"
        ));
    }
    if extension.is_empty() {
        return Ok(stem.to_owned());
    }
    let suffix = format!(".{extension}");
    if stem.ends_with(&suffix) {
        Ok(stem.to_owned())
    } else {
        Ok(format!("{stem}{suffix}"))
    }
}

/// Origin axis options supported by Assembly Component Pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiAssemblyPatternAxis {
    X,
    Y,
    Z,
}

impl GuiAssemblyPatternAxis {
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X Axis",
            Self::Y => "Y Axis",
            Self::Z => "Z Axis",
        }
    }

    pub fn origin_row_index(self) -> usize {
        match self {
            Self::X => 3,
            Self::Y => 4,
            Self::Z => 5,
        }
    }
}

/// Pattern-mode tabs in the Pattern Component dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GuiAssemblyPatternMode {
    #[default]
    Associative,
    Rectangular,
    Circular,
}

/// Angular positioning method for circular component patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GuiAssemblyCircularPositioning {
    #[default]
    Incremental,
    Fitted,
}

/// Component orientation mode for circular component patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GuiAssemblyCircularOrientation {
    #[default]
    Rotational,
    Fixed,
}
