// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Dimension tool, Driven Dimension mode, and inline editor state.
use std::collections::BTreeMap;

#[path = "owner_spatial_sketch_dimension_ops.rs"]
mod ops;
pub(in crate::owner) use ops::append_dimension_overlays;

use super::parallel::reset_constraint_tools;
use super::*;
use oblikovati_gui::{
    GuiSpatialDimensionAnnotation, GuiSpatialDimensionEditorState, GuiSpatialDimensionState,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchDimensionKind, parse_spatial_dimension_angle_deg,
        parse_spatial_dimension_length_mm,
    },
};

pub(in crate::owner) const DIMENSION_PROMPT: &str = "Select geometry to dimension";

#[derive(Clone, Debug)]
pub(in crate::owner) enum SpatialDimensionSelection {
    Line(SketchEntityId),
    ConnectedLines {
        first: SketchEntityId,
        second: SketchEntityId,
    },
    Arc(SketchEntityId),
}

#[derive(Clone, Debug)]
pub(in crate::owner) struct SpatialDimensionEditorDraft {
    pub existing_id: Option<SketchEntityId>,
    pub name: String,
    pub kind: SpatialSketchDimensionKind,
    pub driven: bool,
    pub generated_value: f64,
    pub value_text: String,
    pub text_position: [f64; 3],
    pub screen_pixel: [i32; 2],
}

#[derive(Default)]
pub(in crate::owner) struct SpatialDimensionToolState {
    pub active: bool,
    pub driven_mode: bool,
    pub selection: Option<SpatialDimensionSelection>,
    pub editor: Option<SpatialDimensionEditorDraft>,
    pub selected_dimension: Option<(DocumentSketchId, SketchEntityId)>,
    pub annotation_pixels: BTreeMap<SketchEntityId, [i32; 2]>,
}

impl SpatialDimensionToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.driven_mode = false;
        self.selection = None;
        self.editor = None;
        self.selected_dimension = None;
        self.annotation_pixels.clear();
    }

    pub(in crate::owner) fn reset_tool(&mut self) {
        self.active = false;
        self.selection = None;
        self.editor = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        self.active.then_some(DIMENSION_PROMPT)
    }

    pub(in crate::owner) fn is_selected_line(
        &self,
        _sketch_id: DocumentSketchId,
        line_id: SketchEntityId,
    ) -> bool {
        match self.selection {
            Some(SpatialDimensionSelection::Line(id)) => id == line_id,
            Some(SpatialDimensionSelection::ConnectedLines { first, second }) => {
                first == line_id || second == line_id
            }
            _ => false,
        }
    }

    pub(in crate::owner) fn is_selected_arc(
        &self,
        _sketch_id: DocumentSketchId,
        arc_id: SketchEntityId,
    ) -> bool {
        matches!(self.selection, Some(SpatialDimensionSelection::Arc(id)) if id == arc_id)
    }

    pub(in crate::owner) fn gui_state(
        &self,
        sketch_id: DocumentSketchId,
        spatial: Option<&SpatialSketch>,
    ) -> GuiSpatialDimensionState {
        let editor = match &self.editor {
            Some(draft) => GuiSpatialDimensionEditorState {
                open: true,
                title: if draft.driven {
                    format!("Driven Dimension : {}", draft.name)
                } else {
                    format!("Edit Dimension : {}", draft.name)
                },
                value_text: draft.value_text.clone(),
                driven: draft.driven,
                screen_pixel: draft.screen_pixel,
            },
            None => GuiSpatialDimensionEditorState::default(),
        };
        let annotations = spatial
            .map(|sketch| {
                sketch
                    .dimensions()
                    .iter()
                    .enumerate()
                    .map(|(idx, dim)| {
                        let fallback = [480 + (idx as i32) * 40, 240 + (idx as i32) * 24];
                        let screen_pixel = self
                            .annotation_pixels
                            .get(&dim.id)
                            .copied()
                            .unwrap_or(fallback);
                        GuiSpatialDimensionAnnotation {
                            id: dim.id,
                            label: dim.display_label(),
                            driven: dim.driven,
                            selected: self.selected_dimension == Some((sketch_id, dim.id)),
                            screen_pixel,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        GuiSpatialDimensionState {
            active: self.active,
            driven_mode: self.driven_mode,
            editor,
            annotations,
        }
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn start_spatial_dimension(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        st.active = false;
        st.point.active = false;
        st.arc.mode = None;
        st.arc.points.clear();
        st.arc.clear_selection();
        st.bend.active = false;
        st.bend.clear_selection();
        reset_constraint_tools(st);
        st.spline.clear_selection();
        st.clear_pending_input();
        st.selected_line = None;
        st.reposition_preview = false;
        st.selected_constraint = None;
        st.coincident_error = false;
        st.candidates.clear();
        st.pick_cue = None;
        st.dimension.active = true;
        st.dimension.selection = None;
        st.dimension.editor = None;
        true
    }

    pub(in crate::owner) fn toggle_spatial_driven_dimension(&mut self) -> bool {
        let dim = &mut self.create_features.spatial_sketch.line.dimension;
        dim.driven_mode = !dim.driven_mode;
        true
    }

    pub(in crate::owner) fn set_spatial_dimension_editor_text(&mut self, text: String) -> bool {
        if let Some(editor) = self
            .create_features
            .spatial_sketch
            .line
            .dimension
            .editor
            .as_mut()
        {
            editor.value_text = text;
            return true;
        }
        false
    }

    pub(in crate::owner) fn open_spatial_dimension_editor(
        &mut self,
        dim_id: SketchEntityId,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Some(dim) = session
            .snapshot()
            .sketches
            .spatial(sketch_id)
            .and_then(|s| s.dimension(dim_id))
            .cloned()
        else {
            return Ok(false);
        };
        let st = &mut self.create_features.spatial_sketch.line;
        let screen_pixel = st
            .dimension
            .annotation_pixels
            .get(&dim.id)
            .copied()
            .unwrap_or(st.hud_pixel);
        st.dimension.editor = Some(SpatialDimensionEditorDraft {
            existing_id: Some(dim.id),
            name: dim.name.clone(),
            kind: dim.kind,
            driven: dim.driven,
            generated_value: dim.value,
            value_text: dim.editor_text(),
            text_position: dim.text_position,
            screen_pixel,
        });
        Ok(true)
    }

    pub(in crate::owner) fn confirm_spatial_dimension_editor(&mut self) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let Some(draft) = self
            .create_features
            .spatial_sketch
            .line
            .dimension
            .editor
            .clone()
        else {
            return Ok(false);
        };
        let parsed_value = match draft.kind {
            SpatialSketchDimensionKind::Length { .. }
            | SpatialSketchDimensionKind::Radius { .. } => {
                parse_spatial_dimension_length_mm(&draft.value_text)?
            }
            SpatialSketchDimensionKind::Angle { .. } => {
                parse_spatial_dimension_angle_deg(&draft.value_text)?
            }
        };
        let dim_id = self.commit_spatial_dimension(document, sketch_id, &draft, parsed_value)?;
        let st = &mut self.create_features.spatial_sketch.line.dimension;
        st.editor = None;
        st.selection = None;
        st.annotation_pixels.insert(dim_id, draft.screen_pixel);
        Ok(true)
    }

    pub(in crate::owner) fn close_spatial_dimension_editor(&mut self) -> Result<bool, String> {
        let Some(draft) = self
            .create_features
            .spatial_sketch
            .line
            .dimension
            .editor
            .take()
        else {
            return Ok(false);
        };
        self.create_features.spatial_sketch.line.dimension.selection = None;
        if draft.existing_id.is_none()
            && draft.driven
            && let Some(document) = self.files.workspace().active_document()
            && let Some(sketch_id) = self.active_spatial_sketch_for(document)
        {
            let dim_id =
                self.commit_spatial_dimension(document, sketch_id, &draft, draft.generated_value)?;
            self.create_features
                .spatial_sketch
                .line
                .dimension
                .annotation_pixels
                .insert(dim_id, draft.screen_pixel);
        }
        Ok(true)
    }

    pub(in crate::owner) fn refresh_spatial_dimension_pixels(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        window: &dyn crate::HeadWindow,
    ) {
        let Ok(session) = self.files.workspace().session(document) else {
            return;
        };
        let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
            return;
        };
        let pixels = &mut self
            .create_features
            .spatial_sketch
            .line
            .dimension
            .annotation_pixels;
        for dim in spatial.dimensions() {
            if let Ok(px) = window.model_pixel(dim.text_position) {
                pixels.insert(dim.id, px);
            }
        }
    }
}
