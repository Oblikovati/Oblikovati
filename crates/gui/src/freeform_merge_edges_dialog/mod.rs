// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Merge Edges (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
pub use types::{GuiFreeformMergeMode, GuiFreeformMergeSet};

const WINDOW_TITLE: &str = "Merge Edge";

#[derive(Default)]
pub(crate) struct FreeformMergeEdgesDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    active_set: GuiFreeformMergeSet,
    mode: GuiFreeformMergeMode,
    set1_count: usize,
    set2_count: usize,
    presets_shown: bool,
}

impl DockableWindow for FreeformMergeEdgesDialog {}

impl FreeformMergeEdgesDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.active_set.status_prompt())
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.active_set = GuiFreeformMergeSet::Set1;
        self.mode = GuiFreeformMergeMode::ToMiddle;
        self.set1_count = 0;
        self.set2_count = 0;
        self.dock.set_open(true);
    }

    pub(crate) fn close(&mut self, _actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.active_set = GuiFreeformMergeSet::Set1;
            self.mode = GuiFreeformMergeMode::ToMiddle;
            self.set1_count = 0;
            self.set2_count = 0;
            self.dock.set_open(false);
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
        let height = 248.0_f32.min((area.bottom - area.top) - 12.0).max(204.0);
        widget_abi::fit_viewport_properties(ui, WINDOW_TITLE, area, [264.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;
        let ok_enabled = self.set1_count > 0 && self.set2_count > 0;

        Self::dockable_window(ui, WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                WINDOW_TITLE,
                "##freeform-merge-edges-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_edge_sets(ui);
            ui.separator();
            self.draw_mode_section(ui);
            ui.separator();
            let (ok_clicked, cancel_clicked) = draw_footer(ui, ok_enabled);
            accepted = ok_clicked;
            cancelled = cancel_clicked;
        });

        if accepted || cancelled || !open {
            self.close(actions);
        }
    }

    fn draw_edge_sets(&mut self, ui: &Ui) {
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 4.0) * 0.5).floor().max(56.0);
        if toggle_button(
            ui,
            "Set 1##ff-merge-set-1",
            self.active_set == GuiFreeformMergeSet::Set1,
            [btn_w, 22.0],
        ) {
            self.active_set = GuiFreeformMergeSet::Set1;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "Set 2##ff-merge-set-2",
            self.active_set == GuiFreeformMergeSet::Set2,
            [btn_w, 22.0],
        ) {
            self.active_set = GuiFreeformMergeSet::Set2;
        }
        ui.text(format!(
            "Set 1: {}  |  Set 2: {}",
            selection_summary(self.set1_count),
            selection_summary(self.set2_count),
        ));
    }

    fn draw_mode_section(&mut self, ui: &Ui) {
        ui.text(format!("Mode: {}", self.mode.label()));
        let avail = ui.content_region_avail()[0].max(120.0);
        let btn_w = ((avail - 4.0) * 0.5).floor().max(56.0);
        if toggle_button(
            ui,
            "To Edge##ff-merge-mode-edge",
            self.mode == GuiFreeformMergeMode::ToEdge,
            [btn_w, 22.0],
        ) {
            self.mode = GuiFreeformMergeMode::ToEdge;
        }
        ui.same_line_with_spacing(0.0, 4.0);
        if toggle_button(
            ui,
            "To Middle##ff-merge-mode-middle",
            self.mode == GuiFreeformMergeMode::ToMiddle,
            [btn_w, 22.0],
        ) {
            self.mode = GuiFreeformMergeMode::ToMiddle;
        }
    }
}

fn selection_summary(count: usize) -> String {
    if count == 0 {
        "Empty".to_string()
    } else {
        format!("{count} selected")
    }
}

fn toggle_button(ui: &Ui, label: &str, selected: bool, size: [f32; 2]) -> bool {
    let color = if selected {
        ui.style_color(imgui::StyleColor::ButtonActive)
    } else {
        ui.style_color(imgui::StyleColor::Button)
    };
    let _c = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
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
    use crate::GuiFreeformAction;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn opens_with_to_middle_set1_and_updates_status_prompt_for_set2() {
        let mut dialog = FreeformMergeEdgesDialog::default();
        assert_eq!(dialog.status_prompt(), None);

        let state = freeform_state();
        dialog.open(&state);
        assert_eq!(dialog.mode, GuiFreeformMergeMode::ToMiddle);
        assert_eq!(dialog.active_set, GuiFreeformMergeSet::Set1);
        assert_eq!(dialog.status_prompt(), Some("Select edges for Set 1"));

        dialog.mode = GuiFreeformMergeMode::ToEdge;
        dialog.active_set = GuiFreeformMergeSet::Set2;
        assert_eq!(dialog.mode.label(), "To Edge");
        assert_eq!(dialog.status_prompt(), Some("Select edges for Set 2"));

        dialog.mode = GuiFreeformMergeMode::ToMiddle;
        assert_eq!(dialog.mode.label(), "To Middle");

        let mut actions = Vec::new();
        dialog.close(&mut actions);
        assert_eq!(dialog.status_prompt(), None);
        assert!(actions.is_empty());
    }

    #[test]
    fn open_merge_edges_requires_freeform_authoring_context() {
        let mut state = freeform_state();
        assert!(GuiFreeformAction::OpenMergeEdges.enabled(&state));

        state.authoring = GuiAuthoringContext::Part;
        assert!(!GuiFreeformAction::OpenMergeEdges.enabled(&state));

        state.authoring = GuiAuthoringContext::Freeform;
        state.transaction_open = true;
        assert!(!GuiFreeformAction::OpenMergeEdges.enabled(&state));
    }
}
