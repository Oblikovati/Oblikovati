// SPDX-License-Identifier: GPL-2.0-only
//! The clicks of a tool that makes one feature after the other without its OK button (#4405).
//!
//! When the tool has the picks that it needs, the next plain click makes the feature and is the
//! first pick of the next one. A click with Ctrl or Shift adds a pick to the open feature.

use super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_workspace::DocumentFiles;

/// A tool that continues after a click, and the picks that complete its feature.
struct ContinuousTool {
    /// The command of the user. Two commands can have one panel, and only one of them continues.
    command: &'static str,
    field: &'static str,
    complete: usize,
}

const TOOLS: &[ContinuousTool] = &[ContinuousTool {
    command: "Surface.Skin",
    field: "uCurves",
    complete: 2,
}];

#[derive(Default)]
pub(super) struct ContinuousPicks {
    tool: Option<&'static ContinuousTool>,
    /// The user held Ctrl or Shift at the last click.
    adds: bool,
}

impl ContinuousPicks {
    pub(super) fn note_command(&mut self, command: &str) {
        self.tool = TOOLS.iter().find(|tool| tool.command == command);
    }

    pub(super) const fn note_click(&mut self, adds: bool) {
        self.adds = adds;
    }

    /// The number of picks that completes `field`, when a plain click can start the next feature.
    fn complete_count(&self, field: &str) -> Option<usize> {
        let tool = self.tool.filter(|tool| !self.adds && tool.field == field)?;
        Some(tool.complete)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Make the open feature when a plain click on `clicked` starts the next one.
    pub(super) fn finish_feature_before(
        &mut self,
        field: &str,
        clicked: &[String],
    ) -> Result<(), String> {
        let count = self.frame.continuous_picks.complete_count(field);
        let Some(count) = count.filter(|_| self.makes_new_feature()) else {
            return Ok(());
        };
        let picks = self.selected_items(field);
        let is_same = clicked.iter().any(|item| picks.contains(item));
        if picks.len() < count || is_same {
            return Ok(());
        }
        self.commit_part_panel(true)?;
        self.show_tool_panel();
        Ok(())
    }

    fn makes_new_feature(&self) -> bool {
        let tool = self.workspace.repl().active_tool();
        tool.is_some_and(|tool| tool.launch_mode() == ToolLaunchMode::Create)
    }
}

#[cfg(test)]
#[path = "continuous_picks_tests.rs"]
mod tests;
