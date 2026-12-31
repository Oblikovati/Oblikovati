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
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_workspace::{DocumentFiles, WorkspaceHost};

/// The document and the saved identity of the open sketch. The position of the sketch can change
/// while it is open, thus only an API call uses the position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EditedSketch {
    pub(super) document: DocumentId,
    pub(super) sketch: DocumentSketchId,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open `sketch` of the active document, as an add-in does with `sketch.edit`.
    pub(super) fn edit_sketch(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        self.require_active(document)?;
        self.sketch_edit_call(METHOD_SKETCH_EDIT, sketch)?;
        self.face_opened_sketch();
        Ok(())
    }

    /// Go from the panel of a feature to the sketch of this feature. The panel closes, and its
    /// changes that have no OK are lost, as with Cancel.
    pub(super) fn edit_source_sketch(&mut self, sketch: DocumentSketchId) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        let document = self.workspace.active_document_id();
        let document = document.map(|id| id.raw()).unwrap_or_default();
        if let Err(cause) = self.edit_sketch(document, sketch) {
            self.status_message = cause;
        }
    }

    /// Tell the host that the edit ended. A document that closed has no sketch to leave.
    pub(super) fn leave_edited_sketch(&mut self) -> Result<(), String> {
        self.finish_sketch_block();
        self.frame.images = Default::default();
        self.frame.sketch_import = Default::default();
        let Some(edited) = self.frame.edited_sketch.take() else {
            return Ok(());
        };
        if self.workspace.active_document_id() != Some(edited.document) {
            return Ok(());
        }
        self.sketch_edit_call(METHOD_SKETCH_EXIT_EDIT, edited.sketch)
    }

    /// The camera stays as the window has it.
    pub(super) fn resume_sketch_edit(&mut self, sketch: EditedSketch) -> Result<(), String> {
        self.sketch_edit_call(METHOD_SKETCH_EDIT, sketch.sketch)
    }

    fn sketch_edit_call(&mut self, method: &str, sketch: DocumentSketchId) -> Result<(), String> {
        let sketch_index = self.sketch_index(sketch)?;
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
            METHOD_SKETCH_EDIT => self.apply_sketch_edit_reply(reply),
            METHOD_SKETCH_EXIT_EDIT => self.frame.edited_sketch = None,
            METHOD_FEATURES_ADD => self.clear_active_sketch_for_part_feature(),
            _ => self.forget_closed_sketch(),
        }
        self.follow_sketch_environment();
    }

    fn apply_sketch_edit_reply(&mut self, reply: &[u8]) {
        let opened = serde_json::from_slice::<EditSketchResult>(reply);
        let before = self.frame.edited_sketch;
        self.note_edited_sketch(opened.ok().map(|opened| opened.sketch_index));
        // The text of an earlier save must not stay; the sketch waits for a command now.
        if self.frame.edited_sketch != before {
            self.status_message = "Ready".into();
        }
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
        self.end_slice_after_sketch();
    }

    fn end_slice_after_sketch(&mut self) {
        if self.frame.in_sketch {
            return;
        }
        if let Err(cause) = self.end_slice_graphics() {
            self.status_message = cause;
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
            .zip(index.and_then(|index| self.workspace.sketch_at_wire_index(index)))
            .map(|(document, sketch)| EditedSketch {
                document,
                sketch: DocumentSketchId(sketch),
            });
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
    pub(super) fn active_sketch(&self) -> Option<DocumentSketchId> {
        let active = self.workspace.active_document_id()?;
        let edited = self.frame.edited_sketch?;
        (edited.document == active).then_some(edited.sketch)
    }

    /// The API index of the sketch that the user edits.
    pub(super) fn active_sketch_index(&self) -> Option<i64> {
        self.sketch_index(self.active_sketch()?).ok()
    }

    /// The API index of a 2D sketch of the active document.
    pub(super) fn sketch_index(&self, sketch: DocumentSketchId) -> Result<i64, String> {
        let index = self.workspace.sketch_wire_index(sketch.0);
        index.map_err(|cause| cause.to_string())
    }
}
