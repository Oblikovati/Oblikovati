// SPDX-License-Identifier: GPL-2.0-only
//! Host state for 2D Sketch Insert -> ACAD (Drawing Import).
pub(crate) mod build;
pub(crate) mod dxf;

use crate::HeadSketchEdit;
use oblikovati_gui::{
    GuiAcadImportUnit, GuiAcadUnitMode, GuiSketchAcadImportStage, GuiSketchAcadImportState,
};

/// Active 2D sketch drawing import workflow state owned by `DesktopOwner`.
#[derive(Clone, Debug)]
pub(crate) struct SketchAcadImportState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub stage: GuiSketchAcadImportStage,
    pub selected_file: String,
    pub unit_mode: GuiAcadUnitMode,
    pub detected_unit: GuiAcadImportUnit,
    pub specified_unit: GuiAcadImportUnit,
    pub constrain_end_points: bool,
    pub apply_geometric_constraints: bool,
    pub import_parametric_constraints: bool,
    pub error: Option<String>,
}

impl SketchAcadImportState {
    pub(crate) fn new(edit: HeadSketchEdit, generation: u64) -> Self {
        Self {
            edit,
            generation,
            stage: GuiSketchAcadImportStage::FilePicker,
            selected_file: String::new(),
            unit_mode: GuiAcadUnitMode::Detected,
            detected_unit: GuiAcadImportUnit::Millimeters,
            specified_unit: GuiAcadImportUnit::Millimeters,
            constrain_end_points: false,
            apply_geometric_constraints: false,
            import_parametric_constraints: false,
            error: None,
        }
    }

    pub(crate) fn to_gui(&self) -> GuiSketchAcadImportState {
        GuiSketchAcadImportState {
            stage: Some(self.stage),
            selected_file: self.selected_file.clone(),
            unit_mode: self.unit_mode,
            detected_unit: self.detected_unit,
            specified_unit: self.specified_unit,
            constrain_end_points: self.constrain_end_points,
            apply_geometric_constraints: self.apply_geometric_constraints,
            import_parametric_constraints: self.import_parametric_constraints,
            error: self.error.clone(),
        }
    }

    pub(crate) fn effective_unit(&self) -> GuiAcadImportUnit {
        match self.unit_mode {
            GuiAcadUnitMode::Detected => self.detected_unit,
            GuiAcadUnitMode::Specify => self.specified_unit,
        }
    }
}
