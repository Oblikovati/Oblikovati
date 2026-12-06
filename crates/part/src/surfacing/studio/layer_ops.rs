// SPDX-License-Identifier: GPL-2.0-only
//! Studio layer workspace operations: folders, assignment undo, duplicate merging,
//! random palette coloring, visibility/pick filtering, and range selection (#4260).

use super::{DEFAULT_LAYER_ID, DisplayLayerManager, LayerPickState, StudioError};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const LAYER_COLOR_PALETTE: [[f32; 4]; 6] = [
    [0.1, 0.6, 0.9, 1.0],
    [0.2, 0.8, 0.3, 1.0],
    [0.9, 0.6, 0.1, 1.0],
    [0.7, 0.2, 0.8, 1.0],
    [0.1, 0.8, 0.8, 1.0],
    [0.9, 0.3, 0.5, 1.0],
];

/// Named folder organizing Studio display layers into a hierarchy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerFolder {
    pub name: String,
    pub parent: Option<String>,
    pub layer_ids: BTreeSet<u32>,
}

/// Undo record capturing previous object-to-layer assignments before a batch move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerAssignUndoRecord {
    pub moves: Vec<(String, u32)>,
}

/// Stateful Studio Layer Manager workspace augmenting `DisplayLayerManager` with folders,
/// selection, per-object visibility overrides, color tracking, and assignment undo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayerWorkspaceState {
    pub folders: BTreeMap<String, LayerFolder>,
    pub selected_layer_ids: BTreeSet<u32>,
    pub individually_hidden: BTreeSet<String>,
    pub colored_layer_ids: BTreeSet<u32>,
    pub hide_unused_layers: bool,
    pub undo_assign_stack: Vec<LayerAssignUndoRecord>,
}

impl LayerWorkspaceState {
    /// Ensure a display layer with `name` exists and return its ID.
    pub fn ensure_layer(
        &mut self,
        layers: &mut DisplayLayerManager,
        name: &str,
    ) -> Result<u32, StudioError> {
        if let Some(layer) = layers.layer_by_name(name) {
            return Ok(layer.id);
        }
        layers.create_layer(name, [0.5, 0.5, 0.5, 1.0])
    }

    /// Create the next auto-numbered layer (`L1`, `L2`, ...) and make it active.
    pub fn create_auto_layer(
        &mut self,
        layers: &mut DisplayLayerManager,
    ) -> Result<u32, StudioError> {
        let mut idx = 1u32;
        let name = loop {
            let candidate = format!("L{idx}");
            if layers.layer_by_name(&candidate).is_none() {
                break candidate;
            }
            idx += 1;
        };
        let id = self.ensure_layer(layers, &name)?;
        layers.set_active_layer(id)?;
        Ok(id)
    }

    /// Create a new layer named `name`, assign `objects` to it, and make it active.
    pub fn create_layer_from_objects(
        &mut self,
        layers: &mut DisplayLayerManager,
        name: &str,
        objects: &[String],
    ) -> Result<u32, StudioError> {
        let id = self.ensure_layer(layers, name)?;
        for obj in objects {
            layers.assign_object(obj, id)?;
        }
        layers.set_active_layer(id)?;
        Ok(id)
    }

    /// Create a folder optionally nested under `parent` containing `layer_ids`.
    pub fn create_folder(
        &mut self,
        name: impl Into<String>,
        parent: Option<String>,
        layer_ids: BTreeSet<u32>,
    ) {
        let name = name.into();
        self.folders.insert(
            name.clone(),
            LayerFolder {
                name,
                parent,
                layer_ids,
            },
        );
    }

    /// Assign `objects` to `target_layer`, recording previous layer IDs for `undo_assign`.
    pub fn assign_objects_with_undo(
        &mut self,
        layers: &mut DisplayLayerManager,
        objects: &[String],
        target_layer: u32,
    ) -> Result<(), StudioError> {
        let mut moves = Vec::with_capacity(objects.len());
        for obj in objects {
            let prev = layers
                .layer_of_object(obj)
                .map(|l| l.id)
                .unwrap_or(DEFAULT_LAYER_ID);
            moves.push((obj.clone(), prev));
        }
        for obj in objects {
            layers.assign_object(obj, target_layer)?;
        }
        self.undo_assign_stack.push(LayerAssignUndoRecord { moves });
        Ok(())
    }

    /// Undo the most recent layer assignment, falling back to `DEFAULT_LAYER_ID` if the
    /// original layer was subsequently deleted.
    pub fn undo_assign(&mut self, layers: &mut DisplayLayerManager) -> Result<bool, StudioError> {
        let Some(record) = self.undo_assign_stack.pop() else {
            return Ok(false);
        };
        for (obj, prev_layer) in record.moves {
            let target = if layers.layer(prev_layer).is_some() {
                prev_layer
            } else {
                DEFAULT_LAYER_ID
            };
            layers.assign_object(&obj, target)?;
        }
        Ok(true)
    }

    /// Delete all non-default empty layers and empty folders. Returns `(layers_removed, folders_removed)`.
    pub fn delete_unused(
        &mut self,
        layers: &mut DisplayLayerManager,
    ) -> Result<(usize, usize), StudioError> {
        let empty_ids: Vec<u32> = layers
            .layers()
            .filter(|l| l.id != DEFAULT_LAYER_ID && l.members.is_empty())
            .map(|l| l.id)
            .collect();
        let layers_removed = empty_ids.len();
        for id in empty_ids {
            layers.delete_layer(id)?;
            self.selected_layer_ids.remove(&id);
            self.colored_layer_ids.remove(&id);
        }
        let before_folders = self.folders.len();
        self.folders.retain(|_, f| !f.layer_ids.is_empty());
        Ok((layers_removed, before_folders - self.folders.len()))
    }

    /// Delete a folder and all nested subfolders along with their layers, returning all member object IDs removed.
    pub fn delete_folder_with_contents(
        &mut self,
        layers: &mut DisplayLayerManager,
        root_folder: &str,
    ) -> Vec<String> {
        let to_remove: Vec<String> = self
            .folders
            .values()
            .filter(|f| f.name == root_folder || f.parent.as_deref() == Some(root_folder))
            .map(|f| f.name.clone())
            .collect();
        let mut removed_objects = Vec::new();
        for fname in to_remove {
            if let Some(folder) = self.folders.remove(&fname) {
                for lid in folder.layer_ids {
                    if let Ok(removed) = layers.delete_layer(lid) {
                        self.selected_layer_ids.remove(&lid);
                        for m in removed.members {
                            layers.remove_object(&m);
                            removed_objects.push(m);
                        }
                    }
                }
            }
        }
        removed_objects
    }

    /// Delete `layer_id` and return all member object IDs that belonged to it (removing them from default layer).
    pub fn delete_layer_with_contents(
        &mut self,
        layers: &mut DisplayLayerManager,
        layer_id: u32,
    ) -> Result<Vec<String>, StudioError> {
        let removed = layers.delete_layer(layer_id)?;
        self.selected_layer_ids.remove(&layer_id);
        self.colored_layer_ids.remove(&layer_id);
        let members: Vec<String> = removed.members.into_iter().collect();
        for m in &members {
            layers.remove_object(m);
        }
        Ok(members)
    }

    /// Duplicate `src_id` into `<name>#<n>` and return `(new_layer_id, copy_index, source_members)`.
    pub fn duplicate_layer_plan(
        &mut self,
        layers: &mut DisplayLayerManager,
        src_id: u32,
    ) -> Result<(u32, u32, Vec<String>), StudioError> {
        let src = layers
            .layer(src_id)
            .ok_or(StudioError::LayerNotFound { id: src_id })?
            .clone();
        let mut idx = 2u32;
        let copy_name = loop {
            let candidate = format!("{}#{idx}", src.name);
            if layers.layer_by_name(&candidate).is_none() {
                break candidate;
            }
            idx += 1;
        };
        let dst_id = self.ensure_layer(layers, &copy_name)?;
        let members: Vec<String> = src.members.into_iter().collect();
        Ok((dst_id, idx, members))
    }

    /// Merge `<base>#<digits>` duplicate layers onto `<base>` (creating `<base>` if missing).
    pub fn merge_duplicate_layers(
        &mut self,
        layers: &mut DisplayLayerManager,
    ) -> Result<usize, StudioError> {
        let mut groups: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        for layer in layers.layers() {
            if let Some((base, suffix)) = layer.name.rsplit_once('#')
                && !suffix.is_empty()
                && suffix.chars().all(|c| c.is_ascii_digit())
            {
                groups.entry(base.to_string()).or_default().push(layer.id);
            }
        }
        let mut merged_count = 0;
        for (base, dup_ids) in groups {
            let base_id = self.ensure_layer(layers, &base)?;
            for dup_id in dup_ids {
                let members: Vec<String> = layers
                    .layer(dup_id)
                    .map(|l| l.members.iter().cloned().collect())
                    .unwrap_or_default();
                for m in members {
                    layers.assign_object(&m, base_id)?;
                }
                layers.delete_layer(dup_id)?;
                self.selected_layer_ids.remove(&dup_id);
                merged_count += 1;
            }
        }
        Ok(merged_count)
    }

    /// Select layers named `L<lo>`..=`L<hi>` (order-insensitive).
    pub fn select_numbered_range(
        &mut self,
        layers: &mut DisplayLayerManager,
        a: u32,
        b: u32,
    ) -> Result<(), StudioError> {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        for n in 1..=hi.max(10) {
            self.ensure_layer(layers, &format!("L{n}"))?;
        }
        self.selected_layer_ids.clear();
        for n in lo..=hi {
            if let Some(layer) = layers.layer_by_name(&format!("L{n}")) {
                self.selected_layer_ids.insert(layer.id);
            }
        }
        Ok(())
    }

    /// Select all layers owning any object in `objects`.
    pub fn select_layers_of_objects(
        &mut self,
        layers: &DisplayLayerManager,
        objects: &BTreeSet<String>,
    ) {
        self.selected_layer_ids.clear();
        for obj in objects {
            if let Some(layer) = layers.layer_of_object(obj) {
                self.selected_layer_ids.insert(layer.id);
            }
        }
    }

    /// Assign distinct palette colors to all non-default layers that do not yet have an explicit color.
    pub fn assign_random_colors(
        &mut self,
        layers: &mut DisplayLayerManager,
    ) -> Result<usize, StudioError> {
        let uncolored: Vec<u32> = layers
            .layers()
            .filter(|l| l.id != DEFAULT_LAYER_ID && !self.colored_layer_ids.contains(&l.id))
            .map(|l| l.id)
            .collect();
        let count = uncolored.len();
        for (idx, id) in uncolored.into_iter().enumerate() {
            let color = LAYER_COLOR_PALETTE[idx % LAYER_COLOR_PALETTE.len()];
            layers.set_color(id, color)?;
            self.colored_layer_ids.insert(id);
        }
        Ok(count)
    }

    /// Set a layer's color explicitly and mark it as colored.
    pub fn set_explicit_color(
        &mut self,
        layers: &mut DisplayLayerManager,
        id: u32,
        rgba: [f32; 4],
    ) -> Result<(), StudioError> {
        layers.set_color(id, rgba)?;
        self.colored_layer_ids.insert(id);
        Ok(())
    }

    /// Set pick state for all currently selected layers.
    pub fn set_selected_pick_state(
        &mut self,
        layers: &mut DisplayLayerManager,
        state: LayerPickState,
    ) -> Result<(), StudioError> {
        let ids: Vec<u32> = self.selected_layer_ids.iter().copied().collect();
        for id in ids {
            layers.set_pick_state(id, state)?;
        }
        Ok(())
    }

    /// Whether `layer_id` should be shown in the Layer Bar given `hide_unused_layers`.
    pub fn is_layer_visible_in_bar(&self, layers: &DisplayLayerManager, layer_id: u32) -> bool {
        let Some(layer) = layers.layer(layer_id) else {
            return false;
        };
        if !self.hide_unused_layers || layer_id == DEFAULT_LAYER_ID {
            return true;
        }
        !layer.members.is_empty()
    }

    /// Whether `object_id` is drawn (not individually hidden and on a visible layer).
    pub fn is_object_drawn(&self, layers: &DisplayLayerManager, object_id: &str) -> bool {
        !self.individually_hidden.contains(object_id) && layers.is_object_visible(object_id)
    }

    /// Whether `object_id` is both drawn and on a pickable layer.
    pub fn is_object_pickable(&self, layers: &DisplayLayerManager, object_id: &str) -> bool {
        self.is_object_drawn(layers, object_id) && layers.is_object_pickable(object_id)
    }

    /// Collect all pickable member object IDs from currently selected layers.
    pub fn pickable_objects_in_selected_layers(
        &self,
        layers: &DisplayLayerManager,
    ) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for &id in &self.selected_layer_ids {
            if let Some(layer) = layers.layer(id) {
                for m in &layer.members {
                    if self.is_object_pickable(layers, m) {
                        out.insert(m.clone());
                    }
                }
            }
        }
        out
    }

    /// Resolve a unique imported layer name (`name`, `name#2`, `name#3`, ...) without colliding.
    pub fn resolve_import_layer_name(layers: &DisplayLayerManager, base_name: &str) -> String {
        if layers.layer_by_name(base_name).is_none() {
            return base_name.to_string();
        }
        let mut idx = 2u32;
        loop {
            let candidate = format!("{base_name}#{idx}");
            if layers.layer_by_name(&candidate).is_none() {
                return candidate;
            }
            idx += 1;
        }
    }
}
