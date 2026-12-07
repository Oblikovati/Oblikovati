// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World backed directly by live `DesktopOwner` Studio/Document/Layer/Scene
//! state for M49 Wave 11-E Workspace Menu (Part 1) BDD scenarios (Refs #4260, #4261).

use super::harness::{Ws1Owner, new_part_owner};
use crate::files::MemoryDocumentFiles;

#[derive(cucumber::World)]
pub(super) struct MenuWs1World {
    pub owner: Ws1Owner,
    pub files: MemoryDocumentFiles,
}

impl std::fmt::Debug for MenuWs1World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let scene = self.owner.surfacing_scene();
        f.debug_struct("MenuWs1World")
            .field("surfaces", &scene.surfaces.len())
            .field("curves", &scene.curves.len())
            .field("groups", &scene.groups.len())
            .field("selection", &scene.selection)
            .finish()
    }
}

impl Default for MenuWs1World {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self { owner, files }
    }
}
