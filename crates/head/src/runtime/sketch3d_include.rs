// SPDX-License-Identifier: GPL-2.0-only
//! Include Geometry copies an item at its click. Escape then only ends the command (#4430).

use super::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Copy the item of the last click, and wait for the next one.
    pub(super) fn include_clicked_item(&mut self, kind: Sketch3DPanelKind) {
        if kind != Sketch3DPanelKind::IncludeGeometry {
            return;
        }
        if self.commit_sketch3d_panel(true).is_some() {
            self.frame.spatial_tools.includes_by_click = true;
            self.status_message = kind.prompt().to_owned();
            return;
        }
        // The item stays out of the selection, or each later click would fail too.
        let reason = std::mem::take(&mut self.status_message);
        self.apply_sketch3d_field_edit("geometry", PanelValue::Selection(Vec::new()));
        self.status_message = reason;
    }

    /// OK has nothing to do after the clicks, thus it only ends the command.
    pub(super) fn end_include_geometry(&mut self, kind: Sketch3DPanelKind) -> bool {
        let is_done = kind == Sketch3DPanelKind::IncludeGeometry
            && self.frame.spatial_tools.includes_by_click
            && self.sketch3d_panels.selector_picks("geometry").is_empty();
        is_done && self.cancel_sketch3d_panel()
    }
}
