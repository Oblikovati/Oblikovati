// SPDX-License-Identifier: GPL-2.0-only
//! File-selection and destination-options modals for 2D Sketch Insert -> ACAD.
use super::{
    GuiAcadImportUnit, GuiAcadUnitMode, GuiSketchAcadImportAction, GuiSketchAcadImportStage,
    GuiSketchAcadImportState,
};
use crate::application::document_saving::folder_browser::{FileTypeList, center_dialog};
use crate::feature_properties::file_picker::FilePickerCore;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(crate) const FILE_PICKER_TITLE: &str = "Open";
pub(crate) const OPTIONS_DIALOG_TITLE: &str = "Import Destination Options";
const OPTIONS_SIZE: [f32; 2] = [440., 380.];

pub(crate) struct SketchAcadImportDialog {
    core: FilePickerCore,
    last_stage: Option<GuiSketchAcadImportStage>,
    opening_options: bool,
}

impl Default for SketchAcadImportDialog {
    fn default() -> Self {
        Self {
            core: FilePickerCore::new(FileTypeList::autocad_drawing()),
            last_stage: None,
            opening_options: false,
        }
    }
}

impl SketchAcadImportDialog {
    pub(crate) fn is_opening(&self) -> bool {
        self.opening_options || self.core.is_opening(self.last_stage.is_some())
    }

    pub(crate) fn close(&mut self) {
        self.last_stage = None;
        self.opening_options = false;
        self.core.opening = false;
        self.core.file_name.clear();
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        commands: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let stage = commands.sketch_acad_import.stage;
        if stage != self.last_stage {
            self.on_stage_transition(stage);
        }
        match stage {
            Some(GuiSketchAcadImportStage::FilePicker) => self.draw_file_picker(ui, actions),
            Some(GuiSketchAcadImportStage::DestinationOptions) => {
                self.draw_destination_options(ui, &commands.sketch_acad_import, actions);
            }
            None => {}
        }
    }

    fn on_stage_transition(&mut self, next: Option<GuiSketchAcadImportStage>) {
        self.last_stage = next;
        match next {
            Some(GuiSketchAcadImportStage::FilePicker) => {
                self.core.open_documents();
                self.opening_options = false;
            }
            Some(GuiSketchAcadImportStage::DestinationOptions) => {
                self.core.escape = Default::default();
                self.opening_options = true;
            }
            None => {
                self.opening_options = false;
                self.core.opening = false;
                self.core.file_name.clear();
            }
        }
    }

    fn draw_file_picker(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if let Some(Some(action)) = self.core.draw_modal(
            ui,
            FILE_PICKER_TITLE,
            |core, ui, _| {
                let resolved = core.resolved_path()?;
                ui.close_current_popup();
                Some(Some(GuiSketchAcadImportAction::SelectFile(resolved)))
            },
            |core, ui, submitted, can_open| {
                ui.dummy([0., 4.]);
                let open_clicked = {
                    let _disabled = (!can_open).then(|| ui.begin_disabled(true));
                    (crate::theme::primary_button(ui, "Open", [80., 28.]) || submitted) && can_open
                };
                ui.same_line_with_spacing(0., 8.);
                let cancel_clicked = crate::theme::secondary_button(ui, "Cancel", [80., 28.])
                    || core.escape.pressed(ui);
                if open_clicked && can_open {
                    if core.browser.enter_highlighted_folder() {
                        return None;
                    }
                    let resolved = core.resolved_path()?;
                    ui.close_current_popup();
                    Some(GuiSketchAcadImportAction::SelectFile(resolved))
                } else if cancel_clicked {
                    ui.close_current_popup();
                    Some(GuiSketchAcadImportAction::CancelFilePicker)
                } else {
                    None
                }
            },
        ) {
            actions.push(GuiShellAction::SketchAcadImport(action));
        }
    }

    fn draw_destination_options(
        &mut self,
        ui: &Ui,
        state: &GuiSketchAcadImportState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if std::mem::take(&mut self.opening_options) {
            ui.open_popup(OPTIONS_DIALOG_TITLE);
        }
        center_dialog(ui, OPTIONS_SIZE);
        let Some(_modal) = ui.begin_modal_popup(OPTIONS_DIALOG_TITLE) else {
            return;
        };
        let display_name = std::path::Path::new(&state.selected_file)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&state.selected_file);
        ui.text(format!("File: {display_name}"));
        ui.separator();
        ui.dummy([0., 4.]);

        ui.text("Import Files Units");
        let mut unit_mode = state.unit_mode;
        if ui.radio_button(
            format!("Detected Units ({})", state.detected_unit.label()),
            &mut unit_mode,
            GuiAcadUnitMode::Detected,
        ) {
            actions.push(GuiShellAction::SketchAcadImport(
                GuiSketchAcadImportAction::SetUnitMode(GuiAcadUnitMode::Detected),
            ));
        }
        if ui.radio_button("Specify Units", &mut unit_mode, GuiAcadUnitMode::Specify) {
            actions.push(GuiShellAction::SketchAcadImport(
                GuiSketchAcadImportAction::SetUnitMode(GuiAcadUnitMode::Specify),
            ));
        }
        {
            let _disabled = (!state.unit_selector_enabled()).then(|| ui.begin_disabled(true));
            ui.set_next_item_width(120.);
            if let Some(_combo) =
                ui.begin_combo("Units##acad_import_units", state.specified_unit.label())
            {
                for unit in GuiAcadImportUnit::ALL {
                    if ui
                        .selectable_config(unit.label())
                        .selected(unit == state.specified_unit)
                        .build()
                    {
                        actions.push(GuiShellAction::SketchAcadImport(
                            GuiSketchAcadImportAction::SetUnit(unit),
                        ));
                    }
                }
            }
        }

        ui.dummy([0., 6.]);
        ui.separator();
        ui.dummy([0., 4.]);
        ui.text("Conversion Options");

        let mut constrain_end = state.constrain_end_points;
        if ui.checkbox("Constrain End Points", &mut constrain_end) {
            actions.push(GuiShellAction::SketchAcadImport(
                GuiSketchAcadImportAction::SetConstrainEndPoints(constrain_end),
            ));
        }
        {
            let _disabled =
                (!state.apply_geometric_constraints_enabled()).then(|| ui.begin_disabled(true));
            let mut apply_geo = state.apply_geometric_constraints;
            if ui.checkbox("Apply geometric constraints", &mut apply_geo) {
                actions.push(GuiShellAction::SketchAcadImport(
                    GuiSketchAcadImportAction::SetApplyGeometricConstraints(apply_geo),
                ));
            }
        }
        {
            let _disabled =
                (!state.import_parametric_constraints_enabled()).then(|| ui.begin_disabled(true));
            let mut import_param = state.import_parametric_constraints;
            if ui.checkbox("Import parametric constraints", &mut import_param) {
                actions.push(GuiShellAction::SketchAcadImport(
                    GuiSketchAcadImportAction::SetImportParametricConstraints(import_param),
                ));
            }
        }

        if let Some(err) = state.error.as_deref() {
            ui.dummy([0., 4.]);
            ui.text_colored([0.95, 0.35, 0.35, 1.0], err);
        }

        ui.dummy([0., 8.]);
        ui.separator();
        ui.dummy([0., 4.]);
        if crate::theme::primary_button(ui, "Finish", [88., 28.]) {
            ui.close_current_popup();
            actions.push(GuiShellAction::SketchAcadImport(
                GuiSketchAcadImportAction::Finish,
            ));
            return;
        }
        ui.same_line_with_spacing(0., 8.);
        if crate::theme::secondary_button(ui, "Cancel", [88., 28.]) || self.core.escape.pressed(ui)
        {
            ui.close_current_popup();
            actions.push(GuiShellAction::SketchAcadImport(
                GuiSketchAcadImportAction::CancelOptions,
            ));
        }
    }
}
