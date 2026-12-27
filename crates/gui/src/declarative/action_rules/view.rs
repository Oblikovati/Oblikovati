// SPDX-License-Identifier: GPL-2.0-only
//! The camera, the selection, and what the view shows.

use super::{in_front, is_type};
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction as Action};
use oblikovati_api::types::DOCUMENT_PART;

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        Action::SetOverlayVisibility(..)
        | Action::OrientView { .. }
        | Action::SetViewProjection(_)
        | Action::SetOrientationSelectionLock(_)
        | Action::ViewCommand(_)
        | Action::SectionView(_) => state.document.is_some(),
        Action::ClickModel { document, .. } | Action::ContextClickModel { document, .. } => {
            in_front(state, *document)
        }
        Action::LookAtSelection => state.look_at_available,
        Action::SetSelectionMode(_)
        | Action::OpenSelectionFilter
        | Action::SetSelectionEnabled { .. }
        | Action::MoveSelectionKind { .. }
        | Action::ResetSelectionFilter => has_selection_filter(state),
        _ => return None,
    })
}

/// The click of an assembly selects only occurrences, thus there is no choice.
fn has_selection_filter(state: &GuiCommandState) -> bool {
    state.document.is_some()
        && !state.transaction_open
        && state.authoring != GuiAuthoringContext::Sketch
        && is_type(state, DOCUMENT_PART)
}
