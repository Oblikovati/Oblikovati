// SPDX-License-Identifier: GPL-2.0-only
//! A click in the view or on a row of the browser that an open tool of the head takes, thus it
//! selects nothing.

use super::ClickMode;
use crate::runtime::DesktopRuntime;
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_workspace::DocumentFiles;

/// What the user clicked.
#[derive(Clone, Copy)]
pub(in crate::runtime) enum ToolPick<'a> {
    Pixel([i32; 2], ClickMode),
    Row(&'a GuiBrowserChoice),
}

/// The tool that takes the clicks. Only one of them can be open.
enum ClickTool {
    Component,
    Copies,
    BlendPoints,
    Locator,
    Shader,
    Selection,
    Freeform,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// `None` when no tool takes the click.
    pub(in crate::runtime) fn take_pick_for_open_tool(
        &mut self,
        pick: ToolPick<'_>,
    ) -> Option<Result<(), String>> {
        use ToolPick::{Pixel, Row};
        match (self.open_click_tool(), pick) {
            (ClickTool::Component, Pixel(at, _)) => Some(self.place_component_at(at)),
            (ClickTool::Copies, Pixel(at, _)) => Some(self.place_copies_at(at)),
            (ClickTool::BlendPoints, Pixel(at, mode)) => Some(self.click_blend_point(at, mode)),
            (ClickTool::Locator, pick) => self.take_locator_pick(pick),
            (ClickTool::Shader, Pixel(at, _)) => Some(self.use_shader_tool_at(at)),
            (ClickTool::Selection, pick) => self.toggle_tool_pick(pick),
            // A Freeform panel does not take a click beside its cage.
            (ClickTool::Freeform, Pixel(at, _)) => {
                self.offer_click_to_freeform_panel(at).then_some(Ok(()))
            }
            (_, Row(_)) => None,
        }
    }

    fn take_locator_pick(&mut self, pick: ToolPick<'_>) -> Option<Result<(), String>> {
        match pick {
            ToolPick::Pixel(at, _) => self.try_route_locator_click(at).then_some(Ok(())),
            ToolPick::Row(row) => self.take_locator_row(row),
        }
    }

    /// No tool of the head waits for a click in the view.
    pub(in crate::runtime) fn clicks_are_free(&self) -> bool {
        matches!(
            self.open_click_tool(),
            ClickTool::Selection | ClickTool::Freeform
        )
    }

    fn open_click_tool(&self) -> ClickTool {
        if self.places_component() {
            ClickTool::Component
        } else if self.places_copies() {
            ClickTool::Copies
        } else if self.blend_point_panel_is_open() {
            ClickTool::BlendPoints
        } else if self.locator_tool_runs() {
            ClickTool::Locator
        } else if self.shader_tool_runs() {
            ClickTool::Shader
        } else if self.pick_tool_runs() {
            ClickTool::Selection
        } else {
            ClickTool::Freeform
        }
    }
}
