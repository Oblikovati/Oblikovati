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
    /// A pixel of the view, and what the held keys do with the selection.
    Pixel([i32; 2], ClickMode),
    Row(&'a GuiBrowserChoice),
}

/// The tool that takes the clicks. Only one of them can be open.
enum ClickTool {
    Component,
    Copies,
    BlendPoints,
    Locator,
    Freeform,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// `None` when no tool takes the click.
    pub(in crate::runtime) fn take_pick_for_open_tool(
        &mut self,
        pick: ToolPick<'_>,
    ) -> Option<Result<(), String>> {
        match (self.open_click_tool(), pick) {
            (ClickTool::Component, ToolPick::Pixel(at, _)) => Some(self.place_component_at(at)),
            (ClickTool::Copies, ToolPick::Pixel(at, _)) => Some(self.place_copies_at(at)),
            (ClickTool::BlendPoints, ToolPick::Pixel(at, mode)) => {
                Some(self.click_blend_point(at, mode))
            }
            (ClickTool::Locator, ToolPick::Pixel(at, _)) => {
                self.try_route_locator_click(at).then_some(Ok(()))
            }
            (ClickTool::Locator, ToolPick::Row(row)) => self.take_locator_row(row),
            // A Freeform panel does not take a click beside its cage.
            (ClickTool::Freeform, ToolPick::Pixel(at, _)) => {
                self.offer_click_to_freeform_panel(at).then_some(Ok(()))
            }
            (_, ToolPick::Row(_)) => None,
        }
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
        } else {
            ClickTool::Freeform
        }
    }
}
