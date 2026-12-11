// SPDX-License-Identifier: GPL-2.0-only
//! Generate Shape, Promote Shape, and Report dockable dialogs (#3918).
use super::types::{GuiShapeGeneratorAction, GuiShapeGeneratorState};
use crate::GuiShellAction;
use crate::declarative::view_models::shape_generator::{
    GuiPromoteDestination as PromoteDestination, GuiReportFormat as ReportFormat,
    GuiReportOptions as ReportOptions, GuiReportScope as ReportScope,
    GuiStudyRunOutcome as StudyRunOutcome,
};
use imgui::Ui;

#[derive(Clone, Debug)]
pub(super) struct GenerateShapeDialogState {
    pub open: bool,
    pub details_expanded: bool,
}

impl Default for GenerateShapeDialogState {
    fn default() -> Self {
        Self {
            open: false,
            details_expanded: true,
        }
    }
}

impl GenerateShapeDialogState {
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        ui.text(&sg.readiness.status);
        if !sg.readiness.warnings.is_empty() {
            ui.checkbox("Show Details", &mut self.details_expanded);
            if self.details_expanded {
                for warning in &sg.readiness.warnings {
                    ui.text_wrapped(warning);
                }
            }
        }
        if let Some(outcome) = &sg.last_run {
            ui.separator();
            match outcome {
                StudyRunOutcome::NoResults { summary, warning } => {
                    ui.text_wrapped(summary);
                    ui.text_colored([0.95, 0.35, 0.25, 1.0], warning);
                }
                StudyRunOutcome::Solved(result) => {
                    ui.text("Shape generation completed.");
                    ui.text(format!(
                        "Original Mass: {:.4} kg  New Mass: {:.4} kg  Reduction: {:.1}%",
                        result.original_mass_kg, result.new_mass_kg, result.mass_reduction_percent
                    ));
                }
            }
        }
        ui.separator();
        {
            let _dis = ui.begin_disabled(!sg.readiness.run_enabled);
            if ui.button("Run") {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::RunGenerateShape,
                ));
            }
        }
        ui.same_line();
        if ui.button("Close") {
            self.open = false;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct PromoteShapeDialogState {
    pub open: bool,
    pub destination: PromoteDestination,
    pub stl_path: String,
}

impl PromoteShapeDialogState {
    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Promote Generated Shape To:");
        ui.radio_button(
            "Current Part File",
            &mut self.destination,
            PromoteDestination::CurrentPartFile,
        );
        ui.radio_button(
            "STL File",
            &mut self.destination,
            PromoteDestination::StlFile,
        );
        if self.destination == PromoteDestination::StlFile {
            ui.set_next_item_width(180.0);
            ui.input_text("Filename", &mut self.stl_path).build();
            ui.same_line();
            let _ = ui.button("Browse...");
        }
        ui.separator();
        let ok_disabled =
            self.destination == PromoteDestination::StlFile && self.stl_path.trim().is_empty();
        {
            let _dis = ui.begin_disabled(ok_disabled);
            if ui.button_with_size("OK", [72.0, 0.0]) {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::CommitPromoteShape {
                        destination: self.destination,
                        stl_path: self.stl_path.clone(),
                    },
                ));
                self.open = false;
            }
        }
        ui.same_line();
        if ui.button_with_size("Cancel", [72.0, 0.0]) {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::SetPickMode(super::types::GuiShapeGeneratorPickMode::None),
            ));
            self.open = false;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ReportTab {
    #[default]
    General,
    Properties,
    Studies,
    Format,
}

#[derive(Clone, Debug, Default)]
pub(super) struct ReportDialogState {
    pub open: bool,
    pub active_tab: ReportTab,
    pub options: ReportOptions,
}

impl ReportDialogState {
    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Report Type");
        ui.radio_button("Complete", &mut self.options.scope, ReportScope::Complete);
        ui.same_line();
        ui.radio_button("Custom", &mut self.options.scope, ReportScope::Custom);

        ui.separator();
        for (tab, label) in [
            (ReportTab::General, "General"),
            (ReportTab::Properties, "Properties"),
            (ReportTab::Studies, "Studies"),
            (ReportTab::Format, "Format"),
        ] {
            if tab != ReportTab::General {
                ui.same_line();
            }
            let selected = self.active_tab == tab;
            let _hl = selected.then(|| {
                ui.push_style_color(
                    imgui::StyleColor::Button,
                    ui.style_color(imgui::StyleColor::ButtonActive),
                )
            });
            if ui.button(label) {
                self.active_tab = tab;
            }
        }
        ui.separator();

        match self.active_tab {
            ReportTab::General => {
                ui.set_next_item_width(220.0);
                ui.input_text("Title", &mut self.options.title).build();
                ui.set_next_item_width(220.0);
                ui.input_text("Save Location", &mut self.options.output_dir)
                    .build();
            }
            ReportTab::Properties => {
                ui.checkbox("Author", &mut self.options.include_author);
                ui.checkbox("Summary", &mut self.options.include_summary);
                ui.checkbox("Material", &mut self.options.include_material);
            }
            ReportTab::Studies => {
                ui.checkbox("Mesh Settings", &mut self.options.include_mesh);
                ui.checkbox(
                    "Loads and Constraints",
                    &mut self.options.include_loads_constraints,
                );
                ui.checkbox("Results", &mut self.options.include_results);
            }
            ReportTab::Format => {
                for fmt in [
                    ReportFormat::WebPageSingleFile,
                    ReportFormat::Html,
                    ReportFormat::Rtf,
                    ReportFormat::Pdf,
                    ReportFormat::WordDocument,
                ] {
                    if ui.radio_button(fmt.label(), &mut self.options.format, fmt)
                        && !fmt.supports_dynamic_content()
                    {
                        self.options.dynamic_content = false;
                    }
                }
                let dynamic_supported = self.options.format.supports_dynamic_content();
                let _dis = ui.begin_disabled(!dynamic_supported);
                ui.checkbox("Dynamic Content", &mut self.options.dynamic_content);
            }
        }

        ui.separator();
        if ui.button_with_size("OK", [72.0, 0.0]) {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::GenerateReport(self.options.clone()),
            ));
            self.open = false;
        }
        ui.same_line();
        if ui.button_with_size("Cancel", [72.0, 0.0]) {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::SetPickMode(super::types::GuiShapeGeneratorPickMode::None),
            ));
            self.open = false;
        }
    }
}
