// SPDX-License-Identifier: GPL-2.0-only
//! The features, the bodies, and the appearances of a part.

use super::{extrude, in_front, is_type, takes_edits};
use crate::{
    GuiAppearanceAction, GuiAuthoringContext, GuiBrowserFeature, GuiCommandState,
    GuiMaterialAction, GuiShellAction as Action,
};
use oblikovati_api::types::DOCUMENT_PART;
use oblikovati_foundation::DatumFeatureId;

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let in_part = state.authoring == GuiAuthoringContext::Part;
    let idle = !state.transaction_open;
    Some(match action {
        Action::SelectBrowserFeature { document, feature } => {
            takes_edits(state, *document) && has_feature(state, *feature)
        }
        Action::EditFeature { document, .. }
        | Action::BrowserChoice { document, .. }
        | Action::SetBodyAppearance { document, .. } => takes_edits(state, *document),
        Action::UpdateBodyProperties { document, .. } => in_front(state, *document),
        Action::AssignPartAsset { document, .. }
        | Action::ModelStateTable { document, .. }
        | Action::OpenClearBodyAppearance { document } => takes_edits(state, *document) && in_part,
        Action::UpdatePart => is_type(state, DOCUMENT_PART) && idle,
        _ => return asset_window(action, state).or_else(|| new_feature(action, state)),
    })
}

/// The windows for the appearances and for a material.
fn asset_window(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let in_part = state.authoring == GuiAuthoringContext::Part;
    Some(match action {
        Action::Appearance(GuiAppearanceAction::OpenBrowser)
        | Action::Material(GuiMaterialAction::Open(_)) => in_part,
        Action::Appearance(_) => state.appearance.is_some(),
        Action::Material(_) => state.material_editor.is_some(),
        _ => return None,
    })
}

/// The commands that open the panel of a feature.
fn new_feature(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let in_part = state.authoring == GuiAuthoringContext::Part && state.document.is_some();
    let ready = in_part && !state.transaction_open;
    Some(match action {
        Action::OpenOffsetPlane => ready && state.browser.is_some(),
        Action::OpenMoveBody
        | Action::OpenShellFeature
        | Action::OpenFillet
        | Action::OpenChamfer => ready,
        Action::OpenExtrude => extrude::open(state),
        Action::OpenFeatureEdit(feature) => can_edit_feature(state, *feature),
        // The window stays open beside each tool, thus it does not wait for a transaction.
        Action::SubdivCheck(_) => state.subdiv_check.is_some(),
        _ => return None,
    })
}

/// The kind of a feature that is only a copy of a body. It has no inputs, thus its edit has nothing
/// to change (#4405).
pub const BASE_FEATURE_KIND: &str = "Convert to Base Feature";

fn can_edit_feature(state: &GuiCommandState, feature: DatumFeatureId) -> bool {
    let editable_ctx = matches!(
        state.authoring,
        GuiAuthoringContext::Part | GuiAuthoringContext::ShapeGenerator
    );
    editable_ctx
        && state.document.is_some()
        && !state.transaction_open
        && feature_row(state, feature).is_some_and(|row| row.kind != BASE_FEATURE_KIND)
}

fn has_feature(state: &GuiCommandState, feature: DatumFeatureId) -> bool {
    feature_row(state, feature).is_some()
}

fn feature_row(state: &GuiCommandState, feature: DatumFeatureId) -> Option<&GuiBrowserFeature> {
    let browser = state.browser.as_ref()?;
    browser.features.iter().find(|row| row.id == feature)
}
