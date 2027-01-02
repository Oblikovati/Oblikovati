// SPDX-License-Identifier: GPL-2.0-only
//! Sweep and Loft in an empty part tell what geometry they need (#4405).
//!
//! Extrude and Revolve start the first sketch from a plane. Sweep and Loft need two inputs, thus
//! their panel has nothing to select in an empty part.

use super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{GuiSheetNotice, LOFT_TIP_TITLE, PartPanelKind, SWEEP_TIP_TITLE};
use oblikovati_workspace::DocumentFiles;

const SWEEP_TIP: &str = "Sweep requires a profile and a path:\n\
    - a closed profile in a sketch and a path in a second sketch\n\
    - a closed profile in a sketch and an edge of a body";
const LOFT_TIP: &str = "Loft requires a body or at least two visible sketches.";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the panel of a new feature, or show what geometry the tool needs first.
    pub(in crate::runtime) fn start_part_tool(&mut self, kind: PartPanelKind) {
        if !self.tells_missing_geometry(kind) {
            self.open_part_panel(kind, ToolLaunchMode::Create);
        }
    }

    /// Show the tip of the tool when the part is empty. False when the panel can open.
    fn tells_missing_geometry(&mut self, kind: PartPanelKind) -> bool {
        let Some((title, text)) = tip_of(kind) else {
            return false;
        };
        if !self.is_empty_part() {
            return false;
        }
        self.dismiss_all_domain_panels(true);
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title,
            text: text.into(),
            answer: "OK",
        });
        true
    }

    /// The active part has no visible sketch and no body.
    fn is_empty_part(&mut self) -> bool {
        let Some(id) = self.workspace.active_document_id() else {
            return false;
        };
        let part = self.workspace.document(id).and_then(|doc| doc.as_part());
        let Some(part) = part.map(|part| part.document()) else {
            return false;
        };
        let mut planar = part.sketches().sketches().iter();
        let mut spatial = part.sketches().spatial_sketches().iter();
        let has_sketch =
            planar.any(|sketch| sketch.visible()) || spatial.any(|sketch| sketch.visible());

        !has_sketch
            && self
                .workspace
                .evaluate_part(id)
                .is_ok_and(|part| part.body_count() == 0)
    }
}

const fn tip_of(kind: PartPanelKind) -> Option<(&'static str, &'static str)> {
    match kind {
        PartPanelKind::Sweep => Some((SWEEP_TIP_TITLE, SWEEP_TIP)),
        PartPanelKind::Loft => Some((LOFT_TIP_TITLE, LOFT_TIP)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "geometry_tip_tests.rs"]
mod tests;
