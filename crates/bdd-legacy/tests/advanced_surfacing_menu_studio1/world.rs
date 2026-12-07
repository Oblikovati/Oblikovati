// SPDX-License-Identifier: GPL-2.0-only
//! Shared Cucumber World backed directly by `DesktopOwner` and real
//! `oblikovati_model::surfacing::studio` state for M49 Wave 11-C Studio Menu
//! (Part 1) BDD scenarios (#4260, #4261).

use super::harness::{MenuStudioOwner, new_part_owner};
use crate::files::MemoryDocumentFiles;
use oblikovati_viewport::ViewportScene;

#[derive(cucumber::World)]
pub(super) struct MenuStudio1World {
    pub owner: MenuStudioOwner,
    pub files: MemoryDocumentFiles,
    pub last_scene: Option<ViewportScene>,
}

impl std::fmt::Debug for MenuStudio1World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ws = self.owner.studio_workspace();
        f.debug_struct("MenuStudio1World")
            .field("layers", &self.owner.studio_shell().layers.len())
            .field("objects", &ws.display.objects.len())
            .field("active_theme", &ws.preferences.active_theme)
            .field("active_workspace", &ws.preferences.active_workspace)
            .finish()
    }
}

impl Default for MenuStudio1World {
    fn default() -> Self {
        let (owner, files) = new_part_owner();
        Self {
            owner,
            files,
            last_scene: None,
        }
    }
}
