// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Insert -> ACAD (Drawing Import) GUI state and action types.
pub(crate) mod dialog;

use crate::{GuiAuthoringContext, GuiCommandState};

/// How drawing coordinates are scaled on import.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GuiAcadUnitMode {
    #[default]
    Detected,
    Specify,
}

/// Supported drawing import length units.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GuiAcadImportUnit {
    #[default]
    Millimeters,
    Centimeters,
    Meters,
    Inches,
    Feet,
}

impl GuiAcadImportUnit {
    pub const ALL: [Self; 5] = [
        Self::Millimeters,
        Self::Centimeters,
        Self::Meters,
        Self::Inches,
        Self::Feet,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Millimeters => "mm",
            Self::Centimeters => "cm",
            Self::Meters => "m",
            Self::Inches => "in",
            Self::Feet => "ft",
        }
    }

    /// Conversion factor from this unit into database working units (cm).
    pub const fn to_cm_factor(self) -> f64 {
        match self {
            Self::Millimeters => 0.1,
            Self::Centimeters => 1.0,
            Self::Meters => 100.0,
            Self::Inches => 2.54,
            Self::Feet => 30.48,
        }
    }

    /// Map a DXF `$INSUNITS` header code to a drawing import unit.
    pub const fn from_dxf_insunits(code: i32) -> Self {
        match code {
            1 => Self::Inches,
            2 => Self::Feet,
            4 => Self::Millimeters,
            5 => Self::Centimeters,
            6 => Self::Meters,
            _ => Self::Millimeters,
        }
    }
}

/// Active modal stage for 2D Sketch drawing import.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuiSketchAcadImportStage {
    FilePicker,
    DestinationOptions,
}

/// Host-published state snapshot for 2D Sketch Insert -> ACAD.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchAcadImportState {
    pub stage: Option<GuiSketchAcadImportStage>,
    pub selected_file: String,
    pub unit_mode: GuiAcadUnitMode,
    pub detected_unit: GuiAcadImportUnit,
    pub specified_unit: GuiAcadImportUnit,
    pub constrain_end_points: bool,
    pub apply_geometric_constraints: bool,
    pub import_parametric_constraints: bool,
    pub error: Option<String>,
}

impl GuiSketchAcadImportState {
    pub fn unit_selector_enabled(&self) -> bool {
        self.unit_mode == GuiAcadUnitMode::Specify
    }

    pub fn apply_geometric_constraints_enabled(&self) -> bool {
        self.constrain_end_points
    }

    pub fn import_parametric_constraints_enabled(&self) -> bool {
        !self.constrain_end_points
    }

    pub fn effective_unit(&self) -> GuiAcadImportUnit {
        match self.unit_mode {
            GuiAcadUnitMode::Detected => self.detected_unit,
            GuiAcadUnitMode::Specify => self.specified_unit,
        }
    }
}

/// Actions emitted by the 2D Sketch Insert -> ACAD ribbon button and modals.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchAcadImportAction {
    Open,
    SelectFile(String),
    CancelFilePicker,
    SetUnitMode(GuiAcadUnitMode),
    SetUnit(GuiAcadImportUnit),
    SetConstrainEndPoints(bool),
    SetApplyGeometricConstraints(bool),
    SetImportParametricConstraints(bool),
    Finish,
    CancelOptions,
}

impl GuiSketchAcadImportAction {
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Open => {
                state.authoring == GuiAuthoringContext::Sketch
                    && state.active_sketch.is_some()
                    && !state.transaction_open
            }
            Self::SelectFile(_) | Self::CancelFilePicker => {
                state.sketch_acad_import.stage == Some(GuiSketchAcadImportStage::FilePicker)
            }
            Self::SetUnitMode(_)
            | Self::SetUnit(_)
            | Self::SetConstrainEndPoints(_)
            | Self::SetApplyGeometricConstraints(_)
            | Self::SetImportParametricConstraints(_)
            | Self::Finish
            | Self::CancelOptions => {
                state.sketch_acad_import.stage == Some(GuiSketchAcadImportStage::DestinationOptions)
            }
        }
    }
}
