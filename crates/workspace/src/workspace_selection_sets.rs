// SPDX-License-Identifier: GPL-2.0-only
//! The bodies that a selection set picks (#4405).

use crate::{
    DocumentFiles, Workspace, WorkspaceError, host::sketch3d::hex_key,
    workspace_reference_layers::reference_body_keys, workspace_state::WorkspaceState,
};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::PartDocument;

/// The keys of the bodies in the set `name`.
fn members_of(part: &PartDocument, name: &str) -> Result<Vec<String>, DomainError> {
    let sets = part.selection_sets();
    let count = sets.len();
    let set = sets.into_iter().find(|set| set.name == name);
    let set = set.ok_or_else(|| DomainError::Validation {
        subject: format!("selection set {name:?}"),
        expected: format!("the name of one of the {count} sets"),
    })?;
    Ok(set.members.unwrap_or_default())
}

impl WorkspaceState {
    /// The items of the set `name`. A hidden body and a body on a reference layer stay out, because
    /// a click does not select them.
    pub(crate) fn selection_set_items(
        &mut self,
        id: DocumentId,
        name: &str,
    ) -> Result<Vec<String>, WorkspaceError> {
        let evaluated = self.evaluate_part(id)?;
        let part = self.require_part(id)?.document();
        let (members, locked) = (members_of(part, name)?, reference_body_keys(part));
        let is_free = |key: &String| !locked.contains(key) && part.body_shown_in_active_view(key);
        let keys = evaluated.live_body_keys()?;
        let keys = keys.iter().map(|key| hex_key(key)).enumerate();
        let picked = keys.filter(|(_, key)| members.contains(key) && is_free(key));
        Ok(picked.map(|(index, _)| format!("body/{index}")).collect())
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The items, such as `body/0`, that a selection set of the active part picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selection_set_items("hood").is_err(), "no part is open");
    /// ```
    pub fn selection_set_items(&mut self, name: &str) -> Result<Vec<String>, WorkspaceError> {
        let id = self.picked_part()?;
        self.state.selection_set_items(id, name)
    }
}
