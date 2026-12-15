// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Author Create/Edit iMate dialog (#3918).
pub use crate::declarative::view_models::feature::{
    IMateAssemblyType as GuiIMateAssemblyType, IMateCategory as GuiIMateCategory,
    IMateMotionType as GuiIMateMotionType, IMateSolution as GuiIMateSolution,
};
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Saved authored settings of an existing iMate feature for browser Edit iMate hydration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIMateEditSeed {
    pub name: String,
    pub suppressed: bool,
    pub body: Option<Vec<u8>>,
    pub entity: Option<Vec<u8>>,
    pub category: GuiIMateCategory,
    pub assembly_type: GuiIMateAssemblyType,
    pub motion_type: GuiIMateMotionType,
    pub solution: GuiIMateSolution,
    pub offset: String,
    pub angle: String,
    pub ratio: String,
    pub max_limit_enabled: bool,
    pub max_limit: String,
    pub min_limit_enabled: bool,
    pub min_limit: String,
    pub matching_list: Vec<String>,
}

/// Generation-scoped viewport face pick resolved by the desktop owner for iMate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIMatePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub body: Vec<u8>,
    pub entity: Vec<u8>,
}

/// Generation-scoped iMate create/edit draft sent from the dialog to the owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIMateRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub name: String,
    pub suppressed: bool,
    pub body: Option<Vec<u8>>,
    pub entity: Option<Vec<u8>>,
    pub category: GuiIMateCategory,
    pub assembly_type: GuiIMateAssemblyType,
    pub motion_type: GuiIMateMotionType,
    pub solution: GuiIMateSolution,
    pub offset: String,
    pub angle: String,
    pub ratio: String,
    pub max_limit_enabled: bool,
    pub max_limit: String,
    pub min_limit_enabled: bool,
    pub min_limit: String,
    pub matching_list: Vec<String>,
}

/// Owner evaluation outcome for an iMate preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiIMatePreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active iMate preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiIMatePreviewState {
    pub request: GuiIMateRequest,
    pub result: GuiIMatePreview,
}

/// Shell actions for opening, previewing, and committing a Part Author iMate feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiIMateAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    Preview(Box<GuiIMateRequest>),
    Commit(Box<GuiIMateRequest>),
}

impl GuiIMateAction {
    /// Whether this iMate action is enabled in the current desktop command state.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        let part_open = state.document.is_some()
            && state.authoring == GuiAuthoringContext::Part
            && !state.transaction_open;
        match self {
            Self::Open => part_open && state.fillet_available,
            Self::OpenEdit(feature) => {
                part_open
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|browser| browser.imate_edits.contains_key(feature))
            }
            Self::Clear => true,
            Self::Preview(request) => {
                part_open
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
            }
            Self::Commit(request) => {
                part_open
                    && state.fillet_available
                    && state.document == Some(request.document)
                    && state.imate_preview.as_ref().is_some_and(|preview| {
                        preview.request == **request
                            && matches!(preview.result, GuiIMatePreview::Ready)
                    })
            }
        }
    }
}
