// SPDX-License-Identifier: GPL-2.0-only
//! The pictures of the model that the Save As window asks for (#4422).

use crate::runtime::DesktopRuntime;
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::DocumentFiles;

/// Which view of the active document the Save As window asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::runtime) enum ModelPicture {
    /// The view that the window shows now.
    Current,
    Isometric {
        document: u64,
    },
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Keep a picture request for the native window, which has the renderer; `None` for each other
    /// action.
    pub(in crate::runtime) fn picture_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let request = match action {
            GuiShellAction::CaptureWindowPreview => ModelPicture::Current,
            GuiShellAction::CaptureIsometricPreview { document } => ModelPicture::Isometric {
                document: *document,
            },
            _ => return None,
        };
        if !self.frame.takes_pictures {
            return Some(Err(
                "picture of the model: expected a window with a renderer, got none".into(),
            ));
        }
        self.frame.picture_requests.push(request);
        Some(Ok(()))
    }
}
