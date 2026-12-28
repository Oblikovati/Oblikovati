// SPDX-License-Identifier: GPL-2.0-only
//! Present the template chooser modal.
use super::{GuiCommandState, GuiShellAction, TemplateChooser};
use crate::accessible_controls::AccessibleControls;
use crate::icons::GuiRibbonIcons;
use imgui::{Condition, Key, Ui};

const TITLE: &str = "New document";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ProjectsReturn {
    #[default]
    None,
    WaitingForOpen,
    WaitingForClose,
}

impl TemplateChooser {
    pub(crate) fn request(&mut self) {
        self.clear_gallery_navigation();
        self.requested = true;
    }

    pub(crate) fn sync_projects_panel(&mut self, projects_open: bool) {
        match self.projects_return {
            ProjectsReturn::None => {}
            ProjectsReturn::WaitingForOpen if projects_open => {
                self.projects_return = ProjectsReturn::WaitingForClose;
            }
            ProjectsReturn::WaitingForClose if !projects_open => {
                self.projects_return = ProjectsReturn::None;
                self.request();
            }
            ProjectsReturn::WaitingForOpen | ProjectsReturn::WaitingForClose => {}
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: &GuiRibbonIcons,
    ) {
        self.sync_active_project(state);
        if ui.io().key_ctrl && ui.is_key_pressed(Key::N) && !state.transaction_open {
            self.request();
        }
        self.chooser(ui, state, actions, icons);
    }

    fn chooser(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: &GuiRibbonIcons,
    ) {
        self.open_requested_chooser(ui, state, actions);
        let Some(_dialog) = ui.modal_dialog(TITLE) else {
            self.clear_gallery_navigation();
            return;
        };
        if self.selected.is_none() {
            self.restore_project_selection(state);
        }
        self.contents(ui, state, icons);
        self.buttons(ui, state, actions);
    }

    fn open_requested_chooser(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if std::mem::take(&mut self.requested) && !state.transaction_open {
            actions.push(GuiShellAction::ReadProjectTemplates);
            self.reveal_project_folder(state);
            self.restore_project_selection(state);
            ui.open_popup(TITLE);
            dialog_geometry(ui);
        }
    }

    /// A frame must follow so a nested dialog opens or returns without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.requested || self.gallery_scroll_frames > 0
    }
}

fn dialog_geometry(ui: &Ui) {
    let size = [
        820_f32.min(ui.io().display_size[0] - 24.),
        400_f32.min(ui.io().display_size[1] - 24.),
    ];
    let position = std::array::from_fn(|axis| (ui.io().display_size[axis] - size[axis]) * 0.5);
    crate::widget_abi::window_geometry(ui, position, size, Condition::Appearing);
}

pub(super) fn draw_projects_button(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let enabled = !state.transaction_open;
    ui.same_line();
    let disabled = ui.begin_disabled(!enabled);
    let pressed = crate::widget_abi::button(ui, "Projects", [0.; 2]);
    crate::accessibility::record_button(ui, "Projects", enabled);
    drop(disabled);
    if pressed && enabled {
        actions.push(crate::ShellPanelKind::Projects.open_action());
        return true;
    }
    false
}
