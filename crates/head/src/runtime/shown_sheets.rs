// SPDX-License-Identifier: GPL-2.0-only
//! The sheets that the windows show, and the clicks on them (#4421).

use super::DesktopRuntime;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_gui::{
    DrawingViewHitBox, GuiDrawingSheet, GuiSheetLabel, GuiSheetPick, GuiSheetStroke,
};
use oblikovati_workspace::{DocumentFiles, SheetPicture};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// The sheets that were laid out, each for one state of its drawing and model.
pub(super) type ShownSheets = BTreeMap<u64, ShownSheet>;

pub(super) struct ShownSheet {
    revision: Option<[Option<u64>; 2]>,
    pub(super) sheet: Arc<GuiDrawingSheet>,
    views: Vec<DrawingViewHitBox>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Lay out a sheet again only after a change, because the projection of a model is slow.
    pub(super) fn refresh_shown_sheets(&mut self) {
        let shown = self.drawings_in_view();
        self.frame.shown_sheets.retain(|id, _| shown.contains(id));
        for id in shown {
            let Ok(document) = DocumentId::new(id) else {
                continue;
            };
            let revision = self.workspace.drawing_sheet_revision(document);
            let known = self.frame.shown_sheets.get(&id);
            if known.is_none_or(|known| known.revision != revision) {
                let picture = self.workspace.drawing_sheet_picture(document);
                let sheet = shown_sheet(revision, picture.map_err(|cause| cause.to_string()));
                self.frame.shown_sheets.insert(id, sheet);
            }
        }
    }

    fn drawings_in_view(&self) -> BTreeSet<u64> {
        let active = self.workspace.active_document();
        let active = active.filter(|document| document.kind() == DocumentKind::Drawing);
        let detached = self.shell.detached_drawings().iter().copied();
        detached
            .chain(active.map(|document| document.id().raw()))
            .collect()
    }

    pub(super) fn pick_on_sheet(&mut self, pick: &GuiSheetPick) -> Result<(), String> {
        self.require_active(pick.drawing)?;
        let shown = self.frame.shown_sheets.get(&pick.drawing);
        let views = shown.map(|shown| shown.views.clone()).unwrap_or_default();
        self.set_drawing_view_hitboxes(views);
        self.handle_drawing_canvas_click(pick.sheet_mm, pick.double_click);
        Ok(())
    }
}

fn shown_sheet(
    revision: Option<[Option<u64>; 2]>,
    picture: Result<SheetPicture, String>,
) -> ShownSheet {
    let (sheet, views) = match picture {
        Ok(picture) => {
            let views = view_boxes(&picture);
            (gui_sheet(picture), views)
        }
        Err(cause) => {
            let issue = Some(cause);
            (
                GuiDrawingSheet {
                    issue,
                    ..Default::default()
                },
                Vec::new(),
            )
        }
    };
    ShownSheet {
        revision,
        sheet: Arc::new(sheet),
        views,
    }
}

fn view_boxes(picture: &SheetPicture) -> Vec<DrawingViewHitBox> {
    let boxes = picture.views.iter().map(|view| DrawingViewHitBox {
        name: view.name.clone(),
        min_mm: view.min_mm,
        max_mm: view.max_mm,
    });
    boxes.collect()
}

fn gui_sheet(picture: SheetPicture) -> GuiDrawingSheet {
    let near = |point: [f64; 2]| point.map(|value| value as f32);
    let strokes = picture.strokes.into_iter().map(|stroke| GuiSheetStroke {
        points_mm: stroke.points_mm.into_iter().map(near).collect(),
        hidden: stroke.hidden,
    });
    let labels = picture.labels.into_iter().map(|label| GuiSheetLabel {
        position_mm: near(label.position_mm),
        text: label.text,
    });
    GuiDrawingSheet {
        size_mm: near(picture.size_mm),
        strokes: strokes.collect(),
        labels: labels.collect(),
        issue: None,
    }
}
