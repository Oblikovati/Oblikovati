// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI action, request, pick, preview, and edit-seed types for Part Simplify (#3918).
use crate::declarative::view_models::feature::{
    SimplifyBodyMode, SimplifyEnvelopeMode, SimplifyEnvelopeType, SimplifyFeatureRemoval,
    SimplifyPreset, SimplifyRemovalMode,
};
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_foundation::DatumFeatureId as FeatureId;

/// Which Simplify body selector currently receives 3D viewport body clicks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSimplifyPickMode {
    #[default]
    Bodies,
    Envelopes,
}

/// Live analytic body inventory (pre-Simplify solid keys and bounding diagonals in cm).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSimplifyBodySummary {
    pub bodies: Vec<(Vec<u8>, f64)>,
    pub assembly: Option<super::assembly::GuiAssemblySimplifySummary>,
}

impl GuiSimplifyBodySummary {
    /// Total solid count available to Simplify.
    pub fn total(&self) -> usize {
        self.bodies.len()
    }

    /// Count how many bodies are excluded under the active selection mode and size threshold.
    pub fn excluded_count(
        &self,
        mode: SimplifyBodyMode,
        selected: &[Vec<u8>],
        exclude_by_size: bool,
        max_diagonal_cm: Option<f64>,
    ) -> usize {
        let threshold = exclude_by_size.then_some(max_diagonal_cm).flatten();
        self.bodies
            .iter()
            .filter(|(key, diag)| {
                let size_excluded = threshold.is_some_and(|limit| *diag <= limit + 1e-9);
                let manually_selected = selected.iter().any(|entry| entry == key);
                match mode {
                    SimplifyBodyMode::Exclude => size_excluded || manually_selected,
                    SimplifyBodyMode::Include => {
                        size_excluded || (!selected.is_empty() && !manually_selected)
                    }
                }
            })
            .count()
    }
}

/// Live or committed Simplify request sent from the Properties panel to `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSimplifyRequest {
    pub document: u64,
    pub generation: u64,
    pub feature: Option<FeatureId>,
    pub preset: SimplifyPreset,
    pub body_mode: SimplifyBodyMode,
    pub selected_bodies: Vec<Vec<u8>>,
    pub exclude_by_size: bool,
    pub max_diagonal_cm: f64,
    pub envelope_mode: SimplifyEnvelopeMode,
    pub envelope_type: SimplifyEnvelopeType,
    pub envelope_bodies: Vec<Vec<u8>>,
    pub remove_holes: SimplifyFeatureRemoval,
    pub remove_fillets: SimplifyFeatureRemoval,
    pub remove_chamfers: SimplifyFeatureRemoval,
    pub remove_pockets: SimplifyFeatureRemoval,
    pub remove_embosses: SimplifyFeatureRemoval,
    pub remove_tunnels: SimplifyRemovalMode,
    pub fill_internal_voids: bool,
    pub remove_internal_bodies: bool,
    pub preview_hidden: bool,
}

/// Preview status published by `DesktopOwner` for the active Simplify draft.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSimplifyPreview {
    Ready,
    Failed(String),
}

/// Generation-scoped preview snapshot consumed by the Simplify Properties panel.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSimplifyPreviewState {
    pub request: GuiSimplifyRequest,
    pub result: GuiSimplifyPreview,
    pub summary: GuiSimplifyBodySummary,
}

/// Viewport body pick delivered from `DesktopOwner` to `SimplifyDialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSimplifyPick {
    pub document: u64,
    pub generation: u64,
    pub sequence: u64,
    pub body: Vec<u8>,
}

/// Authored Simplify settings exposed for Model Browser Edit Feature hydration.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSimplifyEditSeed {
    pub preset: SimplifyPreset,
    pub body_mode: SimplifyBodyMode,
    pub selected_bodies: Vec<Vec<u8>>,
    pub exclude_by_size: bool,
    pub max_diagonal_cm: f64,
    pub envelope_mode: SimplifyEnvelopeMode,
    pub envelope_type: SimplifyEnvelopeType,
    pub envelope_bodies: Vec<Vec<u8>>,
    pub remove_holes: SimplifyFeatureRemoval,
    pub remove_fillets: SimplifyFeatureRemoval,
    pub remove_chamfers: SimplifyFeatureRemoval,
    pub remove_pockets: SimplifyFeatureRemoval,
    pub remove_embosses: SimplifyFeatureRemoval,
    pub remove_tunnels: SimplifyRemovalMode,
    pub fill_internal_voids: bool,
    pub remove_internal_bodies: bool,
}

/// Typed GUI actions dispatched between the ribbon/browser/Properties panel and `DesktopOwner`.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSimplifyAction {
    Open,
    OpenEdit(FeatureId),
    SetPickMode(GuiSimplifyPickMode),
    Preview(Box<GuiSimplifyRequest>),
    Commit(Box<GuiSimplifyRequest>),
    Clear,
    AssemblyOpen,
    AssemblySetPickMode(bool),
    AssemblyPreview(Box<super::assembly::GuiAssemblySimplifyRequest>),
    AssemblyCommit(Box<super::assembly::GuiAssemblySimplifyRequest>),
    AssemblyCancel(Option<String>),
}

impl GuiSimplifyAction {
    /// Whether this Simplify action is enabled in the current authoring context.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        let part_ready = state.document.is_some()
            && !state.transaction_open
            && state.authoring == GuiAuthoringContext::Part
            && state.certified_part_feature_available;
        let assembly_ready = state.document.is_some()
            && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
            && !state.active_express()
            && !state.transaction_open;
        match self {
            Self::Open => part_ready || assembly_ready,
            Self::OpenEdit(id) => {
                part_ready
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|browser| browser.simplify_edits.contains_key(id))
            }
            Self::SetPickMode(_) => part_ready,
            Self::Clear | Self::AssemblyCancel(_) => true,
            Self::AssemblyOpen | Self::AssemblySetPickMode(_) => assembly_ready,
            Self::AssemblyPreview(request) | Self::AssemblyCommit(request) => {
                assembly_ready
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
                    && request.max_diagonal_cm.is_finite()
                    && (!request.exclude_by_size || request.max_diagonal_cm > 0.0)
            }
            Self::Preview(request) => {
                part_ready
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
                    && request.max_diagonal_cm.is_finite()
                    && (!request.exclude_by_size || request.max_diagonal_cm > 0.0)
            }
            Self::Commit(request) => {
                part_ready
                    && state.document == Some(request.document)
                    && state.document_generation == Some(request.generation)
                    && state.simplify_preview.as_ref().is_some_and(|preview| {
                        preview.request == **request
                            && matches!(preview.result, GuiSimplifyPreview::Ready)
                    })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::wire::DocumentInfo;

    #[test]
    fn simplify_open_is_disabled_in_express_assembly_and_enabled_in_full_assembly() {
        let mut state = GuiCommandState {
            document: Some(7),
            document_type: Some(oblikovati_api::types::DOCUMENT_ASSEMBLY),
            documents: vec![DocumentInfo {
                id: 7,
                name: "Assembly1.oad".into(),
                express: true,
                ..DocumentInfo::default()
            }],
            ..GuiCommandState::default()
        };
        assert!(!GuiSimplifyAction::Open.enabled(&state));
        state.documents[0].express = false;
        assert!(GuiSimplifyAction::Open.enabled(&state));
    }
}
