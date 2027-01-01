// SPDX-License-Identifier: GPL-2.0-only
//! The selection sets of a part: names with links to bodies (#4405).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::runtime) struct SelectionSet {
    pub name: String,
    /// A body of an exclusive set is in no other exclusive set.
    #[serde(default)]
    pub exclusive: bool,
    /// The keys of the bodies in the sequence of the picks.
    pub members: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(in crate::runtime) struct SelectionSets(Vec<SelectionSet>);

impl SelectionSets {
    pub(super) fn parse(text: &str) -> Result<Self, String> {
        let sets = serde_json::from_str(text);
        let sets =
            sets.map_err(|cause| format!("selection sets {text:?}: expected a list: {cause}"))?;
        Ok(Self(sets))
    }

    /// `None` when the document has no set.
    pub(super) fn text(&self) -> Result<Option<String>, String> {
        if self.0.is_empty() {
            return Ok(None);
        }
        let text = serde_json::to_string(&self.0);
        text.map(Some)
            .map_err(|cause| format!("selection sets: {cause}"))
    }

    pub(in crate::runtime) fn iter(&self) -> impl Iterator<Item = &SelectionSet> {
        self.0.iter()
    }

    pub(in crate::runtime) fn get(&self, name: &str) -> Option<&SelectionSet> {
        self.0.iter().find(|set| set.name == name)
    }

    /// The sets that have one of the bodies `keys`.
    pub(in crate::runtime) fn with_any<'a>(
        &'a self,
        keys: &'a [String],
    ) -> impl Iterator<Item = &'a SelectionSet> {
        let has_any = |set: &&SelectionSet| set.members.iter().any(|key| keys.contains(key));
        self.0.iter().filter(has_any)
    }

    /// The first of "set#1", "set#2" and so on that is free.
    pub(super) fn free_name(&self) -> String {
        let mut names = (1..).map(|number: u64| format!("set#{number}"));
        let free = names.find(|name| self.get(name).is_none());
        free.unwrap_or_default()
    }

    /// Put a set at the end of the list. An exclusive set takes its bodies from the other ones.
    pub(super) fn add(&mut self, set: SelectionSet) -> Result<(), String> {
        let name = set.name.clone();
        if self.get(&name).is_some() {
            return Err(format!(
                "Set Name {name:?} already exists: expected a new name"
            ));
        }
        let exclusive = set.exclusive;
        self.0.push(set);
        self.set_exclusive(&name, exclusive);
        Ok(())
    }

    pub(super) fn set_exclusive(&mut self, name: &str, exclusive: bool) {
        let Some(at) = self.0.iter().position(|set| set.name == name) else {
            return;
        };
        self.0[at].exclusive = exclusive;
        if !exclusive {
            return;
        }
        let members = self.0[at].members.clone();
        let others = self.0.iter_mut().filter(|set| set.exclusive);
        for set in others.filter(|set| set.name != name) {
            set.members.retain(|key| !members.contains(key));
        }
    }

    pub(super) fn assign(&mut self, name: &str, members: Vec<String>) {
        let Some(set) = self.0.iter_mut().find(|set| set.name == name) else {
            return;
        };
        set.members = members;
        let exclusive = set.exclusive;
        self.set_exclusive(name, exclusive);
    }

    /// Two exclusive sets cannot have the same bodies, thus the copy is not exclusive. Returns the
    /// name of the copy.
    pub(super) fn duplicate(&mut self, name: &str) -> Option<String> {
        let source = self.get(name)?.clone();
        let mut names = (2..).map(|number: u64| format!("{name}#{number}"));
        let copy = names.find(|name| self.get(name).is_none())?;
        self.0.push(SelectionSet {
            name: copy.clone(),
            exclusive: false,
            members: source.members,
        });
        Some(copy)
    }

    pub(super) fn delete(&mut self, name: &str) {
        self.0.retain(|set| set.name != name);
    }
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
