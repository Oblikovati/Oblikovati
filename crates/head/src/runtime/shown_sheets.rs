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
    /// The sheet as it will be after OK in the open panel. The clicks use `sheet`, because a new
    /// view that is only a preview cannot be the parent of a view.
    preview: Option<PanelPreview>,
}

struct PanelPreview {
    /// The panel with its values; the same values give the same sheet.
    panel: String,
    scene: Option<Arc<SheetScene>>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Lay out a sheet again only after a change, because the projection of a model is slow.
    pub(super) fn refresh_shown_sheets(&mut self) {
        let active = self.active_drawing();
        self.frame.sheet_tool.belongs_to(active);
        let detached = self.shell.detached_drawings().iter().copied();
        let shown: BTreeSet<u64> = detached
            .chain(active)
            .chain(self.tiled_drawings())
            .collect();
        self.frame.shown_sheets.retain(|id, _| shown.contains(id));
        for id in shown {
            self.refresh_shown_sheet(id, active == Some(id));
        }
        self.refresh_panel_preview(active);
    }

    fn tiled_drawings(&self) -> Vec<u64> {
        let tiled = self.frame.tiled_windows.documents();
        tiled.filter(|id| self.is_drawing(*id)).collect()
    }

    fn is_drawing(&self, id: u64) -> bool {
        let open = DocumentId::new(id).ok();
        let open = open.and_then(|id| self.workspace.documents().get(&id));
        open.is_some_and(|document| document.kind() == DocumentKind::Drawing)
    }

    /// Show what OK in the open panel will do, before the user presses OK (#4434).
    fn refresh_panel_preview(&mut self, active: Option<u64>) {
        let panel = self.drawing_panel_values();
        let Some(shown) = active.and_then(|id| self.frame.shown_sheets.get_mut(&id)) else {
            return;
        };
        if shown.preview.as_ref().map(|p| &p.panel) == panel.as_ref() {
            return;
        }
        shown.preview = None;
        let Some(panel) = panel else {
            return;
        };
        let scene = self.compute_panel_preview_scene();
        if let Some(shown) = active.and_then(|id| self.frame.shown_sheets.get_mut(&id)) {
            shown.preview = Some(PanelPreview { panel, scene });
        }
    }

    fn compute_panel_preview_scene(&mut self) -> Option<Arc<SheetScene>> {
        self.workspace
            .drawing_tool_preview()
            .unwrap_or_else(|cause| {
                self.status_message = cause.to_string();
                None
            })
            .map(Arc::new)
    }

    fn drawing_panel_values(&self) -> Option<String> {
        let tool = self.workspace.repl().active_tool()?;
        let id = tool.command_id();
        let (mode, values) = (tool.launch_mode(), tool.commit_values());
        id.starts_with("Drawing.")
            .then(|| format!("{id} {mode:?} {values:?}"))
    }

    fn refresh_shown_sheet(&mut self, id: u64, is_active: bool) {
        let Ok(document) = DocumentId::new(id) else {
            return;
        };
        let revision = self.sheet_revision_for(id, document);
        if self.sheet_matches_revision(id, &revision) {
            return;
        }
        let sheet = self.load_shown_sheet(document, is_active);
        let entry = ShownSheet {
            revision,
            sheet,
            preview: None,
        };
        self.frame.shown_sheets.insert(id, entry);
    }

    fn load_shown_sheet(&mut self, document: DocumentId, is_active: bool) -> GuiDrawingSheet {
        let sheet = self
            .workspace
            .drawing_sheet_scene(document)
            .map(Arc::new)
            .map_err(|cause| cause.to_string());
        if is_active {
            // The curves changed, thus the selected ones are not valid.
            self.frame.sheet_tool.forget_picks();
            self.report_first_defect(&sheet);
        }
        sheet
    }

    fn sheet_matches_revision(&self, id: u64, revision: &Option<Vec<(u64, u64)>>) -> bool {
        self.frame
            .shown_sheets
            .get(&id)
            .is_some_and(|k| k.revision == *revision)
    }

    fn sheet_revision_for(&self, id: u64, document: DocumentId) -> Option<Vec<(u64, u64)>> {
        let mut revision = self.workspace.drawing_sheet_revision(document);
        if self.frame.deferred_drawings.contains(&id) {
            // Only a change of the drawing itself counts while it holds its updates.
            revision
                .iter_mut()
                .for_each(|it| it.retain(|row| row.0 == id));
        }
        revision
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

    pub(super) fn active_drawing(&self) -> Option<u64> {
        let active = self.workspace.active_document()?;
        (active.kind() == DocumentKind::Drawing).then(|| active.id().raw())
    }

    /// The sheet of the drawing in front, in the main window or in its own window.
    pub(super) fn active_sheet(&self) -> Option<Arc<SheetScene>> {
        let shown = self.frame.shown_sheets.get(&self.active_drawing()?)?;
        shown.sheet.as_ref().ok().cloned()
    }

    /// The sheet with the result of the open panel, while the panel has enough values.
    pub(super) fn preview_sheet(&self) -> Option<Arc<SheetScene>> {
        let shown = self.frame.shown_sheets.get(&self.active_drawing()?)?;
        shown.preview.as_ref()?.scene.clone()
    }

    pub(super) fn apply_shown_sheets(&self, commands: &mut GuiCommandState) {
        let sheets = self.frame.shown_sheets.iter();
        let sheets = sheets.map(|(id, shown)| (*id, shown.displayed()));
        commands.drawing_sheets = sheets.collect();
        commands.sheet_tool = self.shown_sheet_tool();
        commands.selected_sheet_view = self.selected_sheet_view();
    }

    pub(super) fn pick_on_sheet(&mut self, pick: &GuiSheetPick) -> Result<(), String> {
        self.require_active(pick.drawing)?;
        self.frame.viewport_menu.close();
        let views = self.active_sheet().map(|scene| hit_boxes(&scene));
        self.set_drawing_view_hitboxes(views.unwrap_or_default());
        if !self.give_sheet_click(pick) {
            self.handle_drawing_canvas_click(pick.sheet_mm, pick.double_click);
        }
        Ok(())
    }
}

impl ShownSheet {
    fn displayed(&self) -> GuiDrawingSheet {
        let preview = self.preview.as_ref();
        let preview = preview.and_then(|preview| preview.scene.clone());
        preview.map_or_else(|| self.sheet.clone(), Ok)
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
