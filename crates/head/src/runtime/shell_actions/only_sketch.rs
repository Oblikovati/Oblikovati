// SPDX-License-Identifier: GPL-2.0-only
//! Hide Others and Show All in the menu of the open sketch (#4430).
//!
//! The view shows only the open sketch. The document does not change, thus Show All brings back
//! the view as it was, and an object that the user made invisible before stays invisible.

use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Hide or show the surroundings of the open sketch; `None` for each other action.
    pub(in crate::runtime) fn only_sketch_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::ShowOnlySketch(only) = action else {
            return None;
        };
        self.frame.only_sketch = self.frame.edited_sketch.filter(|_| *only);
        Some(self.sync_display_from_workspace().map(drop))
    }

    /// The end of the sketch edit shows the model again.
    pub(in crate::runtime) fn shows_only_sketch(&self) -> bool {
        self.frame.in_sketch
            && self.frame.only_sketch.is_some()
            && self.frame.only_sketch == self.frame.edited_sketch
    }

    pub(in crate::runtime) fn only_sketch_rows(&self) -> [GuiViewportMenuRow; 2] {
        let only = self.shows_only_sketch();
        [("Hide Others", true), ("Show All", false)].map(|(label, hides)| GuiViewportMenuRow {
            enabled: only != hides,
            ..GuiViewportMenuRow::new(label, GuiShellAction::ShowOnlySketch(hides))
        })
    }

    /// Take the surroundings of the open sketch out of the scene.
    pub(in crate::runtime) fn leave_only_sketch(&mut self, scene: &mut WorkspaceDisplaySnapshot) {
        let only = self.shows_only_sketch();
        if !only {
            self.frame.only_sketch = None;
        } else {
            scene.faces.clear();
            scene.surroundings.clear();
        }
        let sketch = self.frame.only_sketch.map(|open| open.sketch.0);
        self.frame.sketches.show_only(sketch);
    }
}
