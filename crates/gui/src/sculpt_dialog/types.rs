// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI actions, preview state, and edit seeds for Part Surface Sculpt (#3918).
use crate::declarative::view_models::feature::{
    SculptOperation, SculptSurfaceSelection, SculptSurfaceSide,
};
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Which selection slot in the Sculpt dialog receives the next pick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSculptPickMode {
    #[default]
    Surfaces,
    Solid,
}

/// Persisted Sculpt inputs hydrated when opening Edit Feature from the Model Browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSculptEditSeed {
    pub operation: SculptOperation,
    pub surfaces: Vec<SculptSurfaceSelection>,
    pub surface_names: Vec<String>,
    pub target_solid: Option<Vec<u8>>,
    pub target_solid_name: Option<String>,
}

/// Kind of geometry picked from the viewport or Model Browser for Sculpt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSculptPickKind {
    Surface { key: Vec<u8>, name: String },
    Solid { key: Vec<u8>, name: String },
}

/// Generation-scoped viewport/browser pick delivered to `SculptDialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSculptPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub kind: GuiSculptPickKind,
}

/// Draft Sculpt request sent for live preview or transactional commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSculptRequest {
    pub document: u64,
    pub generation: u64,
    pub editing: Option<FeatureId>,
    pub operation: SculptOperation,
    pub surfaces: Vec<SculptSurfaceSelection>,
    pub target_solid: Option<Vec<u8>>,
    pub preview_enabled: bool,
}

/// Owner preview status for the current Sculpt draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSculptPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `SculptDialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSculptPreviewState {
    pub request: GuiSculptRequest,
    pub result: GuiSculptPreview,
    pub curve_count: usize,
    pub solid_highlighted: bool,
}

/// Actions dispatched between the GUI Sculpt dialog and `DesktopOwner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSculptAction {
    Open,
    OpenEdit(FeatureId),
    SetPickMode(GuiSculptPickMode),
    Preview(Box<GuiSculptRequest>),
    Commit(Box<GuiSculptRequest>),
    Clear,
}

impl GuiSculptAction {
    /// True when the Sculpt action is allowed for the active document state.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Open => {
                state.authoring == GuiAuthoringContext::Part
                    && state.document.is_some()
                    && !state.transaction_open
            }
            Self::OpenEdit(feature) => {
                state.authoring == GuiAuthoringContext::Part
                    && state.document.is_some()
                    && !state.transaction_open
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|browser| browser.sculpt_edits.contains_key(feature))
            }
            Self::SetPickMode(_) | Self::Preview(_) | Self::Clear => {
                state.authoring == GuiAuthoringContext::Part && state.document.is_some()
            }
            Self::Commit(request) => {
                state.authoring == GuiAuthoringContext::Part
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
                    && !state.transaction_open
                    && state.sculpt_preview.as_ref().is_some_and(|preview| {
                        preview.request == **request && preview.result == GuiSculptPreview::Ready
                    })
            }
        }
    }
}

/// Short label for a surface side choice inside the Side Selection dropdown.
pub(super) fn side_label(side: SculptSurfaceSide) -> &'static str {
    match side {
        SculptSurfaceSide::Direction1 => "Direction 1",
        SculptSurfaceSide::Direction2 => "Direction 2",
        SculptSurfaceSide::Both => "Both",
    }
}
