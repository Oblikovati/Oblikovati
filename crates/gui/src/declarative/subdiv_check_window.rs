// SPDX-License-Identifier: GPL-2.0-only
//! The window of Subdiv Check Model. It stays open beside the panels of the other tools, thus the
//! user edits a form and sees the result of the checks at the same time (#4405).

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_lifecycle::DockRegistry;
use crate::{GenericPropertyPanel, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::PropertyPanelSpec;

/// The name of the window for the docks.
pub(crate) const WINDOW: &str = "subdiv-check-panel";
/// The list of the faults needs more width than the fields of a tool.
pub(crate) const SIZE: [f32; 2] = [380., 560.];

/// The window with the fields that the host gave last.
#[derive(Default)]
pub(crate) struct SubdivCheckWindow {
    panel: GenericPropertyPanel,
    given: Option<PropertyPanelSpec>,
}

impl SubdivCheckWindow {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        let name = format!("Subdiv Check Model###{WINDOW}");
        self.panel.register_as(&name, registry)
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        commands: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.follow(commands.subdiv_check.as_ref());
        // The panels of the tools open at the left side of the area.
        self.panel
            .set_document_corner([area.right - SIZE[0], area.top]);
        let mut events = Vec::new();
        self.panel.draw(ui, None, &mut events);
        actions.extend(events.into_iter().map(GuiShellAction::SubdivCheck));
    }

    /// A text that the host did not accept yet stays in its field, thus only new fields replace
    /// the ones of the window.
    fn follow(&mut self, spec: Option<&PropertyPanelSpec>) {
        if self.given.as_ref() == spec && spec.is_some() == self.panel.is_open() {
            return;
        }
        self.given = spec.cloned();
        match spec {
            Some(spec) if self.panel.is_open() => self.panel.update_spec(spec.clone()),
            Some(spec) => self.panel.open(spec.clone()),
            None => self.panel.close(),
        }
    }
}
