// SPDX-License-Identifier: GPL-2.0-only
//! The Constraint Settings panel shows and changes the settings of the open sketch (#4430).

use super::{DesktopRuntime, document_settings::unchanged_actions};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::{
    ConstraintSettings, GuiShellAction, ShellPanelKind, fill_constraint_settings,
    follow_constraint_settings_edit, read_constraint_settings,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The panel with the current values. Without a document with sketches it stays empty, and the
    /// status bar tells the reason.
    pub(super) fn fill_constraint_settings_panel(&mut self) {
        let kind = ShellPanelKind::ConstraintSettings;
        let mut spec = PropertyPanelSpec::new(kind.command_id(), kind.title());
        match self.constraint_settings() {
            Ok(current) => fill_constraint_settings(&mut spec, &current),
            Err(reason) => self.status_message = reason,
        }
        spec.actions = unchanged_actions();
        self.shell.update_property_panel(spec);
    }

    /// The panel can refresh before a frame shows the last change, thus it reads the document.
    fn constraint_settings(&mut self) -> Result<ConstraintSettings, String> {
        let settings = self.read_active_sketch_settings()?;
        let settings = settings
            .ok_or("Constraint Settings: expected an active document with sketches, got none")?;
        Ok((self.workspace.sketch_options().clone(), settings))
    }

    /// A switch enables the fields that depend on it, and a button changes all types of its page.
    pub(super) fn follow_constraint_settings_edit(&mut self, field: &str) {
        if let Some(mut spec) = self.shell.property_panel().spec().cloned() {
            follow_constraint_settings_edit(&mut spec, field);
            self.shell.update_property_panel(spec);
        }
    }

    pub(super) fn apply_constraint_settings(
        &mut self,
        panel: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let panel = panel.ok_or("Constraint Settings: expected an open panel, got none")?;
        let before = self.constraint_settings()?;
        let (options, settings) = read_constraint_settings(panel, before.clone())?;
        if settings != before.1 {
            self.store_sketch_settings(settings)?;
        }
        if options != before.0 {
            self.run_action(&GuiShellAction::SetSketchOptions(options))?;
        }
        Ok("Applied Constraint Settings".into())
    }
}
