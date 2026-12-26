// SPDX-License-Identifier: GPL-2.0-only
//! The components of an assembly, and the windows that change them.

use super::is_type;
use crate::{GuiCommandState, GuiShellAction as Action};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let takes_components = is_type(state, DOCUMENT_ASSEMBLY) && !state.transaction_open;
    Some(match action {
        Action::OpenAssemblyBom => takes_components && state.document.is_some(),
        Action::Placement(_) => takes_components,
        Action::AnswerSuppression(_) => true,
        Action::ComponentCreation(_) => state.component_creation.is_some(),
        Action::CloseComponentProperties => state.component_properties.is_some(),
        Action::Relationship(_) => state.relationship_window.is_some(),
        Action::Motion(_) => state.motion_window.is_some(),
        Action::Analysis(_) => state.conflict_analysis.is_some(),
        Action::Bill(_) => state.bill_window.is_some(),
        Action::Pattern(_) => state.pattern_window.is_some(),
        Action::CopyComponents(_) => state.copy_window.is_some(),
        Action::SimplifyAssembly(_) => state.simplify_window.is_some() || state.simplify_needs_file,
        _ => return None,
    })
}
