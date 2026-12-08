// SPDX-License-Identifier: GPL-2.0-only
//! Studio scene workspace operations: clipboard, selection sets, mirror/cumulative duplicate,
//! hierarchy, delete/cleanup, checkpoints, image references, and reference cycle checks (#4260).

use super::scene_export::{mirror_patch_across_plane, translate_patch};
use super::scene_types::{
    StudioCheckpoint, StudioClipboardItem, StudioGroupNode, StudioSceneState, StudioSurfaceRecord,
};
use super::{DisplayLayerManager, StudioError};
use crate::surfacing::symmetry::SymmetryPlane;
use std::collections::BTreeSet;

impl StudioSceneState {
    /// Returns `true` when the Edit -> Copy command should be enabled.
    pub fn can_copy(&self) -> bool {
        !self.selection.is_empty()
    }

    /// Copy all currently selected surfaces into the clipboard.
    pub fn copy_selection(&mut self) -> usize {
        if self.selection.is_empty() {
            return 0;
        }
        self.clipboard.clear();
        for id in &self.selection {
            if let Some(s) = self.surfaces.get(id) {
                self.clipboard.push(StudioClipboardItem::Surface {
                    name: id.clone(),
                    surface: s.clone(),
                });
            }
        }
        self.clipboard.len()
    }

    /// Cut all currently selected surfaces to the clipboard, returning the cut records.
    pub fn cut_selection(&mut self) -> Vec<(String, StudioSurfaceRecord)> {
        self.clipboard.clear();
        let ids = std::mem::take(&mut self.selection);
        let mut cut = Vec::new();
        for id in ids {
            if let Some(s) = self.surfaces.remove(&id) {
                self.clipboard.push(StudioClipboardItem::Surface {
                    name: id.clone(),
                    surface: s.clone(),
                });
                cut.push((id, s));
            }
        }
        cut
    }

    /// Paste all clipboard items with unique `#n` suffixes, returning newly created names.
    pub fn paste_clipboard(&mut self) -> Vec<String> {
        let items = self.clipboard.clone();
        let mut added = Vec::new();
        for item in items {
            match item {
                StudioClipboardItem::Surface { name, surface } => {
                    let mut n = 2usize;
                    let mut candidate = format!("{name}#{n}");
                    while self.surfaces.contains_key(&candidate) {
                        n += 1;
                        candidate = format!("{name}#{n}");
                    }
                    self.surfaces.insert(candidate.clone(), surface);
                    added.push(candidate);
                }
                StudioClipboardItem::Curve { name, curve } => {
                    let mut n = 2usize;
                    let mut candidate = format!("{name}#{n}");
                    while self.curves.contains_key(&candidate) {
                        n += 1;
                        candidate = format!("{name}#{n}");
                    }
                    self.curves.insert(candidate.clone(), curve);
                    added.push(candidate);
                }
            }
        }
        added
    }

    /// Create a named selection set from the current selection; rejects duplicate names.
    pub fn create_selection_set(&mut self, name: impl Into<String>) -> Result<(), StudioError> {
        let name = name.into();
        if self.selection_sets.contains_key(&name) {
            self.prompt_message = Some(format!("Selection set \"{name}\" already exists"));
            return Err(StudioError::DuplicateLayerName { name });
        }
        self.selection_sets.insert(name, self.selection.clone());
        Ok(())
    }

    /// Mirror-duplicate `source_name` across the World XZ plane into `dest_name`.
    pub fn duplicate_mirror_xz(
        &mut self,
        source_name: &str,
        dest_name: impl Into<String>,
        keep_normals: bool,
    ) -> Result<(), String> {
        let orig = self
            .surfaces
            .get(source_name)
            .ok_or_else(|| format!("surface '{source_name}' not found"))?
            .patch
            .clone();
        let mirrored = mirror_patch_across_plane(&orig, &SymmetryPlane::world_xz(), keep_normals);
        self.surfaces
            .insert(dest_name.into(), StudioSurfaceRecord::new(mirrored));
        Ok(())
    }

    /// Create `count` cumulative translated copies of `source_name` spaced by `delta_mm`.
    pub fn duplicate_object_cumulative(
        &mut self,
        source_name: &str,
        count: usize,
        delta_mm: [f64; 3],
    ) -> Result<Vec<String>, String> {
        let base = self
            .surfaces
            .get(source_name)
            .ok_or_else(|| format!("surface '{source_name}' not found"))?
            .patch
            .clone();
        let mut names = Vec::with_capacity(count);
        for i in 1..=count {
            let scale = i as f64;
            let delta_cm = [
                (delta_mm[0] * scale) / 10.0,
                (delta_mm[1] * scale) / 10.0,
                (delta_mm[2] * scale) / 10.0,
            ];
            let mut copy = StudioSurfaceRecord::new(translate_patch(&base, delta_cm));
            copy.transform_mm = [
                delta_mm[0] * scale,
                delta_mm[1] * scale,
                delta_mm[2] * scale,
            ];
            let name = format!("{source_name}_copy_{i}");
            self.surfaces.insert(name.clone(), copy);
            names.push(name);
        }
        Ok(names)
    }

    /// Convert selected instances into independent real surfaces.
    pub fn expand_selected_instances(&mut self) -> usize {
        let mut count = 0;
        for id in &self.selection {
            if let Some(s) = self.surfaces.get_mut(id)
                && s.is_instance
            {
                s.is_instance = false;
                s.master_id = None;
                count += 1;
            }
        }
        count
    }

    /// Group currently selected surfaces into `group_name`.
    pub fn group_selection(&mut self, group_name: impl Into<String>) {
        let group_name = group_name.into();
        let members = self.selection.clone();
        for id in &members {
            if let Some(s) = self.surfaces.get_mut(id) {
                s.group_id = Some(group_name.clone());
            }
        }
        self.groups.insert(
            group_name,
            StudioGroupNode {
                children: members,
                child_groups: Vec::new(),
                transform_mm: [0.0; 3],
            },
        );
    }

    /// Ungroup `group_name`, optionally baking the group's translation into child surfaces.
    pub fn ungroup(&mut self, group_name: &str, preserve_position: bool) -> bool {
        let Some(grp) = self.groups.remove(group_name) else {
            return false;
        };
        let dt_cm = [
            grp.transform_mm[0] / 10.0,
            grp.transform_mm[1] / 10.0,
            grp.transform_mm[2] / 10.0,
        ];
        for id in grp.children {
            if let Some(s) = self.surfaces.get_mut(&id) {
                s.group_id = None;
                if preserve_position {
                    s.patch = translate_patch(&s.patch, dt_cm);
                    for a in 0..3 {
                        s.transform_mm[a] += grp.transform_mm[a];
                    }
                }
            }
        }
        true
    }

    /// Recursively prune empty groups (null nodes) from bottom up.
    pub fn prune_empty_groups(&mut self) -> usize {
        let mut removed = 0;
        loop {
            let empty_ids: Vec<String> = self
                .groups
                .iter()
                .filter(|(_, g)| g.children.is_empty() && g.child_groups.is_empty())
                .map(|(k, _)| k.clone())
                .collect();
            if empty_ids.is_empty() {
                break;
            }
            for id in empty_ids {
                self.groups.remove(&id);
                removed += 1;
                for g in self.groups.values_mut() {
                    g.child_groups.retain(|c| c != &id);
                }
            }
        }
        removed
    }

    /// Request Delete Active confirmation for current selection.
    pub fn request_delete_active(&mut self) -> Result<&str, String> {
        if self.selection.is_empty() {
            return Err("delete active: no picked objects".to_string());
        }
        self.pending_confirmation = Some("Delete active?".to_string());
        Ok("Delete active?")
    }

    /// Confirm Delete Active, removing all selected curves and surfaces from scene and layers.
    pub fn confirm_delete_active(
        &mut self,
        layers: &mut DisplayLayerManager,
    ) -> Result<usize, String> {
        if self.pending_confirmation.take().as_deref() != Some("Delete active?") {
            return Err("no pending Delete active confirmation".to_string());
        }
        let to_remove = std::mem::take(&mut self.selection);
        let mut removed = 0;
        for id in to_remove {
            let hit = self.curves.remove(&id).is_some() || self.surfaces.remove(&id).is_some();
            if hit {
                layers.remove_object(&id);
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// Delete a curve and mark any surfaces referencing it in construction history as broken.
    pub fn delete_curve_breaking_history(&mut self, curve_id: &str) -> bool {
        if self.curves.remove(curve_id).is_none() {
            return false;
        }
        for s in self.surfaces.values_mut() {
            if s.history_inputs.iter().any(|inp| inp == curve_id) {
                s.history_broken = true;
            }
        }
        true
    }

    /// Delete animation channels matching `object` and `axis_prefix`, freezing `anim_object_x`
    /// at `current_frame` when `translateX` is removed.
    pub fn delete_animation_channels(&mut self, object: &str, axis_prefix: Option<&str>) {
        if let Some(ch) = self
            .anim_channels
            .iter()
            .find(|c| c.object == object && c.axis == "translateX")
            && axis_prefix.is_none_or(|p| "translateX".starts_with(p))
        {
            self.anim_object_x = ch.eval_at(self.current_frame);
        }
        self.anim_channels
            .retain(|c| !(c.object == object && axis_prefix.is_none_or(|p| c.axis.starts_with(p))));
    }

    /// Delete projective textures, optionally removing parent shaders unless still connected.
    pub fn delete_projective_textures(
        &mut self,
        delete_parent_shader: bool,
        delete_connected_shaders: bool,
    ) {
        let removed = std::mem::take(&mut self.projections);
        if delete_parent_shader {
            for p in removed {
                if let Some(sh) = self.shaders.get_mut(&p.parent_shader) {
                    sh.assigned_surfaces.retain(|s| s != &p.surface);
                    if sh.assigned_surfaces.is_empty() || delete_connected_shaders {
                        self.shaders.remove(&p.parent_shader);
                    }
                }
            }
        }
    }

    /// Update Undo Depth and trim oldest entries beyond `new_depth`.
    pub fn set_undo_depth(&mut self, new_depth: usize) {
        self.undo_depth = new_depth;
        if self.undo_entries.len() > new_depth {
            let drop_count = self.undo_entries.len() - new_depth;
            self.undo_entries.drain(0..drop_count);
        }
    }

    /// Reinvoke the last non-Pick modeling command on the current selection.
    pub fn reinvoke_last(&mut self) -> Option<String> {
        self.reinvoked_command = self.last_command.clone();
        self.reinvoked_selection = self.selection.clone();
        self.reinvoked_command.clone()
    }

    /// Write an auto-checkpoint while preserving user-named checkpoints and enforcing `max_auto_checkpoints`.
    pub fn write_auto_checkpoint(&mut self, name: impl Into<String>) {
        self.checkpoints.push(StudioCheckpoint {
            name: name.into(),
            is_user_named: false,
            surfaces: self.surfaces.clone(),
        });
        let auto_count = self.checkpoints.iter().filter(|c| !c.is_user_named).count();
        if auto_count > self.max_auto_checkpoints
            && let Some(pos) = self.checkpoints.iter().position(|c| !c.is_user_named)
        {
            self.checkpoints.remove(pos);
        }
    }

    /// Extract embedded texture images to unique filenames in `exported_files`.
    pub fn extract_image_references(&mut self) -> usize {
        self.exported_files.clear();
        for sh in self.shaders.values() {
            if let (Some(path), Some(bytes)) = (&sh.texture_path, &sh.embedded_bytes) {
                let base = path.rsplit('/').next().unwrap_or(path);
                let mut candidate = base.to_string();
                let mut suffix = 2usize;
                while self.exported_files.contains_key(&candidate) {
                    if let Some((stem, ext)) = base.rsplit_once('.') {
                        candidate = format!("{stem}_{suffix}.{ext}");
                    } else {
                        candidate = format!("{base}_{suffix}");
                    }
                    suffix += 1;
                }
                self.exported_files.insert(candidate, bytes.clone());
            }
        }
        self.exported_files.len()
    }

    /// List all texture image reference paths across scene shaders.
    pub fn list_image_references(&self) -> Vec<String> {
        self.shaders
            .values()
            .filter_map(|s| s.texture_path.clone())
            .collect()
    }

    /// Replace matching prefix in all shader texture paths.
    pub fn replace_image_reference_prefix(&mut self, find: &str, replace: &str) -> usize {
        let mut updated = 0;
        for sh in self.shaders.values_mut() {
            if let Some(p) = &mut sh.texture_path
                && p.starts_with(find)
            {
                *p = p.replacen(find, replace, 1);
                updated += 1;
            }
        }
        updated
    }

    /// Check whether adding `source -> target` would create a reference cycle.
    pub fn would_create_reference_cycle(&self, source: &str, target: &str) -> bool {
        if source == target {
            return true;
        }
        let mut stack = vec![target.to_string()];
        let mut visited = BTreeSet::new();
        while let Some(cur) = stack.pop() {
            if cur == source {
                return true;
            }
            if !visited.insert(cur.clone()) {
                continue;
            }
            if let Some(deps) = self.references.get(&cur) {
                for d in deps {
                    stack.push(d.clone());
                }
            }
        }
        false
    }

    /// Add a file reference `source -> target`, rejecting circular references.
    pub fn add_reference(&mut self, source: &str, target: &str) -> Result<(), String> {
        if self.would_create_reference_cycle(source, target) {
            let msg = format!("Circular reference refused: {source} -> {target}");
            self.warning_message = Some(msg.clone());
            return Err(msg);
        }
        self.references
            .entry(source.to_string())
            .or_default()
            .push(target.to_string());
        Ok(())
    }
}
