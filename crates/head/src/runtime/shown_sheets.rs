// SPDX-License-Identifier: GPL-2.0-only
//! The sheets that the windows show, and the clicks on them (#4399, #4421).

use super::DesktopRuntime;
use oblikovati_foundation::{DocumentId, DocumentKind, SheetScene};
use oblikovati_gui::{DrawingViewHitBox, GuiCommandState, GuiDrawingSheet, GuiSheetPick};
use oblikovati_workspace::DocumentFiles;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// The sheets that were laid out, each for one state of its drawing and its models.
pub(super) type ShownSheets = BTreeMap<u64, ShownSheet>;

pub(super) struct ShownSheet {
    revision: Option<Vec<(u64, u64)>>,
    pub(super) sheet: GuiDrawingSheet,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Lay out a sheet again only after a change, because the projection of a model is slow.
    pub(super) fn refresh_shown_sheets(&mut self) {
        let active = self.active_drawing();
        self.frame.sheet_tool.belongs_to(active);
        let detached = self.shell.detached_drawings().iter().copied();
        let shown: BTreeSet<u64> = detached.chain(active).collect();
        self.frame.shown_sheets.retain(|id, _| shown.contains(id));
        for id in shown {
            self.refresh_shown_sheet(id, active == Some(id));
        }
    }

    fn refresh_shown_sheet(&mut self, id: u64, is_active: bool) {
        let Ok(document) = DocumentId::new(id) else {
            return;
        };
        let revision = self.workspace.drawing_sheet_revision(document);
        let known = self.frame.shown_sheets.get(&id);
        if known.is_some_and(|known| known.revision == revision) {
            return;
        }
        let scene = self.workspace.drawing_sheet_scene(document);
        let sheet = scene.map(Arc::new).map_err(|cause| cause.to_string());
        if is_active {
            // The curves changed, thus the selected ones are not valid.
            self.frame.sheet_tool.forget_picks();
            self.report_first_defect(&sheet);
        }
        let shown = ShownSheet { revision, sheet };
        self.frame.shown_sheets.insert(id, shown);
    }

    fn report_first_defect(&mut self, sheet: &GuiDrawingSheet) {
        let defects = sheet.iter().flat_map(|scene| &scene.defects);
        if let Some(defect) = defects.into_iter().next() {
            self.status_message = format!(
                "Drawing {}: {}, expected {}",
                defect.entity, defect.offending, defect.expected
            );
        }
    }

    fn active_drawing(&self) -> Option<u64> {
        let active = self.workspace.active_document()?;
        (active.kind() == DocumentKind::Drawing).then(|| active.id().raw())
    }

    /// The sheet of the drawing in front, in the main window or in its own window.
    pub(super) fn active_sheet(&self) -> Option<Arc<SheetScene>> {
        let shown = self.frame.shown_sheets.get(&self.active_drawing()?)?;
        shown.sheet.as_ref().ok().cloned()
    }

    pub(super) fn apply_shown_sheets(&self, commands: &mut GuiCommandState) {
        let sheets = self.frame.shown_sheets.iter();
        let sheets = sheets.map(|(id, shown)| (*id, shown.sheet.clone()));
        commands.drawing_sheets = sheets.collect();
        commands.sheet_tool = self.shown_sheet_tool();
    }

    pub(super) fn pick_on_sheet(&mut self, pick: &GuiSheetPick) -> Result<(), String> {
        self.require_active(pick.drawing)?;
        let views = self.active_sheet().map(|scene| hit_boxes(&scene));
        self.set_drawing_view_hitboxes(views.unwrap_or_default());
        if !self.give_sheet_click(pick) {
            self.handle_drawing_canvas_click(pick.sheet_mm, pick.double_click);
        }
        Ok(())
    }
}

fn hit_boxes(scene: &SheetScene) -> Vec<DrawingViewHitBox> {
    let views = scene.views.iter();
    let boxes = views.map(|(name, [min_mm, max_mm])| DrawingViewHitBox {
        name: name.clone(),
        min_mm: *min_mm,
        max_mm: *max_mm,
    });
    boxes.collect()
}
