// SPDX-License-Identifier: GPL-2.0-only
//! Enter for the spline tools, and the message for a spline with too few points (#4430).

use super::DesktopRuntime;
use oblikovati_gui::{GuiSheetNotice, notice_command};
use oblikovati_workspace::DocumentFiles;

const TOO_FEW_POINTS: &str =
    "The spline could not be created, because at least two points were not defined.";

/// The tools that draw a spline through points or along control vertices.
pub(super) fn draws_spline(command: &str) -> bool {
    matches!(command, "Sketch.Spline" | "Sketch.Spline.ControlVertex")
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Enter finishes the active spline tool, and the tool starts again for the next spline. The
    /// tool has no typed size, thus the router gives it no keys. Before the first point, the tool
    /// has nothing to finish and keeps its prompt.
    pub(super) fn finish_spline_by_key(&mut self) -> bool {
        let tool = self.active_sketch_tool();
        let is_spline = tool.is_some_and(|tool| draws_spline(&tool));
        if is_spline && !self.sketch_picks("points").is_empty() {
            self.finish_sketch_tool(true);
        }
        is_spline
    }

    /// Refuse to finish a spline with only one point: tell the cause, and start the tool again at
    /// its first point. False when the tool can finish.
    pub(super) fn refuses_short_spline(&mut self, command: &str) -> bool {
        if !draws_spline(command) || self.sketch_picks("points").len() != 1 {
            return false;
        }
        self.restart_sketch_tool(command, Some(self.kept_sizes()));
        self.shell.close_property_panel();
        self.status_message = self.resting_status();
        self.frame.scene_dirty = true;
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Create Spline",
            text: TOO_FEW_POINTS.into(),
            answer: "Cancel",
        });
        true
    }

    /// Enter is the first button of the message. False when no message is open.
    pub(super) fn accept_sheet_notice(&mut self) -> bool {
        let title = self.frame.sheet_notice.as_ref().map(|notice| notice.title);
        let is_open = self.close_sheet_notice();
        if let Some(command) = title.and_then(notice_command)
            && let Err(cause) = self.start_command(command)
        {
            self.status_message = cause;
        }
        is_open
    }

    /// Close the message, and show the active sketch tool again. False when no message is open.
    pub(super) fn close_sheet_notice(&mut self) -> bool {
        if self.frame.sheet_notice.take().is_none() {
            return false;
        }
        if self.active_sketch_tool().is_some() {
            self.frame.popup_open = false;
            self.show_sketch_tool_panel();
            self.select_refused_chamfer_value();
        }
        self.show_failed_polygon();
        true
    }
}
