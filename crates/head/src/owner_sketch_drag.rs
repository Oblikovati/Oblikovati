// SPDX-License-Identifier: GPL-2.0-only
//! Direct constraint-preserving 2D sketch point drag backed by certified affine KKT optima.
use crate::{HeadSketchEdit, HeadWindow};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId, SketchPoint2D};
use oblikovati_model::sketch_presentation::ViewportSketchPreview;
use oblikovati_session::{SessionSketchDragCommit, SessionSketchDragPreview};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};

const DRAG_THRESHOLD_PX: i32 = 4;

/// Active left-button drag state for certified 2D sketch point dragging.
#[derive(Clone, Debug)]
pub(in crate::owner) struct SketchPointDragState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub point: SketchEntityId,
    pub start_pixel: [i32; 2],
    pub current_pixel: [i32; 2],
    pub dragging: bool,
    pub preview: Option<ViewportSketchPreview>,
}

impl SketchPointDragState {
    fn new(edit: HeadSketchEdit, generation: u64, point: SketchEntityId, start: [i32; 2]) -> Self {
        Self {
            edit,
            generation,
            point,
            start_pixel: start,
            current_pixel: start,
            dragging: false,
            preview: None,
        }
    }

    fn moved_past_threshold(&self, pixel: [i32; 2]) -> bool {
        (pixel[0] - self.start_pixel[0])
            .abs()
            .max((pixel[1] - self.start_pixel[1]).abs())
            >= DRAG_THRESHOLD_PX
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn begin_sketch_point_drag_if_point(
        &mut self,
        edit: HeadSketchEdit,
        entity: SketchEntityId,
        position: [i32; 2],
    ) -> Result<(), String> {
        let session = self.workspace_session(edit.document)?;
        if session.in_transaction() {
            return Ok(());
        }
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        if geometry.point(entity).is_err() || is_spline_point(geometry, entity) {
            return Ok(());
        }
        let generation = session.generation();
        self.sketch_memory.point_drag =
            Some(SketchPointDragState::new(edit, generation, entity, position));
        Ok(())
    }

    pub(in crate::owner) fn sketch_point_drag_preview(&self) -> Option<&ViewportSketchPreview> {
        if self.sketch_tool.is_some() {
            return None;
        }
        let drag = self.sketch_memory.point_drag.as_ref()?;
        if !self.sketch_context_valid(drag.edit.document, drag.edit.sketch, drag.generation) {
            return None;
        }
        let session = self.files.workspace().session(drag.edit.document).ok()?;
        (!session.in_transaction())
            .then_some(drag.preview.as_ref())
            .flatten()
    }

    pub(super) fn process_sketch_point_drag(
        &mut self,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(mut drag) = self.sketch_memory.point_drag.take() else {
            return Ok(false);
        };
        let valid = self.sketch_context_valid(drag.edit.document, drag.edit.sketch, drag.generation)
            && !window.navigation_active()
            && self
                .files
                .workspace()
                .session(drag.edit.document)
                .is_ok_and(|session| !session.in_transaction());
        if !valid {
            return Ok(false);
        }
        if crate::owner::owner_shared::is_cancel_key(event) {
            return Ok(true);
        }
        match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                drag.current_pixel = position;
                if !drag.dragging && !drag.moved_past_threshold(position) {
                    self.sketch_memory.point_drag = Some(drag);
                    return Ok(false);
                }
                drag.dragging = true;
                drag.preview = self.preview_point_drag(&drag, position, window)?;
                self.sketch_memory.point_drag = Some(drag);
                Ok(true)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                position,
                ..
            }) => {
                drag.current_pixel = position;
                let was_drag = drag.dragging || drag.moved_past_threshold(position);
                if !was_drag {
                    return Ok(false);
                }
                self.commit_point_drag(&drag, position, window)?;
                Ok(true)
            }
            _ => {
                self.sketch_memory.point_drag = Some(drag);
                Ok(false)
            }
        }
    }

    fn preview_point_drag(
        &self,
        drag: &SketchPointDragState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<ViewportSketchPreview>, String> {
        let Some(target) = window.sketch_point(pixel, drag.edit.plane)? else {
            return Ok(None);
        };
        let session = self.workspace_session(drag.edit.document)?;
        let point = SketchPoint2D {
            id: drag.point,
            position: target,
        };
        match session
            .preview_certified_sketch_drag(drag.edit.sketch, &[point])
            .map_err(|cause| cause.to_string())?
        {
            SessionSketchDragPreview::Certified(preview) => {
                Ok(Some(ViewportSketchPreview::Resolved {
                    plane: drag.edit.plane,
                    geometry: Box::new(preview.geometry),
                    members: preview.dragged,
                }))
            }
            SessionSketchDragPreview::Declined(_) => Ok(None),
        }
    }

    fn commit_point_drag(
        &mut self,
        drag: &SketchPointDragState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<(), String> {
        let Some(target) = window.sketch_point(pixel, drag.edit.plane)? else {
            return Ok(());
        };
        let point = SketchPoint2D {
            id: drag.point,
            position: target,
        };
        let outcome = self
            .files
            .commands(drag.edit.document)
            .map_err(|cause| cause.to_string())?
            .commit_certified_sketch_drag(drag.edit.sketch, &[point])
            .map_err(|cause| cause.to_string())?;
        if let SessionSketchDragCommit::Certified { changed: true, .. } = outcome {
            self.part_scenes.invalidate_presentation();
        }
        Ok(())
    }
}

fn is_spline_point(geometry: &Sketch2D, point: SketchEntityId) -> bool {
    geometry
        .splines()
        .iter()
        .any(|spline| spline.points().contains(&point))
}
