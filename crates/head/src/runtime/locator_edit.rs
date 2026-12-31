// SPDX-License-Identifier: GPL-2.0-only
//! Open a locator of the document again and change its options, as one step (#4405).

use super::LocatorTool;
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Instant, Vec3};
use oblikovati_workspace::DocumentFiles;

/// The command, the items, the changed fields, and the view direction of a new locator.
type Draft<'a> = (&'a str, &'a [String], &'a [(String, PanelValue)], [f64; 3]);

/// The locator, the changed fields, and the view direction.
type Change<'a> = (u64, &'a [(String, PanelValue)], [f64; 3]);

impl LocatorTool {
    /// The new locator that the tool makes; `None` while it changes a locator of the document.
    pub(super) fn draft(&self) -> Option<Draft<'_>> {
        let new = (
            self.command.as_str(),
            &*self.anchors,
            &*self.options,
            self.view,
        );
        self.edited.is_none().then_some(new)
    }

    /// The locator that the tool changes, its changed fields, and the view direction.
    pub(super) fn change(&self) -> Option<Change<'_>> {
        Some((self.edited?, &self.options, self.view))
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the panel of a locator with its options.
    pub(super) fn open_locator(&mut self, id: u64) -> Result<(), String> {
        let document = self.workspace.active_document();
        let document = document.ok_or("Edit Locator: expected an open part")?;
        let part = document.as_part().ok_or("Edit Locator: expected a part")?;
        let command = part.document().locator_command(id);
        let command = command.ok_or_else(|| format!("locator {id}: expected a locator"))?;
        let panel = part.document().changed_locator_panel(id, &[]);
        let mut tool = LocatorTool::new(command, document.id());
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        let panel = panel.ok_or("This locator has no options")?;
        (tool.edited, tool.is_finished) = (Some(id), true);
        tool.view = Vec3::sub(self.current_camera.target, self.current_camera.eye);
        self.frame.locators.tool = Some(tool);
        self.shell.open_property_panel(panel);
        self.status_message = "Change the options of the locator".into();
        Ok(())
    }

    /// The locator of the document that the running tool changes.
    pub(super) fn edited_locator(&self) -> Option<u64> {
        self.running_locator_tool()?.edited
    }

    /// Put the changed options into the document. Without a change the history gets no step.
    pub(super) fn keep_changed_locator(&mut self, id: u64) -> Result<(), String> {
        let Some(tool) = &mut self.frame.locators.tool else {
            return Ok(());
        };
        let (document, view) = (tool.document, tool.view);
        let changes = std::mem::take(&mut tool.options);
        self.frame.locators.key = None;
        if changes.is_empty() {
            return Ok(());
        }
        let change = self.workspace.edit_part(document, "Edit Locator", |part| {
            part.change_locator((id, &changes, view))
        });
        change.map(|_| ()).map_err(|cause| cause.to_string())
    }

    /// A double-click on a label opens its locator. Each other press goes to the selection.
    pub(super) fn try_open_pressed_locator(&mut self, position: [i32; 2]) -> bool {
        let Some(id) = self.locator_below(position) else {
            return false;
        };
        let last = &mut self.frame.locators.last_press;
        if !last.is_doubled_by(Instant::now(), position) {
            return false;
        }
        if let Err(reason) = self.open_locator(id) {
            self.status_message = reason;
        }
        true
    }
}
