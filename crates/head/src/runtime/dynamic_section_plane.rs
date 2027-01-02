// SPDX-License-Identifier: GPL-2.0-only
//! The plane that the sections of Dynamic Section follow (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_workspace::DocumentFiles;

const PLANE: &str = "plane";
const SURFACES: &str = "surfaces";
const NO_PLANE: &str = "Plane: no work plane at this point. Select a work plane.";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The user activated the field of the plane, thus a click does not select a surface.
    pub(super) fn section_awaits_plane(&self) -> bool {
        self.section_panel_is_open() && self.shell.property_panel().active_selector() == Some(PLANE)
    }

    pub(super) fn pick_section_plane(&mut self, position: [i32; 2]) {
        self.status_message = match self.item_at(SelectorKind::WorkPlane, position) {
            Ok(Some(plane)) => self.follow_section_plane(plane),
            Ok(None) => NO_PLANE.into(),
            Err(reason) => reason,
        };
    }

    /// Give a row to the running tool that waits for a plane.
    pub(in crate::runtime) fn offer_plane_row(&mut self, row: &str) -> Option<Result<(), String>> {
        let taken = self.offer_primitive_plane(row);
        let taken = taken.or_else(|| self.offer_construction_plane(row));
        let taken = taken.or_else(|| self.offer_section_plane(row));
        taken.or_else(|| self.take_section_plane_row(row).then_some(Ok(())))
    }

    /// Only the field of the plane takes a row of the browser, thus a plane goes there also while
    /// the user selects surfaces. `false` when the row is no plane or the tool does not run.
    pub(in crate::runtime) fn take_section_plane_row(&mut self, row: &str) -> bool {
        if !self.section_panel_is_open() {
            return false;
        }
        let Ok(plane) = self.workspace.row_item(SelectorKind::WorkPlane, row) else {
            return false;
        };
        self.status_message = self.follow_section_plane(plane);
        true
    }

    /// The next click selects a surface again. The answer is the status text.
    fn follow_section_plane(&mut self, plane: String) -> String {
        let picked = PanelValue::Selection(vec![plane]);
        if let Err(reason) = self.set_section_field(PLANE, &picked) {
            return reason;
        }
        let panel = self.shell.property_panel_mut();
        panel.set_active_selector(Some(SURFACES.into()));
        super::PROMPT.into()
    }
}
