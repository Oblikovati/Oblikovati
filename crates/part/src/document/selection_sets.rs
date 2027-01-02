// SPDX-License-Identifier: GPL-2.0-only
//! The selection sets of a part: names with links to bodies (#4405).

use super::{PartDocument, old_attributes::OLD_SELECTION_SETS};
use crate::features::wire_helpers::wire_err;
use oblikovati_api::wire;
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};

/// A name for a group of bodies.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SelectionSet {
    pub(crate) name: String,
    /// A body of an exclusive set is in no other exclusive set.
    #[serde(default)]
    pub(crate) exclusive: bool,
    /// The keys of the bodies in the sequence of the picks.
    pub(crate) members: Vec<String>,
}

/// All sets of a part. Each name is there one time.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct SelectionSets(Vec<SelectionSet>);

impl SelectionSets {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The sets in the sequence of their creation.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &SelectionSet> {
        self.0.iter()
    }

    /// The set with the name.
    pub(crate) fn get(&self, name: &str) -> Option<&SelectionSet> {
        self.0.iter().find(|set| set.name == name)
    }

    fn place_of(&self, name: &str) -> Result<usize, DomainError> {
        let found = self.0.iter().position(|set| set.name == name);
        found.ok_or_else(|| {
            let expected = format!("the name of one of the {} sets", self.0.len());
            wire_err(format!("selection set {name:?}"), expected)
        })
    }

    /// The first of "set#1", "set#2" and so on that is free.
    pub(crate) fn free_name(&self) -> String {
        let mut names = (1..).map(|number: u64| format!("set#{number}"));
        let free = names.find(|name| self.get(name).is_none());
        free.unwrap_or_default()
    }

    /// Put a set at the end of the list, and return its name. A set without a name gets the first
    /// free one. An exclusive set takes its bodies from the other ones.
    pub(crate) fn add(&mut self, mut set: SelectionSet) -> Result<String, DomainError> {
        if set.name.is_empty() {
            set.name = self.free_name();
        }
        let name = set.name.clone();
        if self.get(&name).is_some() {
            let subject = format!("Set Name {name:?} already exists");
            return Err(wire_err(subject, "a new name"));
        }
        let exclusive = set.exclusive;
        self.0.push(set);
        self.set_exclusive(&name, exclusive)?;
        Ok(name)
    }

    /// Make a set exclusive or not. An exclusive set takes its bodies from the other ones.
    pub(crate) fn set_exclusive(&mut self, name: &str, exclusive: bool) -> Result<(), DomainError> {
        let at = self.place_of(name)?;
        self.0[at].exclusive = exclusive;
        if !exclusive {
            return Ok(());
        }
        let members = self.0[at].members.clone();
        let others = self.0.iter_mut().filter(|set| set.exclusive);
        for set in others.filter(|set| set.name != name) {
            set.members.retain(|key| !members.contains(key));
        }
        Ok(())
    }

    /// Give a set new bodies.
    pub(crate) fn assign(&mut self, name: &str, members: Vec<String>) -> Result<(), DomainError> {
        let at = self.place_of(name)?;
        self.0[at].members = members;
        self.set_exclusive(name, self.0[at].exclusive)
    }

    /// Two exclusive sets cannot have the same bodies, thus the copy is not exclusive. Returns the
    /// name of the copy.
    pub(crate) fn duplicate(&mut self, name: &str) -> Result<String, DomainError> {
        let members = self.0[self.place_of(name)?].members.clone();
        let mut names = (2..).map(|number: u64| format!("{name}#{number}"));
        let copy = names.find(|name| self.get(name).is_none());
        self.add(SelectionSet {
            name: copy.unwrap_or_default(),
            exclusive: false,
            members,
        })
    }

    /// Delete a set. Its bodies stay.
    pub(crate) fn delete(&mut self, name: &str) -> Result<(), DomainError> {
        let at = self.place_of(name)?;
        self.0.remove(at);
        Ok(())
    }
}

impl From<&SelectionSet> for wire::SelectionSet {
    fn from(set: &SelectionSet) -> Self {
        Self {
            name: set.name.clone(),
            exclusive: set.exclusive,
            members: Some(set.members.clone()),
        }
    }
}

impl PartDocument {
    pub(crate) fn named_sets(&self) -> &SelectionSets {
        &self.extras.selection_sets
    }

    /// Change the selection sets. Without a change the document stays as it is.
    pub(crate) fn change_named_sets<R>(
        &mut self,
        change: impl FnOnce(&mut SelectionSets) -> R,
    ) -> R {
        let before = self.extras.selection_sets.clone();
        let made = change(&mut self.extras.selection_sets);
        if self.extras.selection_sets != before {
            self.forget_old_text(OLD_SELECTION_SETS);
            self.bump_generation();
        }
        made
    }

    /// The selection sets in the sequence of their creation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.selection_sets().is_empty());
    /// ```
    pub fn selection_sets(&self) -> Vec<wire::SelectionSet> {
        self.named_sets().iter().map(Into::into).collect()
    }

    /// The name that a set without a name gets: the first free one of "set#1", "set#2" and so on.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.free_selection_set_name(), "set#1");
    /// ```
    pub fn free_selection_set_name(&self) -> String {
        self.named_sets().free_name()
    }
}

#[cfg(test)]
#[path = "selection_sets_tests.rs"]
mod tests;
