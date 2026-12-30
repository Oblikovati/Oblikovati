// SPDX-License-Identifier: GPL-2.0-only
//! Delete of the selected points, curves, and dimensions of the open 3D sketch (#4430).

use crate::runtime::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

/// The menus of a 3D sketch use this command; the Delete action of the window is for 2D sketches.
pub(in crate::runtime) const DELETE_IN_SPATIAL_SKETCH: &str = "Sketch3D.Delete";

const DELETABLE: [&str; 3] = ["entity:", "point:", "occurrence:dim:"];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Delete the selection as one step of Undo.
    pub(in crate::runtime) fn delete_spatial_selection(&mut self) -> Result<(), String> {
        let items = self.selected_model_items().iter();
        let ids: BTreeSet<u64> = items.filter_map(|item| deletable_id(item)).collect();
        if ids.is_empty() {
            return Err("Delete: expected a selected point, curve, or dimension".into());
        }
        let deleted = self.workspace.delete_spatial_entities(&ids);
        deleted.map_err(|cause| cause.to_string())?;
        self.frame.spatial_pick = None;
        self.clear_model_items();
        self.sync_display_from_workspace()?;
        self.status_message = match ids.len() {
            1 => "Deleted 1 sketch entity".into(),
            count => format!("Deleted {count} sketch entities"),
        };
        Ok(())
    }
}

fn deletable_id(item: &str) -> Option<u64> {
    let mut texts = DELETABLE.iter().filter_map(|kind| item.strip_prefix(kind));
    texts.next()?.parse().ok()
}
