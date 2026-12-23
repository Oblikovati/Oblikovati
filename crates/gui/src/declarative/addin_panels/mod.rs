// SPDX-License-Identifier: GPL-2.0-only
//! The windows, task panels, and dialogs that the add-ins declare (#4411).
//!
//! The add-in describes the content and the host draws it with its own controls. The description
//! stays in the workspace; this module keeps only what the window needs between two frames.

mod canvas;
mod containers;
mod dialogs;
mod grid_layout;
mod inputs;
mod lists;
mod pen;
mod plot;
mod plot_scale;
mod readouts;
#[cfg(test)]
mod tests;
mod text_drafts;
mod windows;

use self::{text_drafts::TextDrafts, windows::AddInWindow};
use super::DeclarativeGuiEvent;
use crate::{GuiFrameEngine, dockable_lifecycle::DockRegistry};
use imgui::Ui;
use oblikovati_command_core::AddInPanelSpecs;
use oblikovati_command_core::CommandCatalog;
use std::collections::BTreeMap;

/// The add-in panels of one main window.
#[derive(Default)]
pub(crate) struct AddInPanels {
    specs: AddInPanelSpecs,
    windows: BTreeMap<String, AddInWindow>,
    drafts: TextDrafts,
    /// The title of the modal dialog that ImGui shows now.
    open_modal: Option<String>,
}

impl AddInPanels {
    fn set_specs(
        &mut self,
        specs: AddInPanelSpecs,
        registry: &mut DockRegistry,
    ) -> Result<(), String> {
        let shown = |id: &str| specs.windows.iter().any(|window| window.id == id);
        self.windows.retain(|id, _| shown(id));
        for spec in &specs.windows {
            if let Some(window) = self.windows.get(&spec.id) {
                window.set_title(spec)?;
                continue;
            }
            let window = AddInWindow::registered(spec, registry)?;
            self.windows.insert(spec.id.clone(), window);
        }
        self.specs = specs;
        let specs = &self.specs;
        self.drafts.keep_panels(|id| {
            specs.windows.iter().any(|panel| panel.id == id)
                || specs.task_panels.iter().any(|panel| panel.id == id)
                || specs.modals.iter().any(|panel| panel.id == id)
        });
        Ok(())
    }

    /// Give each new window its first place, before ImGui draws the dock areas.
    pub(crate) fn sync_before_docking(&mut self) {
        for spec in &self.specs.windows {
            if let Some(window) = self.windows.get_mut(&spec.id) {
                window.place(spec, &self.specs.windows);
            }
        }
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        commands: Option<&CommandCatalog>,
        out: &mut Vec<DeclarativeGuiEvent>,
    ) {
        for spec in &self.specs.windows {
            if let Some(window) = self.windows.get(&spec.id) {
                window.draw(ui, spec, (commands, &mut self.drafts), out);
            }
        }
        for panel in &self.specs.task_panels {
            dialogs::draw_task_panel(ui, panel, (commands, &mut self.drafts), out);
        }
        // A dialog blocks the panels below it, thus the last one is the only one with an effect.
        let modal = self.specs.modals.last();
        dialogs::draw_modal(ui, modal, (&mut self.open_modal, &mut self.drafts), out);
    }
}

impl GuiFrameEngine {
    /// Show the panels of the add-ins from the next frame on.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_command_core::AddInPanelSpecs;
    /// use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.set_addin_panels(AddInPanelSpecs::default()).unwrap();
    /// ```
    pub fn set_addin_panels(&mut self, specs: AddInPanelSpecs) -> Result<(), String> {
        let (panels, registry) = self.addin_panel_owners();
        panels.set_specs(specs, registry)
    }
}
