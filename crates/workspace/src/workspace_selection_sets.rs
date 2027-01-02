// SPDX-License-Identifier: GPL-2.0-only
//! The bodies that a selection set picks (#4405).

use crate::{
    DocumentFiles, Workspace, WorkspaceError, workspace_reference_layers::reference_body_keys,
    workspace_state::WorkspaceState,
};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::{EvaluatedPart, PartDocument, PartFeatureSlice};

/// The largest number of names in a message.
const SHOWN_NAMES: usize = 3;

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

/// The items of a set such as `body/0`, and what stays out of them.
#[derive(Default)]
struct SetPicks {
    items: Vec<String>,
    /// The name of each other body with the reason.
    left_out: Vec<String>,
}

impl SetPicks {
    fn of(
        part: &PartDocument,
        evaluated: &EvaluatedPart,
        mut members: Vec<String>,
    ) -> Result<Self, DomainError> {
        let (locked, mut picks) = (reference_body_keys(part), Self::default());
        for body in PartFeatureSlice::body_rows(part, evaluated)? {
            let Some(at) = members.iter().position(|key| *key == body.key) else {
                continue;
            };
            members.remove(at);
            match reason_to_leave_out(part, &locked, &body.key) {
                Some(reason) => picks.left_out.push(format!("{} ({reason})", body.name)),
                None => picks.items.push(format!("body/{}", body.index)),
            }
        }
        let lost = members.iter().map(|key| format!("{key} (not in the part)"));
        picks.left_out.extend(lost);
        Ok(picks)
    }

    /// What the user must know when a body of the set is not picked.
    fn note(&self, set: &str) -> Option<String> {
        let (picked, out) = (self.items.len(), self.left_out.len());
        if out == 0 {
            return None;
        }
        let names = self.left_out[..out.min(SHOWN_NAMES)].join(", ");
        let more = match out.saturating_sub(SHOWN_NAMES) {
            0 => String::new(),
            more => format!(" and {more} more"),
        };
        Some(format!(
            "Selection set {set:?}: {picked} picked, {out} not picked: {names}{more}"
        ))
    }
}

impl WorkspaceState {
    /// The items of the set `name`, and a message about the bodies that stay out. These are a hidden
    /// body and a body on a reference layer, because a click does not select them, and a body that
    /// the part does not have now.
    pub(crate) fn selection_set_items(
        &mut self,
        id: DocumentId,
        name: &str,
    ) -> Result<(Vec<String>, Option<String>), WorkspaceError> {
        let evaluated = self.evaluate_part(id)?;
        let part = self.require_part(id)?.document();
        let picks = SetPicks::of(part, &evaluated, members_of(part, name)?)?;
        let note = picks.note(name);
        Ok((picks.items, note))
    }
}

fn reason_to_leave_out(part: &PartDocument, locked: &[String], key: &str) -> Option<&'static str> {
    if locked.iter().any(|it| it == key) {
        return Some("reference layer");
    }
    (!part.body_shown_in_active_view(key)).then_some("hidden")
}

impl<F: DocumentFiles> Workspace<F> {
    /// The items, such as `body/0`, that a selection set of the active part picks, and a message when
    /// a body of the set stays out.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selection_set_items("hood").is_err(), "no part is open");
    /// ```
    pub fn selection_set_items(
        &mut self,
        name: &str,
    ) -> Result<(Vec<String>, Option<String>), WorkspaceError> {
        let id = self.picked_part()?;
        self.state.selection_set_items(id, name)
    }
}

#[cfg(test)]
#[path = "workspace_selection_sets_tests.rs"]
mod tests;
