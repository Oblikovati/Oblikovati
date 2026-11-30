// SPDX-License-Identifier: GPL-2.0-only
//! Interactive assembly Free Move state, actions, and command availability.

use crate::GuiCommandState;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;

/// Status bar prompt shown while assembly Free Move is active.
pub const FREE_MOVE_PROMPT: &str = "Drag a component to a new location";

/// Status bar notice shown when Free Move is started on a grounded occurrence.
pub const FREE_MOVE_GROUNDED_NOTICE: &str = "Cannot drag ground component";

/// Tooltip text for the Assemble ribbon Free Move command.
pub(crate) const FREE_MOVE_TOOLTIP: &str = "Free Move (V)\nMove components without applying relationships; elastic band indicates relationship dependencies.";

/// Live assembly Free Move command state owned by `DesktopOwner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiAssemblyFreeMoveState {
    pub assembly: u64,
}

/// GUI actions controlling assembly Free Move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiAssemblyFreeMoveAction {
    /// Activate Free Move for the active assembly document.
    Start,
    /// Activate Free Move targeting a specific browser occurrence.
    StartForOccurrence(crate::GuiOccurrencePath),
    /// Exit Free Move and return the command status to Ready.
    End,
}

impl GuiAssemblyFreeMoveAction {
    /// Whether this Free Move action is available in the given command state.
    /// Example: `GuiAssemblyFreeMoveAction::Start.enabled(&state)`.
    pub(crate) fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Start | Self::StartForOccurrence(_) => {
                state.document.is_some()
                    && !state.active_express()
                    && state.document_type == Some(DOCUMENT_ASSEMBLY)
                    && !state.transaction_open
            }
            Self::End => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART};

    #[test]
    fn start_enabled_only_in_idle_full_assembly() {
        let mut state = GuiCommandState::default();
        assert!(!GuiAssemblyFreeMoveAction::Start.enabled(&state));

        state.document = Some(1);
        state.document_type = Some(DOCUMENT_PART);
        assert!(!GuiAssemblyFreeMoveAction::Start.enabled(&state));

        state.document_type = Some(DOCUMENT_ASSEMBLY);
        assert!(GuiAssemblyFreeMoveAction::Start.enabled(&state));
        assert!(GuiAssemblyFreeMoveAction::StartForOccurrence(vec![(1, 0, 0)]).enabled(&state));

        state.transaction_open = true;
        assert!(!GuiAssemblyFreeMoveAction::Start.enabled(&state));
        assert!(!GuiAssemblyFreeMoveAction::StartForOccurrence(vec![(1, 0, 0)]).enabled(&state));
        assert!(GuiAssemblyFreeMoveAction::End.enabled(&state));
    }
}
