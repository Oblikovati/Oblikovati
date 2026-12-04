// SPDX-License-Identifier: GPL-2.0-only
//! Alias Studio-style display layers, pick states, visibility, and symmetry assignment (#4260).

use super::StudioError;
use crate::surfacing::SymmetryPlane;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Reserved ID of the non-deletable default display layer.
pub const DEFAULT_LAYER_ID: u32 = 0;

/// Default display name for the root layer.
pub const DEFAULT_LAYER_NAME: &str = "Default Layer";

const DEFAULT_LAYER_RGBA: [f32; 4] = [0.75, 0.75, 0.75, 1.0];

/// Alias Studio layer interaction state controlling whether members can be picked or edited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LayerPickState {
    /// Members are selectable and editable when the layer is visible.
    #[default]
    Pickable,
    /// Members are displayed as non-pickable reference geometry (snappable/visual only).
    Reference,
    /// Members are dimmed/locked and cannot be picked or modified.
    Inactive,
}

impl LayerPickState {
    /// Returns `true` only for `LayerPickState::Pickable`.
    ///
    /// Example: `assert!(LayerPickState::Pickable.is_pickable());`
    pub fn is_pickable(self) -> bool {
        matches!(self, Self::Pickable)
    }
}

/// Single Studio display layer grouping scene object IDs with visibility, pick, and symmetry flags.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayLayer {
    pub id: u32,
    pub name: String,
    pub visible: bool,
    pub pick_state: LayerPickState,
    pub symmetry_enabled: bool,
    pub color_rgba: [f32; 4],
    #[serde(default)]
    pub members: BTreeSet<String>,
}

impl DisplayLayer {
    /// Returns `true` when this layer's members can be picked in the viewport.
    ///
    /// Example: `assert!(DisplayLayerManager::new().layer(0).unwrap().allows_picking());`
    pub fn allows_picking(&self) -> bool {
        self.visible && self.pick_state.is_pickable()
    }
}

/// Manages Studio display layers, object-to-layer membership, and the shared symmetry plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayLayerManager {
    layers: BTreeMap<u32, DisplayLayer>,
    next_id: u32,
    active_layer_id: u32,
    #[serde(default)]
    symmetry_plane: SymmetryPlane,
}

impl Default for DisplayLayerManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DisplayLayerManager {
    /// Create a layer manager initialized with the default visible, pickable layer (`id = 0`).
    ///
    /// Example: `let mgr = DisplayLayerManager::new(); assert_eq!(mgr.len(), 1);`
    pub fn new() -> Self {
        let mut layers = BTreeMap::new();
        layers.insert(
            DEFAULT_LAYER_ID,
            DisplayLayer {
                id: DEFAULT_LAYER_ID,
                name: DEFAULT_LAYER_NAME.to_string(),
                visible: true,
                pick_state: LayerPickState::Pickable,
                symmetry_enabled: false,
                color_rgba: DEFAULT_LAYER_RGBA,
                members: BTreeSet::new(),
            },
        );
        Self {
            layers,
            next_id: DEFAULT_LAYER_ID + 1,
            active_layer_id: DEFAULT_LAYER_ID,
            symmetry_plane: SymmetryPlane::default(),
        }
    }

    /// Number of display layers currently registered (always `>= 1`).
    pub fn len(&self) -> usize {
        self.layers.len()
    }

    /// Returns `true` if no layers exist (never true for a valid manager).
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// ID of the currently active layer for newly created geometry.
    pub fn active_layer_id(&self) -> u32 {
        self.active_layer_id
    }

    /// Set the active layer ID after verifying it exists.
    ///
    /// Example: `mgr.set_active_layer(DEFAULT_LAYER_ID)?;`
    pub fn set_active_layer(&mut self, id: u32) -> Result<(), StudioError> {
        if !self.layers.contains_key(&id) {
            return Err(StudioError::LayerNotFound { id });
        }
        self.active_layer_id = id;
        Ok(())
    }

    /// Shared symmetry plane referenced by layers with `symmetry_enabled == true`.
    pub fn symmetry_plane(&self) -> &SymmetryPlane {
        &self.symmetry_plane
    }

    /// Replace the shared symmetry plane used for symmetric layers.
    pub fn set_symmetry_plane(&mut self, plane: SymmetryPlane) {
        self.symmetry_plane = plane;
    }

    /// Look up a layer by numeric ID.
    pub fn layer(&self, id: u32) -> Option<&DisplayLayer> {
        self.layers.get(&id)
    }

    /// Look up a layer by exact name.
    pub fn layer_by_name(&self, name: &str) -> Option<&DisplayLayer> {
        self.layers.values().find(|layer| layer.name == name)
    }

    /// Iterate over all display layers in ascending ID order.
    pub fn layers(&self) -> impl Iterator<Item = &DisplayLayer> {
        self.layers.values()
    }

    /// Create a new visible, pickable display layer with a unique name and RGBA color.
    ///
    /// Example: `let id = mgr.create_layer("Hood", [0.2, 0.5, 0.9, 1.0])?;`
    pub fn create_layer(
        &mut self,
        name: impl Into<String>,
        color_rgba: [f32; 4],
    ) -> Result<u32, StudioError> {
        let clean_name = validate_non_empty_name("display layer", name.into())?;
        validate_rgba(color_rgba)?;
        if self.has_name(&clean_name, None) {
            return Err(StudioError::DuplicateLayerName { name: clean_name });
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.layers.insert(
            id,
            DisplayLayer {
                id,
                name: clean_name,
                visible: true,
                pick_state: LayerPickState::Pickable,
                symmetry_enabled: false,
                color_rgba,
                members: BTreeSet::new(),
            },
        );
        Ok(id)
    }

    /// Rename an existing display layer while enforcing uniqueness.
    ///
    /// Example: `mgr.rename_layer(id, "Fender")?;`
    pub fn rename_layer(
        &mut self,
        id: u32,
        new_name: impl Into<String>,
    ) -> Result<(), StudioError> {
        let clean_name = validate_non_empty_name("display layer", new_name.into())?;
        if !self.layers.contains_key(&id) {
            return Err(StudioError::LayerNotFound { id });
        }
        if self.has_name(&clean_name, Some(id)) {
            return Err(StudioError::DuplicateLayerName { name: clean_name });
        }
        if let Some(layer) = self.layers.get_mut(&id) {
            layer.name = clean_name;
        }
        Ok(())
    }

    /// Delete a non-default layer, moving any member objects back to the default layer.
    ///
    /// Example: `let removed = mgr.delete_layer(id)?;`
    pub fn delete_layer(&mut self, id: u32) -> Result<DisplayLayer, StudioError> {
        if id == DEFAULT_LAYER_ID {
            return Err(StudioError::CannotDeleteDefaultLayer);
        }
        let removed = self
            .layers
            .remove(&id)
            .ok_or(StudioError::LayerNotFound { id })?;
        if let Some(default_layer) = self.layers.get_mut(&DEFAULT_LAYER_ID) {
            default_layer
                .members
                .extend(removed.members.iter().cloned());
        }
        if self.active_layer_id == id {
            self.active_layer_id = DEFAULT_LAYER_ID;
        }
        Ok(removed)
    }

    /// Assign an object ID to `layer_id`, moving it out of any previous layer.
    ///
    /// Example: `mgr.assign_object("hood_surf_1", id)?;`
    pub fn assign_object(
        &mut self,
        object_id: impl Into<String>,
        layer_id: u32,
    ) -> Result<(), StudioError> {
        let clean_id = validate_non_empty_name("object", object_id.into())?;
        if !self.layers.contains_key(&layer_id) {
            return Err(StudioError::LayerNotFound { id: layer_id });
        }
        for layer in self.layers.values_mut() {
            layer.members.remove(&clean_id);
        }
        if let Some(target) = self.layers.get_mut(&layer_id) {
            target.members.insert(clean_id);
        }
        Ok(())
    }

    /// Remove an object ID from whichever layer currently owns it.
    pub fn remove_object(&mut self, object_id: &str) -> bool {
        self.layers
            .values_mut()
            .any(|layer| layer.members.remove(object_id))
    }

    /// Return the layer that owns `object_id`, if assigned.
    pub fn layer_of_object(&self, object_id: &str) -> Option<&DisplayLayer> {
        self.layers
            .values()
            .find(|layer| layer.members.contains(object_id))
    }

    /// Explicitly set a layer's visibility flag.
    pub fn set_visibility(&mut self, id: u32, visible: bool) -> Result<(), StudioError> {
        let layer = self.layer_mut(id)?;
        layer.visible = visible;
        Ok(())
    }

    /// Toggle a layer's visibility flag and return its new visibility state.
    pub fn toggle_visibility(&mut self, id: u32) -> Result<bool, StudioError> {
        let layer = self.layer_mut(id)?;
        layer.visible = !layer.visible;
        Ok(layer.visible)
    }

    /// Explicitly enable or disable layer symmetry.
    pub fn set_symmetry(&mut self, id: u32, enabled: bool) -> Result<(), StudioError> {
        let layer = self.layer_mut(id)?;
        layer.symmetry_enabled = enabled;
        Ok(())
    }

    /// Toggle a layer's symmetry flag and return its new state.
    pub fn toggle_symmetry(&mut self, id: u32) -> Result<bool, StudioError> {
        let layer = self.layer_mut(id)?;
        layer.symmetry_enabled = !layer.symmetry_enabled;
        Ok(layer.symmetry_enabled)
    }

    /// Set a layer's Alias Studio pick state (`Pickable`, `Reference`, or `Inactive`).
    pub fn set_pick_state(&mut self, id: u32, state: LayerPickState) -> Result<(), StudioError> {
        let layer = self.layer_mut(id)?;
        layer.pick_state = state;
        Ok(())
    }

    /// Update a layer's display color after validating RGBA bounds `[0.0, 1.0]`.
    pub fn set_color(&mut self, id: u32, color_rgba: [f32; 4]) -> Result<(), StudioError> {
        validate_rgba(color_rgba)?;
        let layer = self.layer_mut(id)?;
        layer.color_rgba = color_rgba;
        Ok(())
    }

    /// Returns `true` if `object_id` belongs to a visible layer (or if unassigned, default layer is visible).
    pub fn is_object_visible(&self, object_id: &str) -> bool {
        self.layer_of_object(object_id)
            .or_else(|| self.layers.get(&DEFAULT_LAYER_ID))
            .is_some_and(|layer| layer.visible)
    }

    /// Returns `true` iff `object_id`'s layer is visible and in `LayerPickState::Pickable`.
    pub fn is_object_pickable(&self, object_id: &str) -> bool {
        self.layer_of_object(object_id)
            .or_else(|| self.layers.get(&DEFAULT_LAYER_ID))
            .is_some_and(DisplayLayer::allows_picking)
    }

    /// Returns `true` iff `object_id` belongs to a layer with symmetry enabled.
    pub fn is_object_symmetric(&self, object_id: &str) -> bool {
        self.layer_of_object(object_id)
            .is_some_and(|layer| layer.symmetry_enabled)
    }

    /// Collect all assigned object IDs whose layer is currently visible.
    pub fn visible_objects(&self) -> BTreeSet<String> {
        self.layers
            .values()
            .filter(|layer| layer.visible)
            .flat_map(|layer| layer.members.iter().cloned())
            .collect()
    }

    /// Collect all assigned object IDs whose layer is both visible and `Pickable`.
    pub fn pickable_objects(&self) -> BTreeSet<String> {
        self.layers
            .values()
            .filter(|layer| layer.allows_picking())
            .flat_map(|layer| layer.members.iter().cloned())
            .collect()
    }

    /// Collect all assigned object IDs whose layer has symmetry enabled.
    pub fn symmetric_objects(&self) -> BTreeSet<String> {
        self.layers
            .values()
            .filter(|layer| layer.symmetry_enabled)
            .flat_map(|layer| layer.members.iter().cloned())
            .collect()
    }

    /// Serialize this layer manager to pretty JSON.
    pub fn to_json(&self) -> Result<String, StudioError> {
        serde_json::to_string_pretty(self).map_err(|err| StudioError::Serialization {
            detail: err.to_string(),
        })
    }

    /// Deserialize a layer manager from JSON.
    pub fn from_json(json: &str) -> Result<Self, StudioError> {
        let mgr: Self = serde_json::from_str(json).map_err(|err| StudioError::Serialization {
            detail: err.to_string(),
        })?;
        if !mgr.layers.contains_key(&DEFAULT_LAYER_ID) {
            return Err(StudioError::LayerNotFound {
                id: DEFAULT_LAYER_ID,
            });
        }
        Ok(mgr)
    }

    fn layer_mut(&mut self, id: u32) -> Result<&mut DisplayLayer, StudioError> {
        self.layers
            .get_mut(&id)
            .ok_or(StudioError::LayerNotFound { id })
    }

    fn has_name(&self, name: &str, exclude_id: Option<u32>) -> bool {
        self.layers
            .values()
            .any(|layer| Some(layer.id) != exclude_id && layer.name == name)
    }
}

fn validate_non_empty_name(kind: &'static str, raw: String) -> Result<String, StudioError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(StudioError::EmptyName { kind });
    }
    Ok(trimmed.to_string())
}

fn validate_rgba(rgba: [f32; 4]) -> Result<(), StudioError> {
    let valid = rgba
        .iter()
        .all(|c| c.is_finite() && (0.0..=1.0).contains(c));
    if !valid {
        return Err(StudioError::InvalidColor {
            rgba: format!("{rgba:?}"),
        });
    }
    Ok(())
}
