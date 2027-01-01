// SPDX-License-Identifier: GPL-2.0-only
//! The folders of the layers (#4405). The API has no folder of layers, thus the document keeps them
//! as one attribute of its own: undo, save and reopen include it.

use oblikovati_api::wire::BodyCollectionInfo;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::runtime) struct LayerFolder {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 3]>,
    /// The identities of the layers and the folders in this folder, in their order.
    pub members: Vec<String>,
}

/// A row below the branch of the layers, with the number of folders around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::runtime) enum LayerRow<'a> {
    Layer(usize, &'a BodyCollectionInfo),
    Folder(usize, &'a LayerFolder),
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(in crate::runtime) struct LayerFolders(Vec<LayerFolder>);

impl LayerFolders {
    pub(super) fn parse(text: &str) -> Result<Self, String> {
        let folders = serde_json::from_str(text);
        let folders =
            folders.map_err(|cause| format!("layer folders {text:?}: expected a list: {cause}"))?;
        Ok(Self(folders))
    }

    /// `None` when the document has no folder.
    pub(super) fn text(&self) -> Result<Option<String>, String> {
        if self.0.is_empty() {
            return Ok(None);
        }
        let text = serde_json::to_string(&self.0);
        text.map(Some)
            .map_err(|cause| format!("layer folders: {cause}"))
    }

    pub(super) fn get(&self, id: &str) -> Option<&LayerFolder> {
        self.0.iter().find(|folder| folder.id == id)
    }

    pub(super) fn get_mut(&mut self, id: &str) -> Option<&mut LayerFolder> {
        self.0.iter_mut().find(|folder| folder.id == id)
    }

    pub(super) fn has_name(&self, name: &str) -> bool {
        self.0.iter().any(|folder| folder.name == name)
    }

    /// The folder that has the layer or the folder `id`.
    pub(super) fn parent(&self, id: &str) -> Option<String> {
        let has = |folder: &&LayerFolder| folder.members.iter().any(|it| it == id);
        self.0.iter().find(has).map(|folder| folder.id.clone())
    }

    pub(super) fn take_out(&mut self, id: &str) {
        for folder in &mut self.0 {
            folder.members.retain(|member| member != id);
        }
    }

    /// Move `ids` to the end of the folder. A folder cannot go into itself or into its content.
    pub(super) fn put_in(&mut self, folder: &str, ids: &[String]) {
        for id in ids {
            if self.below(id).iter().any(|it| it == folder) {
                continue;
            }
            self.take_out(id);
            if let Some(folder) = self.get_mut(folder) {
                folder.members.push(id.clone());
            }
        }
    }

    /// Add a folder with the `members` in the folder where the first one is now.
    pub(super) fn create(&mut self, name: &str, members: &[String]) -> String {
        let used = self
            .0
            .iter()
            .filter_map(|it| it.id.strip_prefix('f')?.parse::<u64>().ok());
        let id = format!("f{}", used.max().unwrap_or(0) + 1);
        let parent = members.first().and_then(|first| self.parent(first));
        self.0.push(LayerFolder {
            id: id.clone(),
            name: name.into(),
            ..Default::default()
        });
        self.put_in(&id, members);
        if let Some(parent) = parent {
            self.put_in(&parent, std::slice::from_ref(&id));
        }
        id
    }

    /// Delete only the folder: its content goes to its place.
    pub(super) fn dissolve(&mut self, id: &str) {
        let Some(at) = self.0.iter().position(|folder| folder.id == id) else {
            return;
        };
        let gone = self.0.remove(at);
        for folder in &mut self.0 {
            if let Some(at) = folder.members.iter().position(|member| member == id) {
                folder.members.splice(at..=at, gone.members.iter().cloned());
            }
        }
    }

    /// `id` and, for a folder, all that is in it at each level.
    pub(super) fn below(&self, id: &str) -> Vec<String> {
        let mut found = vec![id.to_owned()];
        let mut at = 0;
        while let Some(id) = found.get(at) {
            let members = self.get(id).map_or(&[][..], |folder| &folder.members);
            // A damaged file can have a folder in itself.
            let new: Vec<_> = members
                .iter()
                .filter(|it| !found.contains(it))
                .cloned()
                .collect();
            found.extend(new);
            at += 1;
        }
        found
    }

    /// The folders without one of the `layers` at any level.
    pub(super) fn unused(&self, layers: &[String]) -> Vec<String> {
        let is_unused = |folder: &&LayerFolder| {
            let content = self.below(&folder.id);
            !content.iter().any(|id| layers.contains(id))
        };
        self.0
            .iter()
            .filter(is_unused)
            .map(|it| it.id.clone())
            .collect()
    }

    /// The rows from the top to the bottom: the folders with their content, and then the layers
    /// that are in no folder.
    pub(in crate::runtime) fn rows<'a>(
        &'a self,
        layers: &'a [BodyCollectionInfo],
    ) -> Vec<LayerRow<'a>> {
        let (mut rows, mut seen) = (Vec::new(), BTreeSet::new());
        for folder in self.0.iter().filter(|it| self.parent(&it.id).is_none()) {
            self.add_rows(0, &folder.id, layers, (&mut rows, &mut seen));
        }
        let loose = layers
            .iter()
            .filter(|layer| !seen.contains(layer.id.as_str()));
        rows.extend(loose.map(|layer| LayerRow::Layer(0, layer)));
        rows
    }

    fn add_rows<'a>(
        &'a self,
        depth: usize,
        id: &'a str,
        layers: &'a [BodyCollectionInfo],
        (rows, seen): (&mut Vec<LayerRow<'a>>, &mut BTreeSet<&'a str>),
    ) {
        if !seen.insert(id) {
            return;
        }
        if let Some(layer) = layers.iter().find(|layer| layer.id == id) {
            rows.push(LayerRow::Layer(depth, layer));
        }
        if let Some(folder) = self.get(id) {
            rows.push(LayerRow::Folder(depth, folder));
            for member in &folder.members {
                self.add_rows(depth + 1, member, layers, (rows, seen));
            }
        }
    }
}

#[cfg(test)]
#[path = "folders_tests.rs"]
mod tests;
