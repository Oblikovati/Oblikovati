// SPDX-License-Identifier: GPL-2.0-only
//! The point or the box of a new note (#4434).

use super::text_editor;
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelValue, ToolLaunchMode, ToolPick};
use oblikovati_gui::{GuiSheetDrag, GuiSheetPick};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A new note takes a point or two corners until its window is open.
    pub(super) fn draws_text_box(&self) -> Option<GuiSheetDrag> {
        let tool = self.workspace.repl().active_tool()?;
        let is_new = tool.launch_mode() == ToolLaunchMode::Create;
        let waits = tool.command_id() == text_editor::NOTE && self.frame.text_session.is_none();
        (is_new && waits).then_some(GuiSheetDrag::Box)
    }

    /// Give the place to the note and open the window for its text.
    pub(super) fn place_note(&mut self, click: &GuiSheetPick) {
        let corners = click.from_mm.into_iter().chain([click.sheet_mm]);
        let is_open = self.frame.text_session.is_some();
        let placed = match is_open {
            true => self.move_note(corners),
            false => self.pick_note_corners(corners),
        };
        match placed {
            Err(reason) => self.status_message = reason,
            Ok(()) if !is_open => self.open_text_editor(),
            Ok(()) => {}
        }
    }

    /// The command counts its clicks, thus the first place must be a pick and not a value.
    fn pick_note_corners(
        &mut self,
        mut corners: impl Iterator<Item = [f64; 2]>,
    ) -> Result<(), String> {
        corners.try_for_each(|at| {
            let reply = self.workspace.pick_on_drawing(ToolPick::Point2D(at));
            reply.error.is_empty().then_some(()).ok_or(reply.error)
        })
    }

    fn move_note(&mut self, corners: impl Iterator<Item = [f64; 2]>) -> Result<(), String> {
        let tags = corners.map(|[x, y]| format!("pt2:{x},{y}"));
        self.give_text_field("anchor", PanelValue::Selection(tags.collect()))
    }
}
