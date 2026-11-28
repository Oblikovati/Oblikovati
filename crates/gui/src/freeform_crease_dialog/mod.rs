// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Crease Edges and Uncrease Edges (#3918).
pub(crate) mod ribbon_menu;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
pub use types::{GuiFreeformCreaseMode, GuiFreeformCreaseState};

#[derive(Default)]
pub(crate) struct FreeformCreaseDialog {
    dock_crease: crate::dockable_lifecycle::DockableState,
    dock_uncrease: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    mode: Option<GuiFreeformCreaseMode>,
    presets_shown: bool,
}

impl DockableWindow for FreeformCreaseDialog {}

impl FreeformCreaseDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Crease", &self.dock_crease)?;
        registry.register::<Self>("Uncrease", &self.dock_uncrease)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        self.mode.map(GuiFreeformCreaseMode::status_prompt)
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        mode: GuiFreeformCreaseMode,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.mode = Some(mode);
        self.dock_crease
            .set_open(mode == GuiFreeformCreaseMode::Crease);
        self.dock_uncrease
            .set_open(mode == GuiFreeformCreaseMode::Uncrease);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::BeginCrease(
            mode,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.mode = None;
            self.dock_crease.set_open(false);
            self.dock_uncrease.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::CancelCrease));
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
        let Some(mode) = self.mode else {
            return;
        };
        if self.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            self.close(actions);
            return;
        }
        let title = mode.title();
        let height = 180.0_f32.min((area.bottom - area.top) - 12.0).max(152.0);
        widget_abi::fit_viewport_properties(ui, title, area, [264.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;
        let selected_count = state
            .freeform_crease
            .as_ref()
            .filter(|c| c.mode == Some(mode))
            .map_or(0, |c| c.selected_edge_count);
        let loop_selected = state
            .freeform_crease
            .as_ref()
            .filter(|c| c.mode == Some(mode))
            .is_some_and(|c| c.loop_selected);

        Self::dockable_window(ui, title, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                title,
                "##freeform-crease-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            draw_selection_collector(ui, mode, selected_count, loop_selected);
            ui.separator();
            let (ok_clicked, cancel_clicked) = draw_footer(ui, selected_count > 0);
            accepted = ok_clicked;
            cancelled = cancel_clicked;
        });

        if accepted {
            self.document = None;
            self.mode = None;
            self.dock_crease.set_open(false);
            self.dock_uncrease.set_open(false);
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::CommitCrease));
        } else if cancelled || !open {
            self.close(actions);
        }
    }
}

fn draw_selection_collector(
    ui: &Ui,
    mode: GuiFreeformCreaseMode,
    selected_count: usize,
    loop_selected: bool,
) {
    let label = mode.collector_label();
    let status = if selected_count == 0 {
        format!("{label}: Select {}", label.to_lowercase())
    } else if loop_selected {
        format!("{label}: {selected_count} selected (Loop)")
    } else {
        format!("{label}: {selected_count} selected")
    };
    ui.text(status);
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

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn crease_and_uncrease_open_close_and_emit_actions() {
        let mut dialog = FreeformCreaseDialog::default();
        let state = freeform_state();
        let mut actions = Vec::new();

        dialog.open(&state, GuiFreeformCreaseMode::Crease, &mut actions);
        assert_eq!(dialog.mode, Some(GuiFreeformCreaseMode::Crease));
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::BeginCrease(
                GuiFreeformCreaseMode::Crease
            ))]
        );

        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(dialog.mode, None);
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::CancelCrease)]
        );

        actions.clear();
        dialog.open(&state, GuiFreeformCreaseMode::Uncrease, &mut actions);
        assert_eq!(dialog.mode, Some(GuiFreeformCreaseMode::Uncrease));
        assert_eq!(
            dialog.status_prompt(),
            Some("Select creased edges to uncrease")
        );
    }
}
