// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Export Objects dialog for Part Author Export Objects (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use std::collections::BTreeSet;
pub use types::{
    GuiExportObjectCategory, GuiExportObjectItem, GuiExportObjectsAction, GuiExportObjectsSort,
    GuiExportObjectsState,
};

#[derive(Default)]
pub(crate) struct ExportObjectsDialog {
    pub(super) dock: crate::dockable_lifecycle::DockableState,
    pub(super) document: Option<u64>,
    pub(super) sort: GuiExportObjectsSort,
    pub(super) selected_key: Option<String>,
    pub(super) expanded_categories: BTreeSet<GuiExportObjectCategory>,
    presets_shown: bool,
}

impl DockableWindow for ExportObjectsDialog {}

impl ExportObjectsDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Export Objects", &self.dock)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.document = state.document;
        self.sort = GuiExportObjectsSort::Default;
        self.selected_key = None;
        self.expanded_categories.clear();
        self.dock.set_open(self.document.is_some());
        if self.document.is_some() {
            actions.push(GuiShellAction::ExportObjects(GuiExportObjectsAction::Open));
        }
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::ExportObjects(
                GuiExportObjectsAction::Cancel,
            ));
        }
        self.selected_key = None;
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_some()
            && (self.document != state.document || state.authoring != GuiAuthoringContext::Part)
        {
            self.close(actions);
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
        self.synchronize(state, actions);
        if self.document.is_none() {
            return;
        }
        let height = 430.0_f32.min((area.bottom - area.top) - 16.0).max(300.0);
        widget_abi::fit_viewport_properties(ui, "Export Objects", area, [340.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Export Objects", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let _ = draw_properties_header(
                ui,
                icons,
                "Export Objects",
                "##export-objects-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_sort_selector(ui);
            ui.separator();
            self.draw_object_tree(ui, state, actions);
            ui.separator();
            self.draw_status_buttons(ui, actions);
            ui.separator();
            self.draw_footer(ui, state, actions);
        });
        if !open {
            self.close(actions);
        }
    }
}
