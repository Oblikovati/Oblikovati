// SPDX-License-Identifier: GPL-2.0-only
//! Documents, their files, and their properties.

use super::{in_front, takes_edits};
use crate::{GuiCommandState, GuiShellAction as Action};

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let idle = !state.transaction_open;
    Some(match action {
        Action::OpenTeamWebInBrowser(_)
        | Action::Recent(_)
        | Action::InspectFile(_)
        | Action::KeepDocumentPicture { .. }
        | Action::NewPart => true,
        Action::OpenDocument(_) | Action::OpenDeferredDrawing(_) | Action::CreateDocument(_) => {
            idle
        }
        Action::OpenIProperties => state.document.is_some(),
        Action::Save => !state.active_express(),
        Action::LayoutComponent(_) => state.layout_component.is_some(),
        _ => return of_project(action, idle).or_else(|| of_document(action, state)),
    })
}

fn of_project(action: &Action, idle: bool) -> Option<bool> {
    Some(match action {
        // The New window asks for this, and no control shows it.
        Action::ReadProjectTemplates => false,
        Action::CreateProjectTemplate(_) | Action::ChooseLayoutComponent(_) => idle,
        Action::OpenProject(_) => idle,
        Action::CreateProject(_) | Action::SaveProject(_) => idle,
        _ => return None,
    })
}

/// The actions that name their document.
fn of_document(action: &Action, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        Action::OpenDocumentFolder(document) => has_folder(state, *document),
        Action::ActivateDocument(request) => {
            let mut rows = state.documents.iter();
            !state.transaction_open && rows.any(|row| row.id == request.id && row.visible)
        }
        Action::CloseDocument(request) => {
            let is_open = state.documents.iter().any(|row| row.id == request.id);
            (in_front(state, request.id) || is_open) && !state.transaction_open
        }
        Action::LoadFullDocument(id) => takes_edits(state, *id) && state.active_express(),
        Action::SaveDocumentAs(request) => {
            takes_edits(state, request.document) && !state.active_express()
        }
        Action::SetDocumentProperty(request) => takes_edits(state, request.document),
        _ => return None,
    })
}

fn has_folder(state: &GuiCommandState, document: u64) -> bool {
    let stored = state.document_storage.get(&document);
    let path = stored.and_then(|storage| storage.path.as_deref());
    path.is_some_and(|path| std::path::Path::new(path).is_absolute())
}
