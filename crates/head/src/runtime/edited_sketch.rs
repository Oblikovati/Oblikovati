// SPDX-License-Identifier: GPL-2.0-only
//! The 2D sketch that the user edits. All sketch tools work on this sketch (#4308).

use super::DesktopRuntime;
use oblikovati_api::{
    client::Caller,
    types::{BASE_ENVIRONMENT, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT},
    wire::{
        CreateSketchResult, EditSketchResult, METHOD_FEATURES_ADD, METHOD_SKETCH_CREATE,
        METHOD_SKETCH_EDIT, METHOD_SKETCH_EXIT_EDIT, SketchArgs,
    },
};
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::{DocumentFiles, WorkspaceHost};

/// The document and the saved identity of the open sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EditedSketch {
    pub(super) document: DocumentId,
    pub(super) index: i64,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open `sketch` of the active document, as an add-in does with `sketch.edit`.
    pub(super) fn edit_sketch(&mut self, document: u64, sketch: i64) -> Result<(), String> {
        self.require_active(document)?;
        self.sketch_edit_call(METHOD_SKETCH_EDIT, sketch)?;
        self.face_opened_sketch();
        self.status_message = "Editing sketch".into();
        Ok(())
    }

    /// Tell the host that the edit ended. A document that closed has no sketch to leave.
    pub(super) fn leave_edited_sketch(&mut self) -> Result<(), String> {
        let Some(edited) = self.frame.edited_sketch.take() else {
            return Ok(());
        };
        if self.workspace.active_document_id() != Some(edited.document) {
            return Ok(());
        }
        self.sketch_edit_call(METHOD_SKETCH_EXIT_EDIT, edited.index)
    }

    /// The camera stays as the window has it.
    pub(super) fn resume_sketch_edit(&mut self, sketch: EditedSketch) -> Result<(), String> {
        self.sketch_edit_call(METHOD_SKETCH_EDIT, sketch.index)
    }

    fn sketch_edit_call(&mut self, method: &str, sketch_index: i64) -> Result<(), String> {
        let request = serde_json::to_vec(&SketchArgs { sketch_index })
            .map_err(|cause| format!("{method} {sketch_index}: expected JSON: {cause}"))?;
        let mut no_capture = || Err(format!("{method}: a sketch edit takes no picture"));
        self.dispatch_wire(method, &request, &mut no_capture)
            .map(|_| ())
            .map_err(|cause| cause.0)
    }

    /// Follow the API calls that open, leave, or use a sketch.
    pub(super) fn follow_sketch_edit(&mut self, method: &str, reply: &[u8]) {
        if let Err(cause) = self.follow_front_window() {
            self.status_message = cause;
        }
        match method {
            METHOD_SKETCH_CREATE => {
                let created = serde_json::from_slice::<CreateSketchResult>(reply);
                self.open_created_sketch(created.ok().map(|created| created.sketch_index));
            }
            METHOD_SKETCH_EDIT => {
                let opened = serde_json::from_slice::<EditSketchResult>(reply);
                self.note_edited_sketch(opened.ok().map(|opened| opened.sketch_index));
            }
            METHOD_SKETCH_EXIT_EDIT => self.frame.edited_sketch = None,
            METHOD_FEATURES_ADD => self.clear_active_sketch_for_part_feature(),
            _ => self.forget_closed_sketch(),
        }
        self.follow_sketch_environment();
    }

    /// The sketch commands and their shortcuts are only for the time that a sketch is open.
    ///
    /// Only a change of the edited sketch sets the environment, so an environment that an
    /// add-in activates stays.
    pub(super) fn follow_sketch_environment(&mut self) {
        let active = self.workspace.active_document_id();
        let edited = self.frame.edited_sketch;
        self.frame.in_sketch = edited.is_some_and(|edited| Some(edited.document) == active);
        let environment = if self.frame.in_sketch {
            SKETCH_ENVIRONMENT
        } else if self.edited_spatial_sketch().is_some() {
            SKETCH3_D_ENVIRONMENT
        } else {
            BASE_ENVIRONMENT
        };
        let known = &mut self.frame.sketch_environment;
        if std::mem::replace(known, environment) != environment {
            self.workspace.set_active_environment(environment);
        }
    }

    /// The window opens a new sketch. The host must know it too, because the tools ask the host.
    fn open_created_sketch(&mut self, index: Option<i64>) {
        self.note_edited_sketch(index);
        let Some(sketch_index) = index else { return };
        let request = SketchArgs { sketch_index };
        let host = WorkspaceHost::new(&mut self.workspace, &mut self.guids, &self.version);
        let opened = serde_json::to_vec(&request)
            .map_err(|cause| cause.to_string())
            .and_then(|body| {
                host.call(METHOD_SKETCH_EDIT, &body)
                    .map_err(|cause| cause.0)
            });
        if let Err(cause) = opened {
            self.frame.edited_sketch = None;
            self.status_message = cause;
        }
    }

    fn note_edited_sketch(&mut self, index: Option<i64>) {
        self.clear_sketch_operation_prompts();
        let document = self.workspace.active_document_id();
        let opened = document
            .zip(index)
            .map(|(document, index)| EditedSketch { document, index });
        // The selected row of the browser must not color all curves of the sketch that it opens.
        if std::mem::replace(&mut self.frame.edited_sketch, opened) != opened {
            self.clear_model_items();
        }
    }

    pub(super) fn forget_closed_sketch(&mut self) {
        let documents = self.workspace.documents();
        self.frame.edited_sketch = self
            .frame
            .edited_sketch
            .filter(|edited| documents.contains_key(&edited.document));
    }

    /// The sketch that the user edits in the active document.
    pub(super) fn active_sketch_index(&self) -> Option<i64> {
        let active = self.workspace.active_document_id()?;
        let edited = self.frame.edited_sketch?;
        (edited.document == active).then_some(edited.index)
    }
}
