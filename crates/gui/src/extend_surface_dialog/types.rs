// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI contract types for the Part Surface Extend Properties panel (#3918).
use crate::declarative::view_models::feature::{
    ExtendSurfaceExtent, ExtendSurfaceMethod, ExtendSurfaceTermination,
};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Active extent mode selected in the Extend Surface Properties panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiExtendSurfaceExtentMode {
    #[default]
    Distance,
    To,
}

/// Saved authored settings of an existing Extend Surface feature for browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiExtendSurfaceEditSeed {
    pub target_body: Vec<u8>,
    pub edges: Vec<Vec<u8>>,
    pub edge_chain: bool,
    pub extent: ExtendSurfaceExtent,
    pub method: ExtendSurfaceMethod,
}

/// Generation-scoped viewport pick resolved by the desktop owner for Extend Surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiExtendSurfacePick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub target_body: Option<Vec<u8>>,
    pub edges: Vec<Vec<u8>>,
    pub termination: Option<ExtendSurfaceTermination>,
}

/// Generation-scoped Extend Surface create/edit draft sent from the Properties panel to the owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiExtendSurfaceRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub target_body: Option<Vec<u8>>,
    pub edges: Vec<Vec<u8>>,
    pub edge_chain: bool,
    pub extent_mode: GuiExtendSurfaceExtentMode,
    /// Parsed positive distance in model units (cm) when `Distance` extent is valid.
    pub distance: Option<f64>,
    /// Selected termination target when `To` extent is active.
    pub termination: Option<ExtendSurfaceTermination>,
    pub method: ExtendSurfaceMethod,
    pub preview_hidden: bool,
}

impl GuiExtendSurfaceRequest {
    /// Build a resolved model extent when all required extent inputs are supplied.
    pub fn resolved_extent(&self) -> Option<ExtendSurfaceExtent> {
        match self.extent_mode {
            GuiExtendSurfaceExtentMode::Distance => self
                .distance
                .filter(|d| d.is_finite() && *d > 0.0)
                .map(ExtendSurfaceExtent::Distance),
            GuiExtendSurfaceExtentMode::To => self.termination.clone().map(ExtendSurfaceExtent::To),
        }
    }
}

/// Owner evaluation outcome for an Extend Surface preview request.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiExtendSurfacePreview {
    Incomplete,
    Ready { area_mm2: f64 },
    Failed(String),
}

/// Active Extend Surface preview state synchronized from the desktop owner.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiExtendSurfacePreviewState {
    pub request: GuiExtendSurfaceRequest,
    pub result: GuiExtendSurfacePreview,
}

/// Shell actions for opening, picking, previewing, and committing Part Surface Extend.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiExtendSurfaceAction {
    Open,
    OpenEdit(FeatureId),
    Clear,
    SetEdgeChain(bool),
    SetPickTermination(bool),
    Preview(Box<GuiExtendSurfaceRequest>),
    Commit(Box<GuiExtendSurfaceRequest>),
}

crate::feature_properties::part_dialog_macros::impl_part_action_enabled_commit_gated! {
    GuiExtendSurfaceAction,
    open_gated: false,
    edits_field: extend_surface_edits,
    preview_field: extend_surface_preview,
    ready_pat: GuiExtendSurfacePreview::Ready { .. },
    avail_field: fillet_available,
    passthrough: [Self::SetEdgeChain(_), Self::SetPickTermination(_)],
    commit_guard: |request: &GuiExtendSurfaceRequest| !request.edges.is_empty() && request.resolved_extent().is_some()
}
