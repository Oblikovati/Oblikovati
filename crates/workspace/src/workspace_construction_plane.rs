// SPDX-License-Identifier: GPL-2.0-only
//! The plane whose axes the typed coordinates and the grid use (#4405). The part keeps the plane,
//! and the session keeps the change to the axes of the part.

use crate::{DocumentFiles, Workspace, WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_api::wire::ConstructionPlaneState;
use oblikovati_foundation::DocumentId;

fn world_axes() -> ConstructionPlaneState {
    ConstructionPlaneState {
        x_axis: [1.0, 0.0, 0.0],
        y_axis: [0.0, 1.0, 0.0],
        ..Default::default()
    }
}

impl WorkspaceState {
    /// The saved plane with its present axes. A deleted plane has no axes, thus the part then uses
    /// its own axes until an undo gives the plane again.
    fn saved_plane(
        &mut self,
        id: DocumentId,
    ) -> Result<Option<ConstructionPlaneState>, WorkspaceError> {
        let evaluated = self.evaluate_part(id)?;
        let part = self.require_part(id)?.document();
        let plane = part.construction_plane();
        Ok(plane.and_then(|plane| evaluated.work_plane_state(part, plane).ok()))
    }

    /// The plane that the typed coordinates of the part use now.
    pub(crate) fn active_construction_plane(
        &mut self,
        id: DocumentId,
    ) -> Result<ConstructionPlaneState, WorkspaceError> {
        let saved = self.saved_plane(id)?;
        let is_world = self.aux.world_axes.contains(&id);
        Ok(saved.filter(|_| !is_world).unwrap_or_else(world_axes))
    }

    /// Use the plane `reference`, or the axes of the part for an empty text, as the undo step
    /// `label`. An item that is no work plane is refused.
    pub(crate) fn use_construction_plane(
        &mut self,
        (id, label): (DocumentId, &str),
        reference: &str,
    ) -> Result<(), WorkspaceError> {
        let plane = (!reference.is_empty()).then_some(reference);
        if let Some(plane) = plane {
            let evaluated = self.evaluate_part(id)?;
            evaluated.work_plane_state(self.require_part(id)?.document(), plane)?;
        }
        // The same plane again only ends the use of the world axes, and that is no undo step.
        if self.require_part(id)?.document().construction_plane() != plane {
            self.edit_part(id, label, |part| {
                part.set_construction_plane(plane);
                Ok(())
            })?;
        }
        self.aux.world_axes.remove(&id);
        Ok(())
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The saved construction plane of the active part with its name and its present axes; nothing
    /// for a part that uses its own axes, and nothing when the plane is a deleted one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.saved_construction_plane().is_err(), "no part is open");
    /// ```
    pub fn saved_construction_plane(
        &mut self,
    ) -> Result<Option<ConstructionPlaneState>, WorkspaceError> {
        let id = self.picked_part()?;
        self.state.saved_plane(id)
    }

    /// Make the work plane `reference` the construction plane of the active part as the undo step
    /// `label`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.activate_construction_plane("Set Plane", "plane/4").is_err());
    /// ```
    pub fn activate_construction_plane(
        &mut self,
        label: &str,
        reference: &str,
    ) -> Result<(), WorkspaceError> {
        let id = self.picked_part()?;
        self.state.use_construction_plane((id, label), reference)
    }

    /// Whether the user went back to the axes of the part while it keeps its construction plane.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.uses_world_axes(oblikovati_foundation::DocumentId::new(1).unwrap()));
    /// ```
    pub fn uses_world_axes(&self, document: DocumentId) -> bool {
        self.state.aux.world_axes.contains(&document)
    }

    /// Go to the axes of the part, or back to its construction plane. This is no change of the
    /// document, thus Undo does not see it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let part = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// ws.set_world_axes(part, true);
    /// assert!(ws.uses_world_axes(part));
    /// ```
    pub fn set_world_axes(&mut self, document: DocumentId, is_world: bool) {
        match is_world {
            true => self.state.aux.world_axes.insert(document),
            false => self.state.aux.world_axes.remove(&document),
        };
    }
}
