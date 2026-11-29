// SPDX-License-Identifier: GPL-2.0-only
//! Shape Generator transient intro/notice modals and viewport mass HUD (#3918).
use super::types::{GuiShapeGeneratorAction, GuiShapeGeneratorState};
use crate::GuiShellAction;
use crate::application::document_creation::workspaces::WorkspaceArea;
use imgui::Ui;

const INTRO_TITLE: &str = "Shape Generator";
const NOTICE_TITLE: &str = "Shape Generator Notice";
const MASS_HUD_WINDOW: &str = "##shape-generator-mass-hud";

#[derive(Default)]
pub(super) struct ModalState {
    intro_popup_opened: bool,
    notice_popup_opened: bool,
}

impl ModalState {
    pub(super) fn draw_intro(
        &mut self,
        ui: &Ui,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if sg.intro_open && !self.intro_popup_opened {
            ui.open_popup(INTRO_TITLE);
            self.intro_popup_opened = true;
        }
        if !sg.intro_open {
            self.intro_popup_opened = false;
            return;
        }
        if let Some(_popup) = ui.begin_modal_popup(INTRO_TITLE) {
            ui.text_wrapped(
                "Shape Generator helps you create a lightweight structural reference shape based on loads, constraints, and mass reduction targets.",
            );
            ui.separator();
            if ui.button("OK") {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::AcknowledgeIntro,
                ));
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::CancelIntro,
                ));
                ui.close_current_popup();
            }
        }
    }

    pub(super) fn draw_notice(
        &mut self,
        ui: &Ui,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(message) = sg.notice.as_deref() else {
            self.notice_popup_opened = false;
            return;
        };
        if !self.notice_popup_opened {
            ui.open_popup(NOTICE_TITLE);
            self.notice_popup_opened = true;
        }
        if let Some(_popup) = ui.begin_modal_popup(NOTICE_TITLE) {
            ui.text_wrapped(message);
            ui.separator();
            if ui.button("OK") {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::DismissNotice,
                ));
                ui.close_current_popup();
            }
        }
    }
}

pub(super) fn draw_mass_hud(ui: &Ui, sg: &GuiShapeGeneratorState, area: WorkspaceArea) {
    let Some(result) = sg.study.result.as_ref() else {
        return;
    };
    let pos = [area.right - 260.0, area.top + 12.0];
    ui.window(MASS_HUD_WINDOW)
        .position(pos, imgui::Condition::Always)
        .bg_alpha(0.84)
        .no_decoration()
        .always_auto_resize(true)
        .no_nav()
        .build(|| {
            ui.text("Shape Generator Result");
            ui.separator();
            ui.text(format!("Original Mass: {:.4} kg", result.original_mass_kg));
            ui.text(format!("New Mass: {:.4} kg", result.new_mass_kg));
            ui.text(format!(
                "Mass Reduction: {:.1}%",
                result.mass_reduction_percent
            ));
        });
}
