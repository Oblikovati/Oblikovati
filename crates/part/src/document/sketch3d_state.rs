// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated 3D sketch wire state owned privately by [`crate::document::PartDocument`] (#4303).

use crate::document::PartDocument;
use oblikovati_api::wire::{Constraint3DInfo, Dimension3DInfo, Sketch3DEntityInfo};

/// One 3D sketch tracked inside [`WireSketch3dState`] for canonical `sketch3d.*` wire dispatch.
#[derive(Clone, Debug)]
pub(crate) struct WireSketch3dRecord {
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) visible: bool,
    pub(crate) dimensions_visible: bool,
    pub(crate) color: String,
    pub(crate) defer_updates: bool,
    pub(crate) editing: bool,
    pub(crate) entities: Vec<Sketch3DEntityInfo>,
    pub(crate) constraints: Vec<Constraint3DInfo>,
    pub(crate) dimensions: Vec<Dimension3DInfo>,
    pub(crate) next_entity_id: u64,
}

impl WireSketch3dRecord {
    pub(crate) fn new(id: u64, name: String) -> Self {
        Self {
            id,
            name,
            visible: true,
            dimensions_visible: true,
            color: "#3399ff".into(),
            defer_updates: false,
            editing: true,
            entities: Vec::new(),
            constraints: Vec::new(),
            dimensions: Vec::new(),
            next_entity_id: 1,
        }
    }
}

/// Private 3D sketch wire collection stored on [`crate::document::PartExtras`].
#[derive(Clone, Debug, Default)]
pub(crate) struct WireSketch3dState {
    pub(crate) sketches: Vec<WireSketch3dRecord>,
    pub(crate) next_id: u64,
}

impl WireSketch3dState {
    pub(crate) fn alloc_id(&mut self) -> u64 {
        let next = self.next_id.max(1);
        self.next_id = next.saturating_add(1);
        next
    }
}

impl PartDocument {
    /// Read-only access to the encapsulated 3D sketch wire state.
    pub(crate) fn sketch3d_state(&self) -> &WireSketch3dState {
        &self.extras.sketch3d
    }

    /// Mutate the encapsulated 3D sketch wire state and bump document generation.
    pub(crate) fn mutate_sketch3d_state<R>(
        &mut self,
        f: impl FnOnce(&mut WireSketch3dState) -> R,
    ) -> R {
        let out = f(&mut self.extras.sketch3d);
        self.bump_generation();
        out
    }
}
