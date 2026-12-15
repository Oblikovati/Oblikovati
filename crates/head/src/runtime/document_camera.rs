// SPDX-License-Identifier: GPL-2.0-only
//! Document open/save shell actions and viewport camera synchronization on [`DesktopRuntime`].

use super::{DesktopRuntime, scene_upload};
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn apply_display_snapshot(&mut self, snapshot: Option<WorkspaceDisplaySnapshot>) {
        match snapshot {
            Some(snapshot) => self.apply_loaded_display_snapshot(&snapshot),
            None => self.reset_empty_display_scene(),
        }
    }

    fn reset_empty_display_scene(&mut self) {
        self.current_scene = scene_upload::empty_viewport_scene();
        self.browser_rows.clear();
        self.window_title = "Oblikovati".into();
        self.scene_dirty = true;
    }

    fn apply_loaded_display_snapshot(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        self.current_scene = scene_upload::build_viewport_scene(snapshot);
        self.browser_rows = scene_upload::build_browser_rows(&snapshot.browser_features);
        self.window_title = format!("{} - Oblikovati", snapshot.title);
        self.scene_dirty = true;
    }

    pub(super) fn sync_camera_from_workspace(&mut self) {
        let next_cam = scene_upload::build_viewport_camera(self.workspace.camera());
        if next_cam != self.current_camera {
            self.current_camera = next_cam;
            self.camera_dirty = true;
        }
    }
}
