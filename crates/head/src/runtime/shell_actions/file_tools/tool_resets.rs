// SPDX-License-Identifier: GPL-2.0-only
//! Tool Resets: give the tools and the questions of the application their first values (#4405).

use super::{DesktopRuntime, note};
use crate::runtime::{object_looks, prompt_preferences};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_gui::{FACTORY_RESET_TITLE, notice_command};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "Tools.ToolResets";
const RESET_ALL: &str = "Tools.ResetAllToolOptions";
const RESET_ALL_LABEL: &str = "Reset All Tool Options";
const SCOPE: &str = "Factory Reset also deletes the named presets and the answers to the questions \
                     that do not show again.";
const QUESTION: &str = "All tool options, the named presets, and the answers to the questions that \
                        do not show again go back to their first values. You cannot undo this.";

pub(super) fn panel() -> PropertyPanelSpec {
    let button = |label: &str| PanelControlSpec::Button {
        id: label.into(),
        label: label.into(),
        enabled: true,
    };
    let controls = vec![
        button(RESET_ALL_LABEL),
        button(FACTORY_RESET_TITLE),
        note("Scope", SCOPE.into()),
    ];
    object_looks::options_panel([COMMAND, "Tool Resets"], controls)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_reset_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            COMMAND => self.open_file_panel(panel()),
            RESET_ALL => self.reset_tool_options()?,
            _ if Some(command) == notice_command(FACTORY_RESET_TITLE) => self.factory_reset()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Run a button of the panel. Only Factory Reset asks first, because it deletes presets.
    pub(super) fn press_reset_button(&mut self, field: &str) -> bool {
        match field {
            RESET_ALL_LABEL => {
                if let Err(cause) = self.reset_tool_options() {
                    self.status_message = cause;
                }
            }
            FACTORY_RESET_TITLE => self.ask_deletion(FACTORY_RESET_TITLE, QUESTION),
            _ => return false,
        }
        true
    }

    fn reset_tool_options(&mut self) -> Result<(), String> {
        self.frame.panel_presets.forget_used();
        self.keep_presets()?;
        self.frame.clean_up = Default::default();
        self.keep_clean_up_choice()?;
        self.reset_checkpoint_options()?;
        self.status_message = "All tool options have their first values".into();
        Ok(())
    }

    fn factory_reset(&mut self) -> Result<(), String> {
        self.frame.panel_presets = Default::default();
        self.frame.prompt_preferences = Default::default();
        if let Some(options) = &self.frame.prompt_prefs_path {
            prompt_preferences::save_to_path(options, self.frame.prompt_preferences)?;
        }
        self.reset_tool_options()
    }
}

#[cfg(test)]
#[path = "tool_resets_tests.rs"]
mod tests;
