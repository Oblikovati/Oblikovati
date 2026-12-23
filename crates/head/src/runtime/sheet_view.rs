// SPDX-License-Identifier: GPL-2.0-only
//! The active sheet in the window: what it shows, and the point of the sheet at a pixel (#4399).

use super::DesktopRuntime;
use oblikovati_gui::{DrawingViewHitBox, GuiCommandState, SheetPlacement};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Read the sheet of the document state that the window shows now.
    pub(super) fn refresh_sheet_scene(&mut self) {
        let shown = match self.workspace.active_sheet_scene() {
            Ok(shown) => shown,
            Err(cause) => {
                self.status_message = format!("Drawing sheet: {cause}");
                None
            }
        };
        let Some(scene) = shown else {
            self.frame.sheet = None;
            return;
        };
        let views = scene
            .views
            .iter()
            .map(|(name, [min, max])| DrawingViewHitBox {
                name: name.clone(),
                min_mm: *min,
                max_mm: *max,
            });
        self.drawing_canvas.set_view_hitboxes(views.collect());
        if let Some(defect) = scene.defects.first() {
            self.status_message = format!(
                "Drawing {}: {}, expected {}",
                defect.entity, defect.offending, defect.expected
            );
        }
        self.frame.sheet = Some(Arc::new(scene));
    }

    pub(super) fn apply_sheet_scene(&self, commands: &mut GuiCommandState) {
        commands.sheet_scene.clone_from(&self.frame.sheet);
    }

    /// The place of the sheet in the window; before the first frame the window has no place.
    pub(super) fn sheet_placement(&self) -> Option<SheetPlacement> {
        let area = self.frame.navigation.document_area?;
        SheetPlacement::fit(area, self.frame.sheet.as_ref()?.size_mm)
    }
}
