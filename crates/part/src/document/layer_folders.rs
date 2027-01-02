// SPDX-License-Identifier: GPL-2.0-only
//! The folders of the layers (#4405): undo, save and reopen include them.

use super::{PartDocument, old_attributes::OLD_LAYER_FOLDERS};
use crate::features::wire_helpers::wire_err;
use oblikovati_api::{
    types::Color,
    wire::{BodyCollectionInfo, CollectionFolder},
};
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// A folder below the branch of the layers. Its identity stays when its name changes.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LayerFolder {
    pub(crate) id: String,
    pub(crate) name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) color: Option<[u8; 3]>,
    /// The identities of the layers and the folders in this folder, in their order.
    pub(crate) members: Vec<String>,
}

/// All folders of a part. The places of the folders in each other are a tree.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct LayerFolders(Vec<LayerFolder>);

impl LayerFolders {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The folders in the sequence of their creation.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &LayerFolder> {
        self.0.iter()
    }

    /// The folder with the identity `id`.
    pub(crate) fn get(&self, id: &str) -> Option<&LayerFolder> {
        self.0.iter().find(|folder| folder.id == id)
    }

    fn get_mut(&mut self, id: &str) -> Result<&mut LayerFolder, DomainError> {
        let count = self.0.len();
        let found = self.0.iter_mut().find(|folder| folder.id == id);
        found.ok_or_else(|| {
            let expected = format!("the identity of one of the {count} folders");
            wire_err(format!("layer folder {id:?}"), expected)
        })
    }

    /// Whether a folder has the name.
    pub(crate) fn has_name(&self, name: &str) -> bool {
        self.0.iter().any(|folder| folder.name == name)
    }

    fn new_name(&self, name: &str) -> Result<String, DomainError> {
        let name = name.trim();
        match name.is_empty() || self.has_name(name) {
            true => Err(wire_err(
                format!("Layer folder name {name:?}"),
                "a new name",
            )),
            false => Ok(name.to_owned()),
        }
    }

    /// Give a folder a name that no different folder has.
    pub(crate) fn rename(&mut self, id: &str, name: &str) -> Result<(), DomainError> {
        if self.get_mut(id)?.name == name.trim() {
            return Ok(());
        }
        let name = self.new_name(name)?;
        self.get_mut(id)?.name = name;
        Ok(())
    }

    /// Give a folder a color, or take it away.
    pub(crate) fn set_color(
        &mut self,
        id: &str,
        color: Option<[u8; 3]>,
    ) -> Result<(), DomainError> {
        self.get_mut(id)?.color = color;
        Ok(())
    }

    /// The folder that has the layer or the folder `id`.
    pub(crate) fn parent(&self, id: &str) -> Option<String> {
        let has = |folder: &&LayerFolder| folder.members.iter().any(|it| it == id);
        self.0.iter().find(has).map(|folder| folder.id.clone())
    }

    /// Put a layer or a folder at the top level.
    pub(crate) fn take_out(&mut self, id: &str) {
        for folder in &mut self.0 {
            folder.members.retain(|member| member != id);
        }
    }

    /// Move `ids` to the end of the folder. A folder that would go into itself or into its content
    /// stays at its place.
    pub(crate) fn put_in(&mut self, folder: &str, ids: &[String]) {
        for id in ids {
            if self.below(id).iter().any(|it| it == folder) {
                continue;
            }
            self.take_out(id);
            if let Ok(folder) = self.get_mut(folder) {
                folder.members.push(id.clone());
            }
        }
    }

    /// Add a folder with the `members` in the folder where the first one is now. Returns its
    /// identity. An empty name and a name in use are refused.
    pub(crate) fn create(&mut self, name: &str, members: &[String]) -> Result<String, DomainError> {
        let name = self.new_name(name)?;
        let used = self
            .0
            .iter()
            .filter_map(|it| it.id.strip_prefix('f')?.parse::<u64>().ok());
        let id = format!("f{}", used.max().unwrap_or(0) + 1);
        let parent = members.first().and_then(|first| self.parent(first));
        self.0.push(LayerFolder {
            id: id.clone(),
            name,
            ..Default::default()
        });
        self.put_in(&id, members);
        if let Some(parent) = parent {
            self.put_in(&parent, std::slice::from_ref(&id));
        }
        Ok(id)
    }

    /// Delete only the folder: its content goes to its place.
    pub(crate) fn dissolve(&mut self, id: &str) {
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
    pub(crate) fn below(&self, id: &str) -> Vec<String> {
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
    pub(crate) fn unused(&self, layers: &[String]) -> Vec<String> {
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

    /// The rows from the top to the bottom, each with the number of folders around it: the folders with their content, and then the layers
    /// that are in no folder.
    pub(crate) fn rows<'a>(&'a self, layers: &'a [BodyCollectionInfo]) -> Vec<(usize, &'a str)> {
        let (mut rows, mut seen) = (Vec::new(), BTreeSet::new());
        for folder in self.0.iter().filter(|it| self.parent(&it.id).is_none()) {
            self.add_rows(0, &folder.id, layers, (&mut rows, &mut seen));
        }
        let ids = layers.iter().map(|layer| layer.id.as_str());
        rows.extend(ids.filter(|id| !seen.contains(id)).map(|id| (0, id)));
        rows
    }

    fn add_rows<'a>(
        &'a self,
        depth: usize,
        id: &'a str,
        layers: &'a [BodyCollectionInfo],
        (rows, seen): (&mut Vec<(usize, &'a str)>, &mut BTreeSet<&'a str>),
    ) {
        if !seen.insert(id) {
            return;
        }
        let folder = self.get(id);
        // A damaged file can have a member that is not in the part.
        if folder.is_none() && !layers.iter().any(|layer| layer.id == id) {
            return;
        }
        rows.push((depth, id));
        for member in folder.iter().flat_map(|folder| &folder.members) {
            self.add_rows(depth + 1, member, layers, (rows, seen));
        }
    }
}

impl From<&LayerFolder> for CollectionFolder {
    fn from(folder: &LayerFolder) -> Self {
        let color = folder.color.map(|[r, g, b]| {
            Box::new(Color {
                r,
                g,
                b,
                opacity: 1.0,
                ..Default::default()
            })
        });
        Self {
            id: folder.id.clone(),
            name: folder.name.clone(),
            color,
            members: Some(folder.members.clone()),
        }
    }
}

impl PartDocument {
    pub(crate) fn layer_tree(&self) -> &LayerFolders {
        &self.extras.layer_folders
    }

    /// Change the folders. Without a change the document stays as it is.
    pub(crate) fn change_layer_tree<R>(
        &mut self,
        change: impl FnOnce(&mut LayerFolders) -> R,
    ) -> R {
        let before = self.extras.layer_folders.clone();
        let made = change(&mut self.extras.layer_folders);
        if self.extras.layer_folders != before {
            self.forget_old_text(OLD_LAYER_FOLDERS);
            self.bump_generation();
        }
        made
    }

    /// The folders of the layers in the sequence of their creation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.layer_folders().is_empty());
    /// ```
    pub fn layer_folders(&self) -> Vec<CollectionFolder> {
        self.layer_tree().iter().map(Into::into).collect()
    }

    /// The identities of the folders and the layers from the top to the bottom of the browser, each
    /// with the number of folders around it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.layer_rows().is_empty());
    /// ```
    pub fn layer_rows(&self) -> Vec<(usize, String)> {
        let rows = self.layer_tree().rows(self.collections()).into_iter();
        rows.map(|(depth, id)| (depth, id.to_owned())).collect()
    }

    /// The layer or the folder `id` and, for a folder, all that is in it at each level.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.layer_row_content("c1"), ["c1"]);
    /// ```
    pub fn layer_row_content(&self, id: &str) -> Vec<String> {
        self.layer_tree().below(id)
    }

    /// The folders that have no layer after the deletion of the layers `gone`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.unused_layer_folders(&[]).is_empty());
    /// ```
    pub fn unused_layer_folders(&self, gone: &[String]) -> Vec<String> {
        let layers = self.collections().iter().map(|layer| layer.id.clone());
        let kept: Vec<String> = layers.filter(|id| !gone.contains(id)).collect();
        self.layer_tree().unused(&kept)
    }
}

#[cfg(test)]
#[path = "layer_folders_tests.rs"]
mod tests;
