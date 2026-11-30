// SPDX-License-Identifier: GPL-2.0-only
//! Interactive assembly Free Move session: activation, status prompt, and Escape exit.

use super::*;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_gui::{
    FREE_MOVE_GROUNDED_NOTICE, FREE_MOVE_PROMPT, GuiAssemblyFreeMoveAction,
    GuiAssemblyFreeMoveState, GuiOccurrencePath,
};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey};

#[derive(Default)]
pub(in crate::owner) struct AssemblyFreeMoveSession {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) assembly: Option<u64>,
}

impl AssemblyFreeMoveSession {
    pub(in crate::owner) fn to_gui(
        &self,
        active_document: Option<u64>,
    ) -> Option<GuiAssemblyFreeMoveState> {
        if !self.active || self.assembly != active_document {
            return None;
        }
        Some(GuiAssemblyFreeMoveState {
            assembly: self.assembly?,
        })
    }

    pub(in crate::owner) fn reset(&mut self) {
        self.active = false;
        self.assembly = None;
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn assembly_free_move_action_from_gui(
        &mut self,
        action: GuiAssemblyFreeMoveAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyFreeMoveAction::Start => self.start_assembly_free_move(None),
            GuiAssemblyFreeMoveAction::StartForOccurrence(path) => {
                self.start_assembly_free_move(Some(path))
            }
            GuiAssemblyFreeMoveAction::End => Ok(self.end_assembly_free_move()),
        }
    }

    fn start_assembly_free_move(
        &mut self,
        occurrence: Option<GuiOccurrencePath>,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let document_type = self
            .files
            .document_type(document)
            .map_err(|cause| cause.to_string())?;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        if document_type != DOCUMENT_ASSEMBLY || session.in_transaction() {
            return Ok(false);
        }
        let grounded = occurrence
            .as_deref()
            .is_some_and(|path| self.occurrence_is_grounded(path));
        self.create_features.assembly_free_move.active = true;
        self.create_features.assembly_free_move.assembly = Some(document);
        let message = free_move_status_message(grounded);
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: message.into(),
        });
        Ok(true)
    }

    fn occurrence_is_grounded(&self, path: &[(u64, u64, usize)]) -> bool {
        let Some(&(owner, _, index)) = path.last() else {
            return false;
        };
        let Ok(session) = self.files.workspace().session(owner) else {
            return false;
        };
        session
            .snapshot()
            .assembly
            .as_ref()
            .and_then(|rows| rows.get(index))
            .is_some_and(|row| row.grounded)
    }

    fn end_assembly_free_move(&mut self) -> bool {
        if !self.create_features.assembly_free_move.active {
            return false;
        }
        self.create_features.assembly_free_move.reset();
        self.command_notice = Some(DesktopCommandNotice::Ready);
        true
    }

    pub(in crate::owner) fn process_assembly_free_move_inputs(
        &mut self,
        inputs: &[ViewportEvent],
    ) -> bool {
        if !self.create_features.assembly_free_move.active {
            if inputs.iter().any(is_escape_press) {
                return self.clear_assembly_simplify_status_on_escape();
            }
            return false;
        }
        if self.files.workspace().active_document()
            != self.create_features.assembly_free_move.assembly
        {
            self.create_features.assembly_free_move.reset();
            return true;
        }
        if inputs.iter().any(is_escape_press) {
            return self.end_assembly_free_move();
        }
        false
    }
}

fn free_move_status_message(grounded: bool) -> &'static str {
    if grounded {
        FREE_MOVE_GROUNDED_NOTICE
    } else {
        FREE_MOVE_PROMPT
    }
}

fn is_escape_press(event: &ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Escape,
            pressed: true,
            ..
        }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
            command: Some(ViewportKey::Cancel),
            pressed: true,
            ..
        })
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_viewport::ViewportModifiers;

    #[test]
    fn session_exposes_state_only_for_matching_active_document() {
        let mut session = AssemblyFreeMoveSession::default();
        assert_eq!(session.to_gui(Some(1)), None);

        session.active = true;
        session.assembly = Some(1);
        assert_eq!(
            session.to_gui(Some(1)),
            Some(GuiAssemblyFreeMoveState { assembly: 1 })
        );
        assert_eq!(session.to_gui(Some(2)), None);

        session.reset();
        assert_eq!(session.to_gui(Some(1)), None);
    }

    #[test]
    fn grounded_status_message_reports_ground_component_rejection() {
        assert_eq!(free_move_status_message(false), FREE_MOVE_PROMPT);
        assert_eq!(free_move_status_message(true), FREE_MOVE_GROUNDED_NOTICE);
    }

    #[test]
    fn escape_press_matches_key_and_physical_key_variants() {
        assert!(is_escape_press(&ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        })));
        assert!(is_escape_press(&ViewportEvent::Input(
            ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                layout_key: ViewportPhysicalKey::Escape,
                command: Some(ViewportKey::Cancel),
                pressed: true,
                modifiers: ViewportModifiers::default(),
            }
        )));
        assert!(!is_escape_press(&ViewportEvent::Input(
            ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                layout_key: ViewportPhysicalKey::Escape,
                command: Some(ViewportKey::Cancel),
                pressed: false,
                modifiers: ViewportModifiers::default(),
            }
        )));
    }
}
