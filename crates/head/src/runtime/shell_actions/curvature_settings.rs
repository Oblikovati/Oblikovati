// SPDX-License-Identifier: GPL-2.0-only
//! The Curvature Settings window of the open sketch (#4430).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::CurvatureCombLook;
use oblikovati_gui::{GuiCurvatureChange, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Use a control of the window; `None` for each other action.
    pub(in crate::runtime) fn curvature_settings_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::CurvatureSettings(change) = action else {
            return None;
        };
        Some(self.change_curvature_settings(*change))
    }

    fn change_curvature_settings(&mut self, change: GuiCurvatureChange) -> Result<(), String> {
        match change {
            GuiCurvatureChange::Open => self.open_curvature_settings(),
            GuiCurvatureChange::Preview(look) => self.show_comb_look(look),
            GuiCurvatureChange::Apply(look) => {
                self.show_comb_look(look)?;
                self.frame.curvature_settings = Some(look);
                Ok(())
            }
            GuiCurvatureChange::Accept(look) => {
                self.frame.curvature_settings = None;
                self.show_comb_look(look)
            }
            // The combs can show a look that the user did not apply.
            GuiCurvatureChange::Cancel => self.cancel_curvature_settings(),
        }
    }

    fn open_curvature_settings(&mut self) -> Result<(), String> {
        let shown = self
            .workspace
            .curvature_comb_look()
            .ok_or("Curvature Settings: expected an active part, got none")?;
        self.frame.curvature_settings = Some(shown);
        Ok(())
    }

    fn cancel_curvature_settings(&mut self) -> Result<(), String> {
        match self.frame.curvature_settings.take() {
            Some(applied) => self.show_comb_look(applied),
            None => Ok(()),
        }
    }

    fn show_comb_look(&mut self, look: CurvatureCombLook) -> Result<(), String> {
        let changed = self.workspace.set_curvature_comb_look(look);
        changed.map_err(|cause| cause.to_string())?;
        self.show_accepted_scene()
    }
}
