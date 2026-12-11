// SPDX-License-Identifier: GPL-2.0-only
//! Excel point-data file picker (`Open`) and nested `File Open Options` modal for 3D Sketch Insert -> Points.
use crate::declarative::view_models::GuiSpatialPointImportMode as SpatialPointImportMode;
use crate::sketch::points_import_dialog::{
    PointsImportConfig, PointsImportCore, PointsImportEvent,
};
use crate::{GuiCommandState, GuiShellAction, GuiSpatialSketchAction};
use imgui::Ui;

const SPATIAL_POINTS_CHOICES: &[(SpatialPointImportMode, &str)] = &[
    (SpatialPointImportMode::CreatePoints, "Create points"),
    (SpatialPointImportMode::CreateLines, "Create lines"),
    (SpatialPointImportMode::CreateSpline, "Create spline"),
];

const SPATIAL_POINTS_CONFIG: PointsImportConfig<SpatialPointImportMode> = PointsImportConfig {
    options_group_id: "##point-import-options-group",
    choices: SPATIAL_POINTS_CHOICES,
    reset_mode_on_open: Some(SpatialPointImportMode::CreatePoints),
    validate_slashes: false,
    use_history: false,
};

#[derive(Default)]
pub(crate) struct SpatialInsertPointsDialog(PointsImportCore<SpatialPointImportMode>);

impl SpatialInsertPointsDialog {
    pub(crate) fn is_opening(&self) -> bool {
        self.0.is_opening()
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        if state.active_spatial_sketch.is_none() {
            return;
        }
        self.0.open(state, SPATIAL_POINTS_CONFIG.reset_mode_on_open);
    }

    pub(crate) fn close(&mut self) {
        self.0.close();
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let PointsImportEvent::Import { path, mode } = self.0.draw(
            ui,
            state,
            state.active_spatial_sketch.is_some(),
            &SPATIAL_POINTS_CONFIG,
        ) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ImportPoints { path, mode },
            ));
        }
    }
}
