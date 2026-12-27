// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Thicken operation specification and resolved representation (#3918).
use super::super::work_axis::WorkAxisReference;

/// Default Freeform Thicken thickness: 2.5 mm = 0.25 cm.
pub const DEFAULT_THICKEN_THICKNESS_CM: f64 = 0.25;

/// Corner/edge transition type for Freeform Thicken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FreeformThickenType {
    #[default]
    Sharp,
    Soft,
    NoEdge,
}

impl FreeformThickenType {
    /// Human-readable UI label matching the Freeform Thicken dialog.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sharp => "Sharp",
            Self::Soft => "Soft",
            Self::NoEdge => "No Edge",
        }
    }
}

/// Direction mode for Freeform Thicken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FreeformThickenDirection {
    #[default]
    Normal,
    Axis(#[serde(with = "serde_yaml_ng::with::singleton_map")] WorkAxisReference),
}

/// Persisted Freeform Thicken operation applied to a body inside a Form feature (v96/v86).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeformThickenOp {
    pub body_index: usize,
    pub thicken_type: FreeformThickenType,
    pub thickness_cm: f64,
    pub direction: FreeformThickenDirection,
    pub reverse: bool,
}

impl Default for FreeformThickenOp {
    fn default() -> Self {
        Self {
            body_index: 0,
            thicken_type: FreeformThickenType::Sharp,
            thickness_cm: DEFAULT_THICKEN_THICKNESS_CM,
            direction: FreeformThickenDirection::Normal,
            reverse: false,
        }
    }
}

impl FreeformThickenOp {
    /// Validate thicken thickness and target body index against the Form's primitives.
    pub fn validate(&self, primitive_count: usize) -> Result<(), String> {
        if self.body_index >= primitive_count {
            return Err(format!(
                "freeform thicken body index {}: expected < {primitive_count}",
                self.body_index
            ));
        }
        if !self.thickness_cm.is_finite()
            || self.thickness_cm <= crate::tolerances::COARSE_SOLVER_TOL
        {
            return Err(format!(
                "freeform thicken thickness {}: expected positive finite length",
                self.thickness_cm
            ));
        }
        Ok(())
    }
}

/// Resolved Freeform Thicken operation ready for Martensite B-rep evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedFreeformThicken {
    pub body_index: usize,
    pub thicken_type: FreeformThickenType,
    pub thickness_cm: f64,
    pub axis_direction: Option<[f64; 3]>,
    pub reverse: bool,
}
