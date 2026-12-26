// SPDX-License-Identifier: GPL-2.0-only
//! The document windows, the Home page, and the pictures of the windows.

use super::in_front;
use crate::{
    GuiCommandState, GuiShellAction as Action, application::document_tabs::windows::tab_rows,
};

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        Action::CaptureWindowPreview | Action::Exit | Action::ShowHome => true,
        Action::CaptureIsometricPreview { document } => in_front(state, *document),
        Action::ActivateWindow(_) | Action::CloseDocumentWindow(_) | Action::NewDocumentWindow => {
            !state.transaction_open
        }
        Action::ArrangeWindows(_) => tab_rows(state).len() > 1,
        _ => return None,
    })
}
