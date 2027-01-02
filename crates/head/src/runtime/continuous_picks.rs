// SPDX-License-Identifier: GPL-2.0-only
//! The clicks of a tool that makes one feature after the other without its OK button (#4405).
//!
//! When the tool has the picks that it needs, the next plain click makes the feature and is the
//! first pick of the next one. A click with Ctrl or Shift adds a pick to the open feature.

use super::{DesktopRuntime, shell_actions::command_names::panel_name};
use oblikovati_command_core::{SelectorKind, ToolLaunchMode};
use oblikovati_workspace::DocumentFiles;

/// A tool that continues after a click, and the picks that complete its feature.
struct ContinuousTool {
    command: &'static str,
    field: &'static str,
    complete: usize,
    /// True for a pick that takes part. A loft through closed profiles takes all plain clicks.
    continues: fn(&str) -> bool,
}

const TOOLS: &[ContinuousTool] = &[ContinuousTool {
    command: "Create.Loft",
    field: "sections",
    complete: 2,
    continues: SelectorKind::is_open_section,
}];

#[derive(Default)]
pub(super) struct ContinuousPicks {
    tool: Option<&'static ContinuousTool>,
    /// The user held Ctrl or Shift at the last click.
    adds: bool,
}

impl ContinuousPicks {
    pub(super) fn note_command(&mut self, command: &str) {
        let command = panel_name(command);
        self.tool = TOOLS.iter().find(|tool| tool.command == command);
    }

    pub(super) const fn note_click(&mut self, adds: bool) {
        self.adds = adds;
    }

    /// True when a plain click on `field` can start the next feature, because `picks` complete
    /// this one.
    fn is_complete(&self, field: &str, picks: &[String]) -> bool {
        let tool = self.tool.filter(|tool| !self.adds && tool.field == field);
        tool.is_some_and(|tool| {
            picks.len() >= tool.complete && picks.iter().all(|pick| (tool.continues)(pick))
        })
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Make the open feature when a plain click on `clicked` starts the next one.
    pub(super) fn finish_feature_before(
        &mut self,
        field: &str,
        clicked: &[String],
    ) -> Result<(), String> {
        let picks = self.selected_items(field);
        let is_complete = self.frame.continuous_picks.is_complete(field, &picks);
        let is_same = clicked.iter().any(|item| picks.contains(item));
        if !is_complete || is_same || !self.makes_new_feature() {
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
