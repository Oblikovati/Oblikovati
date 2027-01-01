// SPDX-License-Identifier: GPL-2.0-only
//! The open panel of a selection tool (#4405).

use super::{
    PickTool, Takes,
    options::{CLEAR, PickOptions},
};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity, UnitsOfMeasure};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the panel of `tool` with its usual values. A tool without options starts directly.
    pub(super) fn open_pick_panel(&mut self, tool: &PickTool) {
        self.frame.pick_tools.options = PickOptions::of(tool.panel_kind());
        if let Some(panel) = self.pick_panel(tool) {
            self.shell.open_property_panel(panel);
        }
    }

    fn pick_panel(&self, tool: &PickTool) -> Option<PropertyPanelSpec> {
        let units = self.part_units()?;
        self.frame.pick_tools.options.panel(tool, &units)
    }

    fn part_units(&self) -> Option<UnitsOfMeasure> {
        let part = self.workspace.active_document()?.as_part()?;
        Some(part.document().parameters().units().clone())
    }

    pub(in crate::runtime) fn pick_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let tool = self.frame.pick_tools.tool;
        // Another window makes the panel of Pick Locator.
        let tool = tool.filter(|tool| tool.panel_kind().is_some());
        tool.zip(spec)
            .is_some_and(|(tool, spec)| spec.command_id == tool.command)
    }

    /// The picks follow an option at once. `false` when another panel is open.
    pub(in crate::runtime) fn edit_pick_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        let tool = self.frame.pick_tools.tool;
        let Some(tool) = tool.filter(|_| self.pick_panel_is_open()) else {
            return false;
        };
        let changed = match field {
            CLEAR => {
                self.clear_chain();
                Ok(())
            }
            _ => self.change_pick_option(tool, field, value),
        };
        if let Err(reason) = changed {
            self.status_message = reason;
        }
        true
    }

    fn clear_chain(&mut self) {
        self.frame.pick_tools.chain_start = None;
        self.show_picked(Vec::new());
    }

    fn change_pick_option(
        &mut self,
        tool: &PickTool,
        field: &str,
        value: &PanelValue,
    ) -> Result<(), String> {
        let units = self.part_units().ok_or("expected an open part")?;
        self.frame.pick_tools.options.edit(field, value, &units)?;
        let panel = self.frame.pick_tools.options.panel(tool, &units);
        if let Some(panel) = panel {
            self.shell.update_property_panel(panel);
        }
        if tool.takes == Takes::Chain {
            self.refresh_chain()?;
        }
        Ok(())
    }

    /// Pick the typed name. OK also closes the panel, and the tool goes on with its options.
    /// `false` when another panel is open.
    pub(in crate::runtime) fn commit_pick_panel(&mut self, keep_open: bool) -> bool {
        if !self.pick_panel_is_open() {
            return false;
        }
        match self.pick_by_name() {
            Err(reason) => {
                let command = self.frame.pick_tools.tool.map_or("", |tool| tool.command);
                let diagnostic = Diagnostic::new(Severity::Error, command, &reason);
                self.shell.property_panel_mut().push_diagnostic(diagnostic);
                self.status_message = reason;
            }
            Ok(_) if keep_open => {}
            Ok(_) => self.shell.close_property_panel(),
        }
        true
    }
}

#[cfg(test)]
#[path = "panel_tests.rs"]
mod tests;
