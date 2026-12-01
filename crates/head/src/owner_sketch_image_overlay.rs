// SPDX-License-Identifier: GPL-2.0-only
//! Screen-space overlay and placement preview projection for 2D Sketch Images.
use super::super::super::*;
use super::props::project_sketch_point;
use crate::{HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiSketchImageOverlayItem, GuiSketchImagePlacementPreview, GuiSketchImageState,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Build the `GuiSketchImageState` snapshot for the current frame.
    pub(in crate::owner) fn gui_sketch_image_state(
        &self,
        document: Option<u64>,
        window: Option<&dyn HeadWindow>,
    ) -> GuiSketchImageState {
        let mut overlays = Vec::new();
        if let (Some(doc), Some(win)) = (document, window)
            && let Some(edit) = self.active_sketch_edit().filter(|e| e.document == doc)
            && let Ok(session) = self.files.workspace().session(doc)
            && let Ok(placed) = session.snapshot().sketches.get(edit.sketch)
        {
            for image in placed.images() {
                let mut screen_corners = [[0.0f32; 2]; 4];
                let mut ok = true;
                for (idx, corner) in image.corners().into_iter().enumerate() {
                    if let Some([sx, sy]) = project_sketch_point(&edit.plane, corner, win) {
                        screen_corners[idx] = [sx as f32, sy as f32];
                    } else {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    let selected = self
                        .gui_sketch_selection_state(session)
                        .entities
                        .contains(&(edit.sketch, image.id));
                    overlays.push(GuiSketchImageOverlayItem {
                        sketch: edit.sketch,
                        id: image.id,
                        name: image.display_name(),
                        screen_corners,
                        visible: image.visible,
                        selected,
                        use_mask: image.use_mask,
                        chroma_key: image.chroma_key,
                        texture_key: None,
                    });
                }
            }
        }
        let (placement_active, placement_preview) = match &self.sketch_tool {
            Some(SketchToolState::Image(tool)) => {
                let preview = tool.pointer.zip(window).and_then(|(anchor, win)| {
                    let [w, h] = tool.decoded.physical_size_cm;
                    let corners = [
                        anchor,
                        [anchor[0] + w, anchor[1]],
                        [anchor[0] + w, anchor[1] + h],
                        [anchor[0], anchor[1] + h],
                    ];
                    let mut sc = [[0.0f32; 2]; 4];
                    for (idx, c) in corners.into_iter().enumerate() {
                        let [sx, sy] = project_sketch_point(&tool.edit.plane, c, win)?;
                        sc[idx] = [sx as f32, sy as f32];
                    }
                    Some(GuiSketchImagePlacementPreview { screen_corners: sc })
                });
                (true, preview)
            }
            _ => (false, None),
        };
        GuiSketchImageState {
            chooser: self.sketch_memory.image.chooser.clone(),
            warning_modal: self.sketch_memory.image.warning_modal.clone(),
            placement_active,
            placement_preview,
            properties: self.sketch_memory.image.properties.clone(),
            resolve_link: self.sketch_memory.image.resolve_link.clone(),
            overlays,
        }
    }
}
