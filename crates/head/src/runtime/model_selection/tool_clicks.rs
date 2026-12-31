// SPDX-License-Identifier: GPL-2.0-only
//! A click in the view that an open tool of the head takes, thus it selects nothing.

use super::ClickMode;
use crate::runtime::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

/// The tool that takes the clicks. Only one of them can be open.
enum ClickTool {
    Component,
    Copies,
    BlendPoints,
    Freeform,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// `None` when no tool takes the click.
    pub(super) fn take_click_for_open_tool(
        &mut self,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Option<Result<(), String>> {
        match self.open_click_tool() {
            ClickTool::Component => Some(self.place_component_at(pixel)),
            ClickTool::Copies => Some(self.place_copies_at(pixel)),
            ClickTool::BlendPoints => Some(self.click_blend_point(pixel, mode)),
            // A Freeform panel does not take a click beside its cage.
            ClickTool::Freeform => self.offer_click_to_freeform_panel(pixel).then_some(Ok(())),
        }
    }

    fn open_click_tool(&self) -> ClickTool {
        if self.places_component() {
            ClickTool::Component
        } else if self.places_copies() {
            ClickTool::Copies
        } else if self.blend_point_panel_is_open() {
            ClickTool::BlendPoints
        } else {
            ClickTool::Freeform
        }
    }
}
