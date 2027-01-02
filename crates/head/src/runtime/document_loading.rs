// SPDX-License-Identifier: GPL-2.0-only
//! The files that the user opens in the window. The read of a large file stops the window, thus
//! the window first shows the name of the file, and the read starts after that picture (#4439).

use super::DesktopRuntime;
use oblikovati_api::wire::OpenDocumentArgs;
use oblikovati_gui::{GuiDocumentLoadingState, GuiFrameOutput};
use oblikovati_workspace::DocumentFiles;
use std::{collections::VecDeque, path::Path};

/// A new window of the GUI measures itself in its first frame and is visible in the second one.
const FRAMES_BEFORE_READ: u8 = 2;

/// The files that wait, and the number of frames that showed the first one.
#[derive(Default)]
pub(super) struct WaitingFiles {
    requests: VecDeque<OpenDocumentArgs>,
    shown: u8,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn show_and_open(&mut self, request: OpenDocumentArgs) {
        self.frame.waiting_files.requests.push_back(request);
    }

    /// Read the first file when the window showed its name.
    pub(super) fn open_shown_file(&mut self) {
        let waiting = &mut self.frame.waiting_files;
        if waiting.shown < FRAMES_BEFORE_READ {
            return;
        }
        waiting.shown = 0;
        if let Some(request) = waiting.requests.pop_front() {
            self.open_document_shell_action(&request);
        }
    }

    /// Keep the recent files, and show the warnings about the files that opened after the last
    /// frame. The first warning is in the status bar; the Error Log has all of them.
    pub(super) fn follow_open_files(&mut self) {
        self.note_open_files();
        let warnings = self.workspace.take_file_warnings();
        let Some(first) = warnings.first() else {
            return;
        };
        self.status_message = match warnings.len() {
            1 => first.clone(),
            all => format!("{first} The Error Log has all {all} warnings."),
        };
    }

    pub(super) fn loading_file(&self) -> Option<GuiDocumentLoadingState> {
        let request = self.frame.waiting_files.requests.front()?;
        let path = Path::new(&request.full_document_name);
        let name = path.file_name().unwrap_or(path.as_os_str());
        Some(GuiDocumentLoadingState {
            filename: name.to_string_lossy().into_owned(),
        })
    }

    /// Count the frame that showed the file, and ask for the next frame. `shown` is false when
    /// the user opened the file in this frame.
    pub(super) fn count_loading_frame(&mut self, shown: bool, output: &mut GuiFrameOutput) {
        let waiting = &mut self.frame.waiting_files;
        waiting.shown += u8::from(shown);
        output.activity.pending_layout |= !waiting.requests.is_empty();
    }
}
