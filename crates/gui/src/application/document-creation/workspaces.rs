// SPDX-License-Identifier: GPL-2.0-only
//! Screen area rectangle around the viewport used by the GUI shell.
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(super) const SHEET_COLOR: [f32; 4] = [248. / 255., 249. / 255., 251. / 255., 1.];
pub(super) const LINE_COLOR: [f32; 4] = [0.1, 0.1, 0.12, 1.];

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

/// Minimal document workspace shell state retained for ribbon and engine layout.
#[derive(Default)]
pub(crate) struct DocumentWorkspaces;

impl DocumentWorkspaces {
    pub(crate) fn needs_frame(&self) -> bool {
        false
    }

    pub(crate) fn status_prompt(&self) -> Option<&str> {
        None
    }

    pub(crate) fn panel(
        &mut self,
        _ui: &Ui,
        _state: &GuiCommandState,
        _area: WorkspaceArea,
        _detached: bool,
        _actions: &mut Vec<GuiShellAction>,
    ) {
    }

    pub(crate) fn note_created(&mut self, _actions: &[GuiShellAction]) {}
}
