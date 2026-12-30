// SPDX-License-Identifier: GPL-2.0-only
//! Edit a component in its assembly, and return to the assembly (#4438).
//!
//! The edited component is the document in front, thus each command of a part or of an assembly
//! works on it. A document that comes to the front in a different way, for example by a click on
//! its tab, is open by itself: the edit in place waits until its component is in front again.

use crate::{
    in_place_session::{
        HistoryPlace, InPlaceLevel, InPlaceReturnTarget, InPlaceSession, InPlaceStep, document_of,
    },
    session::OpenDocument,
    types::WorkspaceError,
    workspace::Workspace,
    workspace_state::WorkspaceState,
};
use oblikovati_assembly::AssemblyOccurrenceRecipe;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Edit the component at `path` in place. The path has the occurrence identity at each level,
    /// from the assembly in front to the component.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).edit_in_place(&[1]).is_err());
    /// ```
    pub fn edit_in_place(&mut self, path: &[u64]) -> Result<(), WorkspaceError> {
        self.state.edit_in_place(path)
    }

    /// Go from the component that is edited in place to its assembly.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).return_to_parent().is_err());
    /// ```
    pub fn return_to_parent(&mut self) -> Result<(), WorkspaceError> {
        self.state.return_in_place(InPlaceReturnTarget::Parent)
    }

    /// Go from the component that is edited in place to the assembly where the edit started.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).return_to_top().is_err());
    /// ```
    pub fn return_to_top(&mut self) -> Result<(), WorkspaceError> {
        self.state.return_in_place(InPlaceReturnTarget::Top)
    }

    /// Whether a return to the parent and a return to the top have work to do now.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert_eq!(oblikovati_workspace::Workspace::new(files).in_place_returns(), [false, false]);
    /// ```
    pub fn in_place_returns(&self) -> [bool; 2] {
        let depth = self.in_place_depth();
        let targets = [InPlaceReturnTarget::Parent, InPlaceReturnTarget::Top];
        targets.map(|target| target.available_at(depth))
    }

    /// The number of levels from the top assembly to the component in front; 0 when the document in
    /// front is not edited in place.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert_eq!(oblikovati_workspace::Workspace::new(files).in_place_depth(), 0);
    /// ```
    pub fn in_place_depth(&self) -> usize {
        let session = self.state.awake_in_place();
        session.map_or(0, |session| session.levels.len())
    }

    /// Each assembly around the component that is edited in place: its name, the names of its
    /// components, and the position of the edited one.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).in_place_assemblies().is_empty());
    /// ```
    pub fn in_place_assemblies(&self) -> Vec<(String, Vec<String>, usize)> {
        let session = self.state.awake_in_place();
        let levels = session.map_or(&[][..], |session| &session.levels);
        let rows = levels.iter().filter_map(|level| {
            let owner = self.state.document(level.owner)?;
            let placed = owner.as_assembly()?.document().occurrences();
            let mut ids = placed.iter().map(|row| row.session_id);
            let edited = ids.position(|id| id == level.occurrence)?;
            let names = placed.iter().map(|row| row.name.clone()).collect();
            Some((owner.display_name().to_owned(), names, edited))
        });
        rows.collect()
    }

    /// Undo the last change of the document in front, or the last step between levels.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).undo_step().is_err());
    /// ```
    pub fn undo_step(&mut self) -> Result<(), WorkspaceError> {
        self.state.undo_step()
    }

    /// Do the last undone change or step between levels again.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).redo_step().is_err());
    /// ```
    pub fn redo_step(&mut self) -> Result<(), WorkspaceError> {
        self.state.redo_step()
    }

    /// The number of the last change of the document in front, and the number that the next new
    /// change gets. Undo makes the first one smaller, and only a new change makes the second one
    /// larger.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert_eq!(oblikovati_workspace::Workspace::new(files).history_place(), None);
    /// ```
    pub fn history_place(&self) -> Option<(Option<u64>, u64)> {
        let document = self.active_document()?;
        let last = document.undo_labels().last().map(|label| label.id);
        Some((last, document.next_change()))
    }

    /// The steps between levels that Undo and Redo would do now; `None` when a change of the
    /// document in front is next.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert_eq!(oblikovati_workspace::Workspace::new(files).in_place_steps(), [None, None]);
    /// ```
    pub fn in_place_steps(&self) -> [Option<String>; 2] {
        let steps = [self.state.next_level_undo(), self.state.next_level_redo()];
        steps.map(|step| step.map(|step| step.label.clone()))
    }
}

impl WorkspaceState {
    /// The edit in place, while its document is in front.
    pub(crate) fn awake_in_place(&self) -> Option<&InPlaceSession> {
        let front = self.active_document_id();
        let session = self.aux.in_place.as_ref();
        session.filter(|session| Some(session.edited()) == front)
    }

    /// A closed document ends the edit in place that goes through it.
    pub(crate) fn forget_in_place(&mut self, closed: DocumentId) {
        if self
            .aux
            .in_place
            .as_ref()
            .is_some_and(|it| it.mentions(closed))
        {
            self.restore_own_camera();
            self.aux.in_place = None;
        }
    }

    pub(crate) fn edit_in_place(&mut self, path: &[u64]) -> Result<(), WorkspaceError> {
        let front = self.settled_front("edit in place")?;
        let mut levels = self
            .awake_in_place()
            .map_or_else(Vec::new, |it| it.levels.clone());
        levels.extend(self.levels_below(front, path)?);
        let edited = levels.last().map(|level| level.name.clone());
        if self.awake_in_place().is_none() {
            self.restore_own_camera();
            self.aux.in_place = Some(InPlaceSession::new(front));
        }
        self.take_step(
            format!("Edit In-Place: {}", edited.unwrap_or_default()),
            levels,
        )
    }

    pub(crate) fn return_in_place(
        &mut self,
        target: InPlaceReturnTarget,
    ) -> Result<(), WorkspaceError> {
        let label = target.label();
        let _front = self.settled_front(label)?;
        let session = self.awake_in_place();
        let depth = session.map_or(0, |session| session.levels.len());
        let Some(session) = session.filter(|_| target.available_at(depth)) else {
            return Err(WorkspaceError::Invalid(format!(
                "{label}: expected a component that is edited in place below its assembly, got level {depth}"
            )));
        };
        let levels = session.levels_after(target);
        self.take_step(label.to_owned(), levels)
    }

    pub(crate) fn undo_step(&mut self) -> Result<(), WorkspaceError> {
        let Some(levels) = self.next_level_undo().map(|step| step.before.clone()) else {
            let front = self.front("undo")?.id();
            return self.undo(front).map(drop);
        };
        let _front = self.settled_front("undo")?;
        self.show_levels(levels)?;
        let next_change = self.next_change();
        if let Some(session) = self.aux.in_place.as_mut() {
            session.step_undone(next_change);
        }
        Ok(())
    }

    pub(crate) fn redo_step(&mut self) -> Result<(), WorkspaceError> {
        let Some(levels) = self.next_level_redo().map(|step| step.after.clone()) else {
            let front = self.front("redo")?.id();
            return self.redo(front).map(drop);
        };
        let _front = self.settled_front("redo")?;
        self.show_levels(levels)?;
        if let Some(session) = self.aux.in_place.as_mut() {
            session.step_done_again();
        }
        Ok(())
    }

    pub(crate) fn next_level_undo(&self) -> Option<&InPlaceStep> {
        self.awake_in_place()?.next_undo(self.history_place()?)
    }

    pub(crate) fn next_level_redo(&self) -> Option<&InPlaceStep> {
        let session = self.awake_in_place()?;
        session.next_redo(self.history_place()?, self.next_change())
    }

    fn history_place(&self) -> Option<HistoryPlace> {
        let document = self.active_document()?;
        Some(HistoryPlace {
            document: document.id(),
            last_change: document.undo_labels().last().map(|label| label.id),
        })
    }

    fn next_change(&self) -> u64 {
        let document = self.active_document();
        document.map_or(0, OpenDocument::next_change)
    }

    fn front(&self, request: &str) -> Result<&OpenDocument, WorkspaceError> {
        self.active_document().ok_or_else(|| {
            WorkspaceError::NotFound(format!("{request}: expected an active document, got none"))
        })
    }

    /// The document in front, with no open transaction: a step between levels would leave it open.
    fn settled_front(&self, request: &str) -> Result<DocumentId, WorkspaceError> {
        let front = self.front(request)?;
        match front.open_transaction_name() {
            Some(open) => Err(WorkspaceError::Invalid(format!(
                "{request}: expected no open transaction, got {open:?}"
            ))),
            None => Ok(front.id()),
        }
    }

    fn take_step(&mut self, label: String, after: Vec<InPlaceLevel>) -> Result<(), WorkspaceError> {
        let session = self.aux.in_place.as_ref();
        let before = session.map_or_else(Vec::new, |session| session.levels.clone());
        let left = self.history_place();
        self.show_levels(after.clone())?;
        let entered = self.history_place();
        let step = left.zip(entered).map(|(left, entered)| InPlaceStep {
            label,
            before,
            after,
            left,
            entered,
        });
        if let Some((session, step)) = self.aux.in_place.as_mut().zip(step) {
            session.record(step);
        }
        Ok(())
    }

    /// Bring the document of `levels` to the front, seen from the place of the camera now.
    fn show_levels(&mut self, levels: Vec<InPlaceLevel>) -> Result<(), WorkspaceError> {
        let Some(session) = self.aux.in_place.as_ref() else {
            return Ok(());
        };
        let next = document_of(session.top, &levels);
        let camera = self.camera_in_frame_of(&session.levels, &levels)?;
        self.clear_selection();
        self.set_active_document(next)?;
        self.restore_own_camera();
        self.show_in_place_camera(next, levels.is_empty(), camera);
        if let Some(session) = self.aux.in_place.as_mut() {
            session.levels = levels;
        }
        Ok(())
    }

    fn levels_below(
        &self,
        assembly: DocumentId,
        path: &[u64],
    ) -> Result<Vec<InPlaceLevel>, WorkspaceError> {
        if path.is_empty() {
            return Err(WorkspaceError::Invalid(
                "edit in place: expected a component of the assembly, got an empty path".into(),
            ));
        }
        let mut owner = assembly;
        let mut levels = Vec::with_capacity(path.len());
        for &occurrence in path {
            let level = self.level(owner, occurrence)?;
            owner = level.component;
            levels.push(level);
        }
        Ok(levels)
    }

    fn level(&self, owner: DocumentId, occurrence: u64) -> Result<InPlaceLevel, WorkspaceError> {
        let placed = self.placed_component(owner, occurrence)?;
        let component = self.dependencies.source_of(owner, &placed.component);
        let kind = component
            .and_then(|id| self.document(id))
            .map(OpenDocument::kind);
        let editable = matches!(kind, Some(DocumentKind::Part | DocumentKind::Assembly));
        match component.filter(|_| editable) {
            Some(component) => Ok(InPlaceLevel {
                owner,
                occurrence,
                name: placed.name.clone(),
                component,
            }),
            None => Err(WorkspaceError::Invalid(format!(
                "edit in place: component {:?} of {:?}: expected a loaded part or assembly",
                placed.name, placed.component
            ))),
        }
    }

    /// A component that is in the assembly with a body: not suppressed, and not virtual.
    pub(crate) fn placed_component(
        &self,
        owner: DocumentId,
        occurrence: u64,
    ) -> Result<&AssemblyOccurrenceRecipe, WorkspaceError> {
        let found = self.find_placed_component(owner, occurrence)?;
        let refused = match (found.suppressed, found.virtual_) {
            (true, _) => "a component that is not suppressed",
            (_, true) => "a component with a document, not a virtual one",
            _ => return Ok(found),
        };
        Err(WorkspaceError::Invalid(format!(
            "edit in place: component {:?}: expected {refused}",
            found.name
        )))
    }

    fn find_placed_component(
        &self,
        owner: DocumentId,
        occurrence: u64,
    ) -> Result<&AssemblyOccurrenceRecipe, WorkspaceError> {
        let placed = self.require_assembly(owner)?.document().occurrences();
        placed
            .iter()
            .find(|row| row.session_id == occurrence)
            .ok_or_else(|| {
                WorkspaceError::NotFound(format!(
                    "component {occurrence}: expected a component of assembly {}",
                    owner.raw()
                ))
            })
    }
}
