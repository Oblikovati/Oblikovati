// SPDX-License-Identifier: GPL-2.0-only
//! Screen area rectangle around the viewport used by the GUI shell.
use crate::declarative::drawing_sheet::{SheetView, centered_text};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Ui, WindowFlags};
use oblikovati_api::types::DOCUMENT_DRAWING;

pub(crate) const SHEET_WINDOW: &str = "##drawing-sheet";

/// The screen area around the viewport that a workspace may use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WorkspaceArea {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl WorkspaceArea {
    /// Convert the available logical area to a contained physical framebuffer rectangle.
    /// Example: `area.framebuffer_region([2., 2.], [1440, 900])` for fit navigation.
    pub(crate) fn framebuffer_region(self, scale: [f32; 2], extent: [u32; 2]) -> Option<[u32; 4]> {
        let x = |value: f32| (value * scale[0]).clamp(0., extent[0] as f32);
        let y = |value: f32| (value * scale[1]).clamp(0., extent[1] as f32);
        let left = x(self.left).round() as u32;
        let top = y(self.top).round() as u32;
        let right = x(self.right).round() as u32;
        let bottom = y(self.bottom).round() as u32;
        (right > left && bottom > top).then_some([left, top, right, bottom])
    }
}

/// The workspace of a document that the 3D view does not show.
#[derive(Default)]
pub(crate) struct DocumentWorkspaces {
    sheet: SheetView,
}

impl DocumentWorkspaces {
    pub(crate) fn needs_frame(&self) -> bool {
        false
    }

    pub(crate) fn status_prompt(&self) -> Option<&str> {
        None
    }

    /// Draw the sheet of the active drawing. A `detached` drawing shows it in its own window.
    /// Example: `workspaces.panel(ui, &state, area, false, &mut actions)` once in each frame.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        detached: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(id) = state
            .document
            .filter(|_| state.document_type == Some(DOCUMENT_DRAWING))
        else {
            return;
        };
        let size = [area.right - area.left, area.bottom - area.top];
        if size[0] > 0. && size[1] > 0. {
            self.draw_sheet_window(ui, state, (area, size, id), detached, actions);
        }
    }

    fn draw_sheet_window(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, size, id): (WorkspaceArea, [f32; 2], u64),
        detached: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::widget_abi::window_geometry(
            ui,
            [area.left, area.top],
            size,
            imgui::Condition::Always,
        );
        ui.window(SHEET_WINDOW)
            .flags(sheet_window_flags())
            .build(|| {
                if detached {
                    centered_text(ui, area, "The drawing is open in its own window.");
                } else {
                    self.sheet.show(ui, (area, id), state, actions);
                }
            });
    }

    pub(crate) fn note_created(&mut self, _actions: &[GuiShellAction]) {}
}

/// The panels around the sheet stay in front of it.
fn sheet_window_flags() -> WindowFlags {
    WindowFlags::NO_DECORATION
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_DOCKING
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_SCROLL_WITH_MOUSE
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS
}
