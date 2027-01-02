// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button while a pattern command of a 2D sketch is open (#4429).

use super::{
    DesktopRuntime,
    marking_menu::OpenMenu,
    sketch_patterns::{CIRCULAR_PATTERN, RECTANGULAR_PATTERN},
};
use oblikovati_gui::{GuiMarkingSector, GuiPatternMenuChoice, GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

/// The places of the two rows that end the command, the same as in the menu of Line.
const OK_QUADRANT: u8 = 0;
const CANCEL_QUADRANT: u8 = 4;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the menu of the active pattern command; false when another command has the mouse.
    pub(super) fn open_pattern_menu(&mut self, position: [i32; 2]) -> bool {
        if !self.sketch_pattern_is_active() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::SketchPattern, None);
        true
    }

    pub(super) fn sketch_pattern_is_active(&self) -> bool {
        let tool = self.active_sketch_tool();
        matches!(
            tool.as_deref(),
            Some(CIRCULAR_PATTERN | RECTANGULAR_PATTERN)
        )
    }

    /// OK is gray while the pattern waits for a pick, as in its panel.
    pub(super) fn pattern_sectors(&self) -> Vec<GuiMarkingSector> {
        let finish = GuiViewportMenuRow {
            enabled: !self.waits_for_pick(),
            ..row(
                "OK",
                GuiShellAction::SketchPattern(GuiPatternMenuChoice::Finish),
            )
        };
        let cancel = row("Cancel", GuiShellAction::Command("Tool.Cancel"));
        [(OK_QUADRANT, finish), (CANCEL_QUADRANT, cancel)]
            .map(|(quadrant, row)| GuiMarkingSector { quadrant, row })
            .into()
    }

    pub(super) fn pattern_rows(&self) -> Vec<GuiViewportMenuRow> {
        let action = GuiShellAction::SketchPattern(GuiPatternMenuChoice::Continue);
        let mut rows = vec![row("Continue", action)];
        rows.extend(self.view_and_help_rows());
        rows
    }

    /// Continue only closes the menu: the picks and the values of the command stay.
    pub(super) fn pattern_menu_choice(
        &mut self,
        choice: GuiPatternMenuChoice,
    ) -> Result<(), String> {
        if !self.sketch_pattern_is_active() {
            return Err(format!(
                "Pattern menu {choice:?}: expected an active sketch pattern command"
            ));
        }
        if choice == GuiPatternMenuChoice::Finish {
            self.finish_sketch_tool(false);
        }
        Ok(())
    }
}

fn row(label: &str, action: GuiShellAction) -> GuiViewportMenuRow {
    GuiViewportMenuRow::new(label, action)
}
