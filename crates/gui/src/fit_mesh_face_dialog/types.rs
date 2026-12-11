// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, preview, and edit-seed types for Part Surface Fit Mesh Face (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::DatumFeatureId as FeatureId;
use oblikovati_model::feature::fit_mesh_face::FitMeshFaceType;

/// Live or committed Fit Mesh Face request sent from the Properties panel to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFitMeshFaceRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub target_body: Vec<u8>,
    pub facets: Vec<Vec<u8>>,
    pub face_type: FitMeshFaceType,
    pub brush_size: u32,
    pub tolerance_cm: f64,
    pub preview_hidden: bool,
}

/// Preview status published by `DesktopOwner` for the active Fit Mesh Face draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFitMeshFacePreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by the Fit Mesh Face Properties panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFitMeshFacePreviewState {
    pub request: GuiFitMeshFaceRequest,
    pub result: GuiFitMeshFacePreview,
}

/// Viewport mesh-facet pick delivered from `DesktopOwner` to `FitMeshFaceDialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiFitMeshFacePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub target_body: Vec<u8>,
    pub facets: Vec<Vec<u8>>,
}

/// Authored Fit Mesh Face settings exposed for Model Browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFitMeshFaceEditSeed {
    pub target_body: Vec<u8>,
    pub facets: Vec<Vec<u8>>,
    pub face_type: FitMeshFaceType,
    pub brush_size: u32,
    pub tolerance_cm: f64,
}

/// Typed GUI actions dispatched between the ribbon/browser/Properties panel and `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFitMeshFaceAction {
    Open,
    OpenEdit(FeatureId),
    OpenRepeat,
    OpenRedefine(FeatureId),
    SetBrushSize(u32),
    SetTolerance(f64),
    SetSelectingFacets(bool),
    Preview(Box<GuiFitMeshFaceRequest>),
    Commit(Box<GuiFitMeshFaceRequest>),
    Clear,
}

impl GuiFitMeshFaceAction {
    /// Whether this Fit Mesh Face action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let part_ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Part
            && state.certified_part_feature_available;
        match self {
            Self::Open | Self::OpenRepeat => part_ready,
            Self::OpenEdit(id) | Self::OpenRedefine(id) => {
                part_ready
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|b| b.fit_mesh_face_edits.contains_key(id))
            }
            Self::SetBrushSize(_) | Self::SetTolerance(_) | Self::SetSelectingFacets(_) => {
                part_ready
            }
            Self::Clear => true,
            Self::Preview(request) => {
                part_ready
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
                    && request.brush_size >= 1
                    && request.tolerance_cm.is_finite()
                    && request.tolerance_cm > 0.0
            }
            Self::Commit(request) => {
                self.preview_matches_ready(state, request)
                    && part_ready
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
            }
        }
    }

    fn preview_matches_ready(
        &self,
        state: &GuiCommandState,
        request: &GuiFitMeshFaceRequest,
    ) -> bool {
        state.fit_mesh_face_preview.as_ref().is_some_and(|preview| {
            preview.request == *request && matches!(preview.result, GuiFitMeshFacePreview::Ready)
        })
    }
}
