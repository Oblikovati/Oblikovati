// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Diagnostics wizard, Diagnose Sketch options, Return To Sketch Environment, and Close Loop dialogs.
use super::{
    GuiSketchDoctorAction, GuiSketchDoctorChecks, GuiSketchDoctorModal, GuiSketchDoctorPanel,
    GuiSketchDoctorStage,
};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Ui};

const PANEL_SIZE: [f32; 2] = [380., 360.];
const MODAL_SIZE: [f32; 2] = [340., 230.];

pub(crate) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    if dock.is_open()
        && let Some(panel) = state.sketch_doctor.panel.as_ref()
    {
        draw_wizard(ui, panel, actions);
        if let Some(modal) = panel.modal.as_ref() {
            draw_modal(ui, modal, actions);
        }
    }
    if let Some(close_loop) = state.sketch_doctor.close_loop.as_ref()
        && close_loop.instruction_open
    {
        draw_close_loop_instruction(ui, actions);
    }
}

fn draw_wizard(ui: &Ui, panel: &GuiSketchDoctorPanel, actions: &mut Vec<GuiShellAction>) {
    let [width, _] = ui.io().display_size;
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        "Sketch Diagnostics",
        [width - PANEL_SIZE[0] - 24., 180.],
        PANEL_SIZE,
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(
        ui,
        "Sketch Diagnostics",
        &mut open,
    )
    .collapsible(false)
    .build(|| match panel.stage {
        GuiSketchDoctorStage::Select => draw_select_stage(ui, panel, actions),
        GuiSketchDoctorStage::Examine => draw_examine_stage(ui, panel, actions),
        GuiSketchDoctorStage::Treat => draw_treat_stage(ui, panel, actions),
    });
    if !open {
        actions.push(GuiShellAction::SketchDoctor(GuiSketchDoctorAction::Cancel));
    }
}

fn draw_select_stage(ui: &Ui, panel: &GuiSketchDoctorPanel, actions: &mut Vec<GuiShellAction>) {
    ui.text("Diagnose");
    if ui.button("Diagnose Sketch") {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::OpenDiagnoseOptions,
        ));
    }
    ui.separator();
    ui.child_window("##sketch-doctor-tree")
        .size([0., 180.])
        .border(true)
        .build(|| {
            for finding in &panel.findings {
                let selected = panel.selected_finding == Some(finding.id);
                let item = format!("{}##finding-{}", finding.label, finding.id);
                if ui.selectable_config(item).selected(selected).build() {
                    actions.push(GuiShellAction::SketchDoctor(
                        GuiSketchDoctorAction::SelectFinding(finding.id),
                    ));
                }
            }
        });
    ui.separator();
    let has_selection = panel.selected_finding.is_some();
    let disabled = ui.begin_disabled(!has_selection);
    if ui.button("Next") {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::NextStage,
        ));
    }
    drop(disabled);
    ui.same_line();
    if ui.button("Cancel") {
        actions.push(GuiShellAction::SketchDoctor(GuiSketchDoctorAction::Cancel));
    }
}

fn draw_examine_stage(ui: &Ui, panel: &GuiSketchDoctorPanel, actions: &mut Vec<GuiShellAction>) {
    ui.text("Examine");
    ui.separator();
    if let Some(finding) = selected_finding(panel) {
        ui.text(&finding.label);
        ui.spacing();
        ui.text_wrapped(&finding.explanation);
    }
    ui.spacing();
    let toggle_label = if panel.highlighted {
        "Unhighlight Problem"
    } else {
        "Highlight Problem"
    };
    if ui.button(toggle_label) {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::SetHighlighted(!panel.highlighted),
        ));
    }
    ui.separator();
    if ui.button("Back") {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::PrevStage,
        ));
    }
    ui.same_line();
    if ui.button("Next") {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::NextStage,
        ));
    }
    ui.same_line();
    if ui.button("Cancel") {
        actions.push(GuiShellAction::SketchDoctor(GuiSketchDoctorAction::Cancel));
    }
}

fn draw_treat_stage(ui: &Ui, panel: &GuiSketchDoctorPanel, actions: &mut Vec<GuiShellAction>) {
    ui.text("Treat");
    ui.separator();
    if let Some(finding) = selected_finding(panel) {
        for &treatment in &finding.treatments {
            let selected = panel.selected_treatment == Some(treatment);
            if ui
                .selectable_config(treatment.label())
                .selected(selected)
                .build()
            {
                actions.push(GuiShellAction::SketchDoctor(
                    GuiSketchDoctorAction::SelectTreatment(treatment),
                ));
            }
        }
    }
    ui.separator();
    if ui.button("Back") {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::PrevStage,
        ));
    }
    ui.same_line();
    let disabled = ui.begin_disabled(panel.selected_treatment.is_none());
    if ui.button("Finish") {
        actions.push(GuiShellAction::SketchDoctor(GuiSketchDoctorAction::Finish));
    }
    drop(disabled);
    ui.same_line();
    if ui.button("Cancel") {
        actions.push(GuiShellAction::SketchDoctor(GuiSketchDoctorAction::Cancel));
    }
}

fn draw_modal(ui: &Ui, modal: &GuiSketchDoctorModal, actions: &mut Vec<GuiShellAction>) {
    match modal {
        GuiSketchDoctorModal::DiagnoseOptions(checks) => {
            draw_diagnose_options(ui, *checks, actions);
        }
        GuiSketchDoctorModal::ReturnToSketchEnvironment => {
            draw_return_to_sketch_dialog(ui, actions);
        }
    }
}

fn draw_diagnose_options(
    ui: &Ui,
    mut checks: GuiSketchDoctorChecks,
    actions: &mut Vec<GuiShellAction>,
) {
    let [width, height] = ui.io().display_size;
    let pos = [
        (width - MODAL_SIZE[0]) * 0.5,
        (height - MODAL_SIZE[1]) * 0.5,
    ];
    let mut open = true;
    ui.window("Diagnose Sketch")
        .position(pos, Condition::Appearing)
        .size(MODAL_SIZE, Condition::Appearing)
        .collapsible(false)
        .opened(&mut open)
        .build(|| {
            let mut changed = false;
            changed |= ui.checkbox("Redundant points", &mut checks.redundant_points);
            changed |= ui.checkbox(
                "Missing coincident constraints",
                &mut checks.missing_coincident,
            );
            changed |= ui.checkbox("Overlapping curves", &mut checks.overlapping_curves);
            changed |= ui.checkbox("Open loops", &mut checks.open_loops);
            changed |= ui.checkbox(
                "Self-intersecting loops",
                &mut checks.self_intersecting_loops,
            );
            if changed {
                actions.push(GuiShellAction::SketchDoctor(
                    GuiSketchDoctorAction::SetChecks(checks),
                ));
            }
            ui.separator();
            if ui.button("OK") {
                actions.push(GuiShellAction::SketchDoctor(
                    GuiSketchDoctorAction::RunDiagnosis,
                ));
            }
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchDoctor(
                    GuiSketchDoctorAction::CancelDiagnoseOptions,
                ));
            }
        });
    if !open {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::CancelDiagnoseOptions,
        ));
    }
}

fn draw_return_to_sketch_dialog(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    let [width, height] = ui.io().display_size;
    let size = [360., 140.];
    let pos = [(width - size[0]) * 0.5, (height - size[1]) * 0.5];
    let mut open = true;
    ui.window("Return To Sketch Environment")
        .position(pos, Condition::Appearing)
        .size(size, Condition::Appearing)
        .collapsible(false)
        .opened(&mut open)
        .build(|| {
            ui.text_wrapped(
                "Return to the sketch environment to manually edit and resolve the sketch geometry.",
            );
            ui.separator();
            if ui.button("OK") {
                actions.push(GuiShellAction::SketchDoctor(
                    GuiSketchDoctorAction::AcknowledgeReturnToSketch,
                ));
            }
        });
    if !open {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::AcknowledgeReturnToSketch,
        ));
    }
}

fn draw_close_loop_instruction(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    let [width, height] = ui.io().display_size;
    let size = [380., 150.];
    let pos = [(width - size[0]) * 0.5, (height - size[1]) * 0.5];
    let mut open = true;
    ui.window("Close Loop")
        .position(pos, Condition::Appearing)
        .size(size, Condition::Appearing)
        .collapsible(false)
        .opened(&mut open)
        .build(|| {
            ui.text_wrapped(
                "Select curves in order around the open profile. Right-click and choose OK to accept, or press Escape to cancel.",
            );
            ui.separator();
            if ui.button("OK") {
                actions.push(GuiShellAction::SketchDoctor(
                    GuiSketchDoctorAction::AcknowledgeCloseLoop,
                ));
            }
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchDoctor(
                    GuiSketchDoctorAction::CancelCloseLoop,
                ));
            }
        });
    if !open {
        actions.push(GuiShellAction::SketchDoctor(
            GuiSketchDoctorAction::CancelCloseLoop,
        ));
    }
}

fn selected_finding(panel: &GuiSketchDoctorPanel) -> Option<&super::GuiSketchDoctorFinding> {
    let id = panel.selected_finding?;
    panel.findings.iter().find(|finding| finding.id == id)
}
