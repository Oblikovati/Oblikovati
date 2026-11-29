// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, and preview types for Part Freeform and Freeform Box (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};
use oblikovati_model::feature::{
    FeatureId, freeform::FreeformBoxDirection, work_plane::WorkPlaneReference,
};

/// Active picking target inside the Freeform Box dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformBoxPickTarget {
    #[default]
    Plane,
    Center,
}

/// Live or committed Freeform Box request sent from the Box dialog to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformBoxRequest {
    pub document: u64,
    pub generation: u64,
    pub form_id: Option<FeatureId>,
    pub plane: WorkPlaneReference,
    pub center_cm: [f64; 2],
    pub length_cm: f64,
    pub width_cm: f64,
    pub height_cm: f64,
    pub length_faces: u32,
    pub width_faces: u32,
    pub height_faces: u32,
    pub direction: FreeformBoxDirection,
    pub symmetry_length: bool,
    pub symmetry_width: bool,
    pub symmetry_height: bool,
}

/// Preview status published by `DesktopOwner` for the active Freeform Box draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformBoxPreview {
    Ready,
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformBoxDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformBoxPreviewState {
    pub request: GuiFreeformBoxRequest,
    pub result: GuiFreeformBoxPreview,
}

/// Plane or center pick delivered from `DesktopOwner` to `FreeformBoxDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformBoxPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub plane: Option<(WorkPlaneReference, String)>,
    pub center_cm: Option<[f64; 2]>,
}

/// Typed GUI actions for the Freeform Box command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformBoxAction {
    Open,
    SetPickTarget(GuiFreeformBoxPickTarget),
    PickOriginPlane(GuiOriginPlaneKind),
    Preview(Box<GuiFreeformBoxRequest>),
    Commit(Box<GuiFreeformBoxRequest>),
    Clear,
}

/// Typed GUI actions for the Freeform editing environment (`Form1` edit / Tools / Edit Form / Finish).
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformAction {
    OpenEdit(FeatureId),
    ToggleSmooth,
    ToggleTranslucent,
    ToggleSelectThrough,
    OpenEditForm,
    CloseEditForm,
    EditForm(crate::GuiFreeformEditFormAction),
    OpenCrease,
    OpenUncrease,
    OpenMergeEdges,
    BeginCrease(crate::GuiFreeformCreaseMode),
    CommitCrease,
    CancelCrease,
    OpenBridge,
    Bridge(crate::GuiFreeformBridgeAction),
    OpenSymmetry,
    SetSymmetryTarget(crate::GuiFreeformSymmetryTarget),
    CloseSymmetry,
    Subdivide(crate::GuiFreeformSubdivideAction),
    OpenWeldVertices,
    BeginWeldVertices(crate::GuiFreeformWeldMode, f64),
    SetWeldMode(crate::GuiFreeformWeldMode, f64),
    CommitWeldVertices,
    CancelWeldVertices,
    OpenMakeUniform,
    MakeUniform(crate::GuiFreeformMakeUniformAction),
    OpenAlignForm,
    AlignForm(crate::GuiFreeformAlignAction),
    Mirror(crate::GuiFreeformMirrorAction),
    Finish,
    AddDistance(crate::GuiFreeformAddDistanceAction),
    Convert(crate::GuiFreeformConvertAction),
    InsertEdge(crate::GuiFreeformInsertEdgeAction),
    MatchEdge(crate::GuiFreeformMatchEdgeAction),
}

impl GuiFreeformBoxAction {
    /// Whether this Freeform Box action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && matches!(
                state.authoring,
                GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
            )
            && state.certified_part_feature_available;
        match self {
            Self::Open | Self::SetPickTarget(_) | Self::PickOriginPlane(_) => ready,
            Self::Clear => true,
            Self::Preview(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && req.length_cm.is_finite()
                    && req.length_cm > 0.0
                    && req.width_cm.is_finite()
                    && req.width_cm > 0.0
                    && req.height_cm.is_finite()
                    && req.height_cm > 0.0
                    && req.length_faces >= 1
                    && req.width_faces >= 1
                    && req.height_faces >= 1
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state.freeform_box_preview.as_ref().is_some_and(|preview| {
                        preview.request == **req
                            && matches!(preview.result, GuiFreeformBoxPreview::Ready)
                    })
            }
        }
    }
}

impl GuiFreeformAction {
    /// Whether this Freeform environment action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let doc_ready = state.document.is_some()
            && !state.transaction_open
            && state.certified_part_feature_available;
        match self {
            Self::OpenEdit(id) => {
                doc_ready
                    && state.authoring == GuiAuthoringContext::Part
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|browser| browser.freeform_features.contains(id))
            }
            Self::ToggleSmooth
            | Self::ToggleTranslucent
            | Self::ToggleSelectThrough
            | Self::OpenEditForm
            | Self::OpenCrease
            | Self::OpenUncrease
            | Self::OpenMergeEdges
            | Self::BeginCrease(_)
            | Self::OpenBridge
            | Self::OpenSymmetry
            | Self::SetSymmetryTarget(_)
            | Self::OpenWeldVertices
            | Self::BeginWeldVertices(_, _)
            | Self::SetWeldMode(_, _)
            | Self::OpenMakeUniform
            | Self::OpenAlignForm
            | Self::Finish => doc_ready && state.authoring == GuiAuthoringContext::Freeform,
            Self::Bridge(action) => action.enabled(state),
            Self::MakeUniform(action) => action.enabled(state),
            Self::AlignForm(action) => action.enabled(state),
            Self::EditForm(action) => action.enabled(state),
            Self::CloseEditForm
            | Self::CancelCrease
            | Self::CloseSymmetry
            | Self::CancelWeldVertices => true,
            Self::CommitCrease => {
                doc_ready
                    && state.authoring == GuiAuthoringContext::Freeform
                    && state
                        .freeform_crease
                        .as_ref()
                        .is_some_and(|c| c.mode.is_some() && c.selected_edge_count > 0)
            }
            Self::CommitWeldVertices => {
                doc_ready
                    && state.authoring == GuiAuthoringContext::Freeform
                    && state
                        .freeform_weld
                        .as_ref()
                        .is_some_and(|w| w.mode.is_some() && w.selected_vertex_count >= 2)
            }
            Self::AddDistance(action) => {
                if matches!(action, crate::GuiFreeformAddDistanceAction::Open)
                    && !state.freeform_smooth_display()
                {
                    false
                } else {
                    action.enabled(state)
                }
            }
            Self::Convert(action) => action.enabled(state),
            Self::InsertEdge(action) => action.enabled(state),
            Self::Subdivide(action) => action.enabled(state),
            Self::MatchEdge(action) => action.enabled(state),
            Self::Mirror(action) => action.enabled(state),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn freeform_state(faceted: bool) -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            active_freeform_feature: Some(FeatureId(1)),
            certified_part_feature_available: true,
            freeform_faceted_display: faceted,
            ..GuiCommandState::default()
        }
    }

    #[test]
    fn toggle_smooth_and_add_distance_enablement_tracks_display_mode() {
        let add_dist = GuiFreeformAction::AddDistance(crate::GuiFreeformAddDistanceAction::Open);
        let smooth = freeform_state(false);
        assert!(smooth.freeform_smooth_display());
        assert!(GuiFreeformAction::ToggleSmooth.enabled(&smooth));
        assert!(add_dist.enabled(&smooth));

        let faceted = freeform_state(true);
        assert!(!faceted.freeform_smooth_display());
        assert!(GuiFreeformAction::ToggleSmooth.enabled(&faceted));
        assert!(!add_dist.enabled(&faceted));

        let part = GuiCommandState {
            authoring: GuiAuthoringContext::Part,
            ..smooth
        };
        assert!(!GuiFreeformAction::ToggleSmooth.enabled(&part));
        assert!(!add_dist.enabled(&part));
    }

    #[test]
    fn toggle_translucent_enabled_only_in_freeform_context() {
        let mut state = GuiCommandState {
            document: Some(1),
            certified_part_feature_available: true,
            authoring: GuiAuthoringContext::Part,
            ..GuiCommandState::default()
        };
        assert!(!GuiFreeformAction::ToggleTranslucent.enabled(&state));
        state.authoring = GuiAuthoringContext::Freeform;
        assert!(GuiFreeformAction::ToggleTranslucent.enabled(&state));
        state.transaction_open = true;
        assert!(!GuiFreeformAction::ToggleTranslucent.enabled(&state));
    }
}
