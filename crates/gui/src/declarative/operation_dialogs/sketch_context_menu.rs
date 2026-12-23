// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button in an open sketch. The host owns the rows (#4308).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};

const POPUP: &str = "##sketch-context-menu";

/// One command of the menu.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchContextRow {
    pub label: String,
    /// The row shows a check mark, because its option is on.
    pub checked: bool,
    pub action: GuiShellAction,
}

/// The menu at the cursor; example: a new `token` opens it again at the new position.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchContextMenu {
    pub token: u64,
    pub rows: Vec<GuiSketchContextRow>,
}

/// The number of the menu that this window opened last.
#[derive(Default)]
pub(crate) struct SketchContextMenuUi {
    opened: Option<u64>,
}

impl SketchContextMenuUi {
    pub(crate) fn draw(
        &mut self,
        ui: &imgui::Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let menu = state.sketch_context_menu.as_ref();
        let token = menu.map(|menu| menu.token);
        if token.is_some() && token != self.opened {
            ui.open_popup(POPUP);
        }
        if self.opened.is_none() && token.is_none() {
            return;
        }
        self.opened = token;
        let Some(_popup) = ui.begin_popup(POPUP) else {
            return;
        };
        let Some(menu) = menu else {
            // The sketch closed or a tool started, thus the rows are not valid now.
            ui.close_current_popup();
            return;
        };
        for row in &menu.rows {
            draw_row(ui, state, row, actions);
        }
    }
}

fn draw_row(
    ui: &imgui::Ui,
    state: &GuiCommandState,
    row: &GuiSketchContextRow,
    actions: &mut Vec<GuiShellAction>,
) {
    let enabled = row.action.enabled(state);
    let item = ui.menu_row_config(&row.label).selected(row.checked);
    if item.enabled(enabled).build() {
        actions.push(row.action.clone());
    }
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_item(ui, role, &row.label, enabled);
}
