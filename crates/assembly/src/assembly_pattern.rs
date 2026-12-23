// SPDX-License-Identifier: GPL-2.0-only
//! The recipe of an assembly component pattern.
use serde::{Deserialize, Serialize};

/// Origin axis options supported by Assembly Component Pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AssemblyPatternAxis {
    X,
    Y,
    Z,
}

impl AssemblyPatternAxis {
    /// Human-readable axis label matching the model browser Origin branch.
    /// Example: `assert_eq!(AssemblyPatternAxis::X.label(), "X Axis")`.
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X Axis",
            Self::Y => "Y Axis",
            Self::Z => "Z Axis",
        }
    }

    /// Zero-based row index inside `ORIGIN_ROWS` (`YZ`, `XZ`, `XY`, `X`, `Y`, `Z`, `Center`).
    /// Example: `assert_eq!(AssemblyPatternAxis::X.origin_row_index(), 3)`.
    pub fn origin_row_index(self) -> usize {
        match self {
            Self::X => 3,
            Self::Y => 4,
            Self::Z => 5,
        }
    }

    /// Unit direction vector in assembly coordinates.
    /// Example: `assert_eq!(AssemblyPatternAxis::Z.unit_vector(), [0.0, 0.0, 1.0])`.
    pub fn unit_vector(self) -> [f64; 3] {
        match self {
            Self::X => [1.0, 0.0, 0.0],
            Self::Y => [0.0, 1.0, 0.0],
            Self::Z => [0.0, 0.0, 1.0],
        }
    }
}

/// Pattern-mode tabs in the Pattern Component dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AssemblyPatternMode {
    #[default]
    Associative,
    Rectangular,
    Circular,
}

/// Angular positioning method for circular component patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AssemblyCircularPositioning {
    #[default]
    Incremental,
    Fitted,
}

/// Component orientation mode for circular component patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AssemblyCircularOrientation {
    #[default]
    Rotational,
    Fixed,
}

/// One numbered element beneath an assembly component pattern node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssemblyPatternElement {
    /// 1-based element number (`Element:1`, `Element:2`, ...).
    pub index: usize,
    /// Occurrence owned by this element (e.g. `LayoutComponent:2`).
    pub occurrence_name: String,
    /// Whether this element is currently suppressed.
    pub suppressed: bool,
    /// Whether this element has been made independent and detached to the assembly root.
    pub independent: bool,
}

/// Authored assembly component pattern recipe owned by an assembly session.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AssemblyPatternRecipe {
    pub id: u64,
    pub name: String,
    pub mode: AssemblyPatternMode,
    pub seed_occurrence: String,
    pub component: String,
    pub column_axis: Option<AssemblyPatternAxis>,
    pub column_count: u32,
    pub column_spacing_mm: f64,
    pub column_reversed: bool,
    pub row_axis: Option<AssemblyPatternAxis>,
    pub row_count: u32,
    pub row_spacing_mm: f64,
    pub row_reversed: bool,
    pub circular_axis: Option<AssemblyPatternAxis>,
    pub circular_count: u32,
    pub circular_angle_deg: f64,
    pub circular_reversed: bool,
    pub circular_positioning: AssemblyCircularPositioning,
    pub circular_orientation: AssemblyCircularOrientation,
    pub circular_radius_point: Option<String>,
    pub elements: Vec<AssemblyPatternElement>,
}
