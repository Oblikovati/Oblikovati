// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, filter, request, pick, preview, and annotation types for Freeform Add Distance (#3918).
use crate::{GuiAuthoringContext, GuiCommandState, GuiOriginPlaneKind};
use oblikovati_model::feature::work_plane::WorkPlaneReference;

/// Active picking target inside the Freeform Add Distance dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformAddDistancePickTarget {
    #[default]
    Entity,
    Plane,
}

/// Entity selection filter offered by the Freeform Add Distance dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiFreeformEntityFilter {
    #[default]
    All,
    Point,
    Edge,
    Face,
    Body,
}

impl GuiFreeformEntityFilter {
    /// All supported entity filters in display order.
    pub const ALL: [Self; 5] = [Self::All, Self::Point, Self::Edge, Self::Face, Self::Body];

    /// Display label shown in the Add Distance dialog.
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Point => "Point",
            Self::Edge => "Edge",
            Self::Face => "Face",
            Self::Body => "Body",
        }
    }
}

/// Live or committed Freeform Add Distance request sent to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformAddDistanceRequest {
    pub document: u64,
    pub generation: u64,
    pub entity_point_cm: [f64; 3],
    pub entity_label: String,
    pub plane: WorkPlaneReference,
    pub plane_label: String,
    pub filter: GuiFreeformEntityFilter,
}

/// Preview status published by `DesktopOwner` for the active Freeform Add Distance draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformAddDistancePreview {
    Ready { distance_cm: f64 },
    Incomplete,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by `FreeformAddDistanceDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformAddDistancePreviewState {
    pub request: GuiFreeformAddDistanceRequest,
    pub result: GuiFreeformAddDistancePreview,
}

/// Entity or plane pick delivered from `DesktopOwner` to `FreeformAddDistanceDialog`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformAddDistancePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub entity: Option<([f64; 3], String)>,
    pub plane: Option<(WorkPlaneReference, String)>,
}

/// Visible distance annotation attached to the active Freeform feature.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreeformDistanceAnnotation {
    pub point_world_cm: [f64; 3],
    pub plane_point_world_cm: [f64; 3],
    pub distance_cm: f64,
    pub entity_label: String,
    pub plane_label: String,
}

/// Typed GUI actions for the Freeform Add Distance command.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiFreeformAddDistanceAction {
    Open,
    SetPickTarget(GuiFreeformAddDistancePickTarget),
    SetFilter(GuiFreeformEntityFilter),
    PickOriginPlane(GuiOriginPlaneKind),
    Preview(Box<GuiFreeformAddDistanceRequest>),
    Commit(Box<GuiFreeformAddDistanceRequest>),
    Clear,
}

impl GuiFreeformAddDistanceAction {
    /// Whether this Freeform Add Distance action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Freeform
            && state.active_freeform_feature.is_some()
            && state.certified_part_feature_available;
        match self {
            Self::Open | Self::SetPickTarget(_) | Self::SetFilter(_) | Self::PickOriginPlane(_) => {
                ready
            }
            Self::Clear => true,
            Self::Preview(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && req.entity_point_cm.iter().all(|v| v.is_finite())
            }
            Self::Commit(req) => {
                ready
                    && state.document == Some(req.document)
                    && state.document_generation == Some(req.generation)
                    && state
                        .freeform_add_distance_preview
                        .as_ref()
                        .is_some_and(|preview| {
                            preview.request == **req
                                && matches!(
                                    preview.result,
                                    GuiFreeformAddDistancePreview::Ready { .. }
                                )
                        })
            }
        }
    }
}
