// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button while the Line command draws in a 2D sketch (#4430).

use super::{
    DesktopRuntime, marking_menu::OpenMenu, sketch_marks::DRAG_START_PIXELS,
    sketch_tool_input::LINE,
};
use oblikovati_command_core::SketchPickCheck;
use oblikovati_gui::{GuiLineChoice, GuiMarkingSector, GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

/// The places of the two rows that end the command.
const OK_QUADRANT: u8 = 0;
const CANCEL_QUADRANT: u8 = 4;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the menu of the active Line command; false when another command has the mouse.
    pub(super) fn open_line_menu(&mut self, position: [i32; 2]) -> bool {
        if !self.line_is_active() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::Line, None);
        true
    }

    pub(super) fn line_is_active(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(LINE)
    }

    /// Line waits for the end of a segment.
    pub(super) fn line_has_open_chain(&self) -> bool {
        self.line_is_active() && !self.sketch_picks("points").is_empty()
    }

    /// A press on the last corner of the chain waits for its release: a click ends the chain, and a
    /// drag keeps the segment that follows the pointer.
    pub(super) fn holds_last_corner(&mut self, position: [i32; 2]) -> bool {
        if !self.line_has_open_chain() {
            return false;
        }
        let Ok((point, radius)) = self.sketch_position(position) else {
            return false;
        };
        let holds = self.workspace.check_sketch_pick(point, radius) != SketchPickCheck::Fits;
        self.frame.sketch_input.corner_press = holds.then_some(position);
        holds
    }

    pub(super) fn release_last_corner(&mut self, position: [i32; 2]) {
        let Some(pressed) = self.frame.sketch_input.corner_press.take() else {
            return;
        };
        let is_drag = [0, 1].iter().any(|axis| {
            let way: i32 = position[*axis] - pressed[*axis];
            way.abs() >= DRAG_START_PIXELS
        });
        if !is_drag && self.line_has_open_chain() {
            self.give_sketch_click(pressed);
        }
    }

    pub(super) fn line_sectors(&self) -> Vec<GuiMarkingSector> {
        [(OK_QUADRANT, "OK"), (CANCEL_QUADRANT, "Cancel (ESC)")]
            .map(|(quadrant, label)| GuiMarkingSector {
                quadrant,
                row: row(label, GuiLineChoice::Finish, true),
            })
            .into()
    }

    /// Close needs two segments, because one segment and its way back are the same line.
    pub(super) fn line_rows(&self) -> Vec<GuiViewportMenuRow> {
        let corners = self.sketch_picks("chain").len();
        let has_start = !self.sketch_picks("points").is_empty();
        let autoproject = !self.frame.sketch_input.autoproject_disabled;
        vec![
            checked_command_row("Line", LINE, true),
            checked_command_row("AutoProject", "Sketch.ToggleAutoProject", autoproject),
            row("Restart", GuiLineChoice::Restart, has_start),
            row("Close", GuiLineChoice::Close, has_start && corners > 2),
        ]
    }

    pub(super) fn try_line_menu_command(&mut self, command_id: &str) -> bool {
        if command_id != "Sketch.ToggleAutoProject" {
            return false;
        }
        self.frame.sketch_input.autoproject_disabled =
            !self.frame.sketch_input.autoproject_disabled;
        let state = if self.frame.sketch_input.autoproject_disabled {
            "off"
        } else {
            "on"
        };
        self.status_message = format!("AutoProject {state}");
        true
    }

    pub(super) fn line_choice(&mut self, choice: GuiLineChoice) -> Result<(), String> {
        if choice == GuiLineChoice::Restart && self.restarts_polygon() {
            return Ok(());
        }
        if !self.line_is_active() {
            return Err(format!(
                "Line menu {choice:?}: expected the active Line command"
            ));
        }
        self.frame.scene_dirty = true;
        match choice {
            GuiLineChoice::Finish => self.end_line(),
            GuiLineChoice::Restart => self.restart_line(),
            GuiLineChoice::Close => self.close_line(),
        }
        Ok(())
    }

    fn close_line(&mut self) {
        let sizes = self.kept_sizes();
        let step = self.workspace.submit_command_line("Close");
        self.follow_sketch_step(LINE, &step, Some(sizes));
    }

    fn restart_line(&mut self) {
        let sizes = self.kept_sizes();
        self.frame.sketch_input.typing = Default::default();
        self.restart_sketch_tool(LINE, Some(sizes));
        self.show_sketch_tool_panel();
    }

    /// The segments are in the sketch already, thus the end of the command changes nothing.
    fn end_line(&mut self) {
        self.frame.sketch_input.typing = Default::default();
        self.workspace.escape_command_line();
        self.show_sketch_tool_panel();
    }
}

fn row(label: &str, choice: GuiLineChoice, enabled: bool) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        enabled,
        ..GuiViewportMenuRow::new(label, GuiShellAction::Line(choice))
    }
}

fn checked_command_row(label: &str, command: &'static str, checked: bool) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        checked,
        ..GuiViewportMenuRow::new(label, GuiShellAction::Command(command))
    }
}
