// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Make Uniform (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::{StyleColor, Ui};
pub use types::{GuiFreeformMakeUniformAction, GuiFreeformMakeUniformState};

const WINDOW_TITLE: &str = "Make Uniform";
const STATUS_PROMPT: &str = "Select freeform bodies to make uniform";

#[derive(Default)]
pub(crate) struct FreeformMakeUniformDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    presets_shown: bool,
}

impl DockableWindow for FreeformMakeUniformDialog {}

impl FreeformMakeUniformDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document.map(|_| STATUS_PROMPT)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
            GuiFreeformMakeUniformAction::Begin,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
                GuiFreeformMakeUniformAction::Cancel,
            )));
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() {
            return;
        }
        if self.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let height = 180.0_f32.min((area.bottom - area.top) - 12.0).max(152.0);
        widget_abi::fit_viewport_properties(ui, WINDOW_TITLE, area, [264.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;
        let selected_count = state
            .freeform_make_uniform
            .as_ref()
            .filter(|m| m.active)
            .map_or(0, |m| m.selected_body_count);

        Self::dockable_window(ui, WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                WINDOW_TITLE,
                "##freeform-make-uniform-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            draw_bodies_selector(ui, selected_count);
            ui.separator();
            let (ok_clicked, cancel_clicked) = draw_footer(ui, selected_count > 0);
            accepted = ok_clicked;
            cancelled = cancel_clicked;
        });

        if accepted {
            self.document = None;
            self.dock.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
                GuiFreeformMakeUniformAction::Commit,
            )));
        } else if cancelled || !open {
            self.close(actions);
        }
    }
}

fn draw_bodies_selector(ui: &Ui, selected_count: usize) {
    let active_color = ui.style_color(StyleColor::ButtonActive);
    let _lit = ui.push_style_color(StyleColor::Button, active_color);
    let _ = widget_abi::button(ui, "Bodies", [84.0, 22.0]);
    drop(_lit);
    ui.same_line_with_spacing(0.0, 8.0);
    let summary = if selected_count == 0 {
        "Select bodies (Active)".to_string()
    } else if selected_count == 1 {
        "1 Body".to_string()
    } else {
        format!("{selected_count} Bodies")
    };
    ui.text(summary);
}

fn draw_footer(ui: &Ui, ok_enabled: bool) -> (bool, bool) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
    let ok = {
        let _disabled = ui.begin_disabled(!ok_enabled);
        widget_abi::button(ui, "OK", [btn_w, 24.0])
    };
    ui.same_line_with_spacing(0.0, 6.0);
    let cancel = widget_abi::button(ui, "Cancel", [btn_w, 24.0]);
    (ok && ok_enabled, cancel)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn freeform_state(selected_body_count: usize) -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            freeform_make_uniform: Some(GuiFreeformMakeUniformState {
                active: true,
                selected_body_count,
                mesh_revision: 1,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn make_uniform_open_close_and_commit_enablement() {
        let mut dialog = FreeformMakeUniformDialog::default();
        let empty = freeform_state(0);
        let mut actions = Vec::new();

        dialog.open(&empty, &mut actions);
        assert_eq!(dialog.document, Some(1));
        assert_eq!(dialog.status_prompt(), Some(STATUS_PROMPT));
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
                GuiFreeformMakeUniformAction::Begin
            ))]
        );
        assert!(!GuiFreeformMakeUniformAction::Commit.enabled(&empty));

        let selected = freeform_state(1);
        assert!(GuiFreeformMakeUniformAction::Commit.enabled(&selected));

        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(dialog.document, None);
        assert_eq!(dialog.status_prompt(), None);
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
                GuiFreeformMakeUniformAction::Cancel
            ))]
        );
    }
}
