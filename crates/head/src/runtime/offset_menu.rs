// SPDX-License-Identifier: GPL-2.0-only
//! Offset in the window (#4430): the menu of the right mouse button with its two switches, and the
//! switches for its next use.

use super::{DesktopRuntime, marking_menu::OpenMenu, sketch_menu::cancel_sectors};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiMarkingSector, GuiOffsetChoice, GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

const OFFSET: &str = "Sketch.Offset";
pub(super) const LOOP_SELECT: &str = "loop_select";
pub(super) const CONSTRAIN_OFFSET: &str = "constrain_offset";
/// The tool has this value while the next click is the position of the result.
const POSITION: &str = "offset_position";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn offset_is_active(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(OFFSET)
    }

    /// Open the menu of the active Offset command; false when another command has the mouse.
    pub(super) fn open_offset_menu(&mut self, position: [i32; 2]) -> bool {
        if !self.offset_is_active() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::Offset, None);
        // After the user leaves the menu without a choice, the keys go to the command aliases. A
        // choice or a click gives them back to the distance.
        self.frame.sketch_input.typing.alias_passthrough = true;
        true
    }

    pub(super) fn offset_sectors(&self) -> Vec<GuiMarkingSector> {
        let choose = GuiShellAction::Offset(GuiOffsetChoice::Continue);
        let mut sectors = cancel_sectors("Cancel (ESC)");
        // Continue is at the place where the other commands have OK.
        sectors[0].row = GuiViewportMenuRow {
            enabled: self.offset_has_open_source(),
            ..GuiViewportMenuRow::new("Continue", choose)
        };
        sectors
    }

    pub(super) fn offset_rows(&self) -> Vec<GuiViewportMenuRow> {
        [
            ("Loop Select", GuiOffsetChoice::LoopSelect, LOOP_SELECT),
            (
                "Constrain Offset",
                GuiOffsetChoice::ConstrainOffset,
                CONSTRAIN_OFFSET,
            ),
        ]
        .map(|(label, choice, field)| GuiViewportMenuRow {
            checked: self.offset_value_is_on(field),
            ..GuiViewportMenuRow::new(label, GuiShellAction::Offset(choice))
        })
        .into()
    }

    pub(super) fn offset_menu_choice(&mut self, choice: GuiOffsetChoice) -> Result<(), String> {
        if !self.offset_is_active() {
            return Err(format!(
                "Offset menu {choice:?}: expected an active Offset command"
            ));
        }
        let step = match choice {
            GuiOffsetChoice::Continue => self.workspace.submit_command_line(""),
            GuiOffsetChoice::LoopSelect => self.turn_offset_switch(LOOP_SELECT),
            GuiOffsetChoice::ConstrainOffset => self.turn_offset_switch(CONSTRAIN_OFFSET),
        };
        self.frame.scene_dirty = true;
        self.follow_sketch_step(OFFSET, &step, None);
        Ok(())
    }

    fn turn_offset_switch(&mut self, field: &str) -> oblikovati_api::wire::CommandLineResult {
        let on = !self.offset_value_is_on(field);
        self.workspace
            .edit_active_tool_field(field, PanelValue::Toggle(on))
    }

    fn offset_value_is_on(&self, field: &str) -> bool {
        let tool = self.workspace.repl().active_tool();
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        matches!(values.get(field), Some(PanelValue::Text(state)) if state == "on")
    }

    /// The user selects single curves, and Continue ends this.
    fn offset_has_open_source(&self) -> bool {
        self.offset_is_active()
            && !self.offset_value_is_on(POSITION)
            && !self.sketch_picks("entities").is_empty()
    }

    /// The next click is the position of the result, thus a typed distance needs the pointer for
    /// its side.
    pub(super) fn offset_waits_for_position(&self) -> bool {
        self.offset_is_active() && self.offset_value_is_on(POSITION)
    }

    /// The next Offset starts with the switches of this one, also after Escape.
    pub(super) fn keep_offset_switches(&mut self) {
        if self.offset_is_active() {
            self.frame.sketch_input.offset = self.kept_sizes();
        }
    }

    pub(super) fn restore_offset_switches(&mut self, command: &str) {
        if command != OFFSET {
            return;
        }
        for (field, value) in self.frame.sketch_input.offset.clone() {
            self.workspace.edit_active_tool_field(&field, value);
        }
        self.show_sketch_tool_panel();
    }
}
