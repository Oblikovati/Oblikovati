// SPDX-License-Identifier: GPL-2.0-only
//! Immediate Update of the Parameters window: without it, a changed parameter waits until the user
//! updates the part, and the part keeps its last result (#4430).

use crate::{
    DocumentFiles, OpenDocument, Workspace, WorkspaceError, workspace_state::WorkspaceState,
};
use oblikovati_foundation::DocumentId;
use oblikovati_part::EvaluatedPart;
use oblikovati_part::PartDocument;
use std::sync::Arc;

impl<F: DocumentFiles> Workspace<F> {
    /// True when a changed parameter changes the model at once.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).updates_immediately());
    /// ```
    pub fn updates_immediately(&self) -> bool {
        !self.state.session_scalars.defers_updates
    }

    /// Select if a changed parameter changes the model at once. When this comes on again, the
    /// waiting changes go into the models.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// workspace.set_immediate_update(false);
    /// assert!(!workspace.updates_immediately());
    /// ```
    pub fn set_immediate_update(&mut self, is_immediate: bool) {
        self.state.session_scalars.defers_updates = !is_immediate;
        if is_immediate {
            let waiting = self.state.documents.keys().copied().collect::<Vec<_>>();
            waiting
                .into_iter()
                .for_each(|id| self.state.resume_update(id));
        }
    }

    /// True when the part has a changed parameter that its result does not show.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!workspace.waits_for_update(oblikovati_foundation::DocumentId::new(1).unwrap()));
    /// ```
    pub fn waits_for_update(&self, id: DocumentId) -> bool {
        self.state.waits_for_update(id)
    }
}

impl WorkspaceState {
    pub(crate) fn waits_for_update(&self, id: DocumentId) -> bool {
        let part = self.documents.get(&id).and_then(OpenDocument::as_part);
        part.is_some_and(|session| session.waits_for_update())
    }

    /// Keep the result of the part until the user updates it. A part without a result has nothing
    /// to keep.
    pub(crate) fn defer_parameter_update(
        &mut self,
        id: DocumentId,
        shown: Option<Box<PartDocument>>,
    ) {
        if let (Some(OpenDocument::Part(session)), Some(shown)) =
            (self.documents.get_mut(&id), shown)
        {
            session.defer_update(shown);
        }
    }

    /// The part as its result shows it, for an edit that must wait. A body request reads it.
    pub(crate) fn part_before_deferral(&self, id: DocumentId) -> Option<Box<PartDocument>> {
        let keeps_result = self.dependencies.part_snapshot(id).is_some();
        if !self.session_scalars.defers_updates || !keeps_result {
            return None;
        }
        let session = self.documents.get(&id)?.as_part()?;
        Some(Box::new(session.shown_document().clone()))
    }

    pub(crate) fn resume_update(&mut self, id: DocumentId) {
        if let Some(OpenDocument::Part(session)) = self.documents.get_mut(&id) {
            session.resume_update();
        }
    }

    /// The next evaluation reads the waiting change; a rebuild makes each feature again.
    pub(crate) fn renew_result(&mut self, id: DocumentId, rebuild: bool) {
        self.resume_update(id);
        if rebuild {
            self.forget_part_evaluation(id);
        }
    }

    /// A sketch on a body needs the evaluated part before a reader or an edit of the document.
    /// A valid result stays in use, thus this costs nothing after the first call.
    pub(crate) fn locate_body_sketches(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        if self.require_part(id)?.document().has_sketch_on_body() {
            self.evaluate_part(id)?;
        }
        Ok(())
    }

    /// The result that stays in use: the one of this content, or the one before a waiting change.
    pub(crate) fn kept_part_result(&self, id: DocumentId) -> Option<Arc<EvaluatedPart>> {
        let session = self.documents.get(&id)?.as_part()?;
        let is_kept = session.has_evaluated_content() || session.waits_for_update();
        let kept = self.dependencies.part_snapshot(id);
        kept.filter(|_| is_kept).map(Arc::clone)
    }
}
