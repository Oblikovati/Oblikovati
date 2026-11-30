// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Pattern Mirror Properties panel (#3918).
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_model::feature::FeatureId;
pub use oblikovati_model::feature::mirror::{
    MirrorComputeMethod as GuiMirrorComputeMethod, MirrorMode as GuiMirrorMode,
    MirrorOriginPlane as GuiMirrorOriginPlane, MirrorPlaneRef as GuiMirrorPlaneRef,
    MirrorSolidOperation as GuiMirrorSolidOperation,
};

/// Active selection target inside the Mirror Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiMirrorPickTarget {
    #[default]
    Features,
    Solids,
    MirrorPlane,
    Surfaces,
}

/// One typed entity picked from the Model Browser or 3D viewport for Mirror.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiMirrorPickKind {
    Feature(FeatureId),
    Solid {
        body: Vec<u8>,
        label: String,
    },
    Surface(FeatureId),
    Plane {
        plane_ref: GuiMirrorPlaneRef,
        origin: [f64; 3],
        normal: [f64; 3],
        label: String,
    },
}

/// Generation-scoped pick event delivered from the desktop owner to the Mirror panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMirrorPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub kind: GuiMirrorPickKind,
}

/// Saved authored settings of an existing Mirror feature for Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMirrorEditSeed {
    pub mode: GuiMirrorMode,
    pub sources: Vec<FeatureId>,
    pub target_body: Option<Vec<u8>>,
    pub target_body_label: Option<String>,
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub plane_ref: Option<GuiMirrorPlaneRef>,
    pub plane_label: String,
    pub remove_original: bool,
    pub solid_operation: GuiMirrorSolidOperation,
    pub compute_method: GuiMirrorComputeMethod,
    pub included_surfaces: Vec<FeatureId>,
}

/// Generation-scoped Mirror create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMirrorRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub mode: GuiMirrorMode,
    pub sources: Vec<FeatureId>,
    pub target_body: Option<Vec<u8>>,
    pub plane_ref: Option<GuiMirrorPlaneRef>,
    pub origin: Option<[f64; 3]>,
    pub normal: Option<[f64; 3]>,
    pub remove_original: bool,
    pub solid_operation: GuiMirrorSolidOperation,
    pub compute_method: GuiMirrorComputeMethod,
    pub included_surfaces: Vec<FeatureId>,
    pub preview_hidden: bool,
}

/// Owner evaluation outcome for a Mirror preview request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiMirrorPreview {
    Incomplete,
    Ready,
    Failed(String),
}

/// Active Mirror preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiMirrorPreviewState {
    pub request: GuiMirrorRequest,
    pub result: GuiMirrorPreview,
}

/// Shell actions for opening, picking, previewing, and committing a Part Pattern Mirror feature.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiMirrorAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetPickTarget(GuiMirrorPickTarget),
    Preview(Box<GuiMirrorRequest>),
    Commit(Box<GuiMirrorRequest>),
}

impl GuiMirrorAction {
    /// Whether this Mirror action is enabled in the current desktop command state.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        let part_open = state.document.is_some()
            && state.authoring == GuiAuthoringContext::Part
            && !state.transaction_open;
        match self {
            Self::Open => part_open && state.certified_part_feature_available,
            Self::OpenEdit(feature) => {
                part_open
                    && state.certified_part_feature_available
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|browser| browser.mirror_edits.contains_key(feature))
            }
            Self::Clear | Self::SetPickTarget(_) => true,
            Self::Preview(request) => {
                part_open
                    && state.certified_part_feature_available
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
            }
            Self::Commit(request) => {
                part_open
                    && state.certified_part_feature_available
                    && state.document == Some(request.document)
                    && state.mirror_preview.as_ref().is_some_and(|preview| {
                        preview.request == **request && preview.result == GuiMirrorPreview::Ready
                    })
            }
        }
    }
}
