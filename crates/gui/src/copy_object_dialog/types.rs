// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Modify Copy Object Properties panel (#3918).
use crate::declarative::view_models::feature::{CopyObjectMethod, CopyObjectOutput};
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Active viewport selection slot inside the Copy Object Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCopyObjectPickMode {
    #[default]
    Bodies,
    Existing,
}

/// Saved authored settings of an existing Copy Object feature for browser Redefine hydration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCopyObjectEditSeed {
    pub feature_name: String,
    pub source_bodies: Vec<Vec<u8>>,
    pub method: CopyObjectMethod,
    pub output: CopyObjectOutput,
    pub existing_target: Option<Vec<u8>>,
    pub delete_original: bool,
}

/// Generation-scoped viewport body pick resolved by the desktop owner for Copy Object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCopyObjectPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub body: Vec<u8>,
}

/// Generation-scoped Copy Object create/redefine draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCopyObjectRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub source_bodies: Vec<Vec<u8>>,
    pub method: CopyObjectMethod,
    pub output: CopyObjectOutput,
    pub existing_target: Option<Vec<u8>>,
    pub delete_original: bool,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Copy Object preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCopyObjectPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Copy Object preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCopyObjectPreviewState {
    pub request: GuiCopyObjectRequest,
    pub result: GuiCopyObjectPreview,
}

/// Shell actions for opening, picking, previewing, and committing a Part Modify Copy Object feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiCopyObjectAction {
    Open,
    OpenRedefine(FeatureId),
    SetPickMode(GuiCopyObjectPickMode),
    Preview(Box<GuiCopyObjectRequest>),
    Commit(Box<GuiCopyObjectRequest>),
    Clear,
}

impl GuiCopyObjectAction {
    /// Whether this Copy Object action is enabled in the current desktop command state.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let part_ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Part
            && state.certified_part_feature_available;
        match self {
            Self::Open => part_ready,
            Self::OpenRedefine(feature) => {
                part_ready
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|browser| browser.copy_object_edits.contains_key(feature))
            }
            Self::SetPickMode(_) | Self::Clear => true,
            Self::Preview(request) => {
                part_ready
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
            }
            Self::Commit(request) => {
                part_ready
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
                    && state.copy_object_preview.as_ref().is_some_and(|preview| {
                        preview.request == **request
                            && preview.result == GuiCopyObjectPreview::Ready
                    })
            }
        }
    }
}
