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
