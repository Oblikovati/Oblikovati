// SPDX-License-Identifier: GPL-2.0-only
//! A click in the view or on a row of the browser that an open tool of the head takes, thus it
//! selects nothing.

use crate::runtime::DesktopRuntime;
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_workspace::DocumentFiles;

/// What the user clicked.
#[derive(Clone, Copy)]
pub(in crate::runtime) enum ToolPick<'a> {
    Pixel([i32; 2]),
    Row(&'a GuiBrowserChoice),
}

/// The tool that takes the clicks. Only one of them can be open.
enum ClickTool {
    Component,
    Copies,
    BlendPoints,
    Locator,
    Selection,
    Freeform,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// `None` when no tool takes the click.
    pub(in crate::runtime) fn take_pick_for_open_tool(
        &mut self,
        pick: ToolPick<'_>,
    ) -> Option<Result<(), String>> {
        match (self.open_click_tool(), pick) {
            (ClickTool::Component, ToolPick::Pixel(at)) => Some(self.place_component_at(at)),
            (ClickTool::Copies, ToolPick::Pixel(at)) => Some(self.place_copies_at(at)),
            (ClickTool::BlendPoints, ToolPick::Pixel(at)) => Some(self.click_blend_point(at)),
            (ClickTool::Locator, ToolPick::Pixel(at)) => {
                self.try_route_locator_click(at).then_some(Ok(()))
            }
            (ClickTool::Locator, ToolPick::Row(row)) => self.take_locator_row(row),
            (ClickTool::Selection, pick) => self.toggle_tool_pick(pick),
            // A Freeform panel does not take a click beside its cage.
            (ClickTool::Freeform, ToolPick::Pixel(at)) => {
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
        } else if self.pick_tool_runs() {
            ClickTool::Selection
        } else {
            ClickTool::Freeform
        }
    }
}
