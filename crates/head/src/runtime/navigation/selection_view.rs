// SPDX-License-Identifier: GPL-2.0-only
//! Views of the selected items: Zoom Selected, View Face, and the lock of the orientation control.

use super::{DesktopRuntime, camera_math::plane_along_edge};
use oblikovati_command_core::SelectorKind;
use oblikovati_gui::{GuiCommandState, GuiShellAction};
use oblikovati_viewport::ViewportPlaneFrame;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// `None` when the action does not change the view of the selection.
    pub(in crate::runtime) fn selection_view_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        match action {
            GuiShellAction::LookAtSelection => Some(self.look_at_selection()),
            GuiShellAction::SetOrientationSelectionLock(locked) => Some(self.lock_view(*locked)),
            _ => None,
        }
    }

    pub(super) fn zoom_selected(&mut self) -> Result<(), String> {
        let items = self.selected_model_items().to_vec();
        self.zoom_items(&items)
    }

    /// Show the face at a pixel; the selection stays as it is.
    pub(super) fn zoom_face_at(&mut self, pixel: [i32; 2]) -> Result<(), String> {
        let face = self.item_at(SelectorKind::Face, pixel)?;
        let face = face.ok_or("Zoom: there is no face at this position")?;
        self.zoom_items(&[face])
    }

    fn zoom_items(&mut self, items: &[String]) -> Result<(), String> {
        let points = self.outline_points(items)?;
        self.remember_view();
        self.fit_points(points);
        Ok(())
    }

    /// Turn the view to the plane of the open sketch, or of the one selected item. A straight edge
    /// is then level on the screen.
    fn look_at_selection(&mut self) -> Result<(), String> {
        if self.frame.in_sketch {
            let plane = self.edited_sketch_plane()?;
            return self.face_plane(plane);
        }
        let [item] = self.selected_model_items() else {
            return Err("View Face: select one flat face, work plane, sketch, or edge".into());
        };
        let item = item.clone();
        let [origin, x_axis, y_axis] = self.view_axes_of(&item)?;
        self.face_plane(ViewportPlaneFrame::new(origin, x_axis, y_axis)?)?;
        let points = self.outline_points(&[item])?;
        self.fit_points(points);
        Ok(())
    }

    fn view_axes_of(&mut self, item: &str) -> Result<[[f64; 3]; 3], String> {
        if !item.starts_with("edge:") {
            let axes = self.workspace.item_axes(item);
            return axes.map_err(|cause| cause.to_string());
        }
        let outline = self.workspace.item_outline(item);
        let outline = outline.map_err(|cause| cause.to_string())?;
        let straight = <[[[f64; 3]; 2]; 1]>::try_from(outline).ok();
        let camera = self.workspace.camera();
        straight
            .and_then(|[ends]| plane_along_edge(camera, ends))
            .ok_or_else(|| "View Face: the edge is curved; select a straight edge".into())
    }

    /// While the lock is on, each turn of the orientation control shows the locked items.
    fn lock_view(&mut self, locked: bool) -> Result<(), String> {
        let items = match locked {
            true => self.selected_model_items().to_vec(),
            false => Vec::new(),
        };
        if locked {
            self.outline_points(&items)?;
        }
        self.frame.navigation.locked = items;
        Ok(())
    }

    /// True when the lock had items to show; an item that is gone ends the lock.
    pub(super) fn show_locked_items(&mut self) -> bool {
        let items = std::mem::take(&mut self.frame.navigation.locked);
        if items.is_empty() {
            return false;
        }
        match self.outline_points(&items) {
            Ok(points) => {
                self.frame.navigation.locked = items;
                self.fit_points(points);
                true
            }
            Err(cause) => {
                self.status_message = format!("The view is not locked now: {cause}");
                false
            }
        }
    }

    fn outline_points(&mut self, items: &[String]) -> Result<Vec<[f64; 3]>, String> {
        let mut points = Vec::new();
        for item in items {
            let outline = self.workspace.item_outline(item);
            points.extend(outline.map_err(|cause| cause.to_string())?.concat());
        }
        if points.is_empty() {
            return Err("Select an item in the model first".into());
        }
        Ok(points)
    }

    pub(in crate::runtime) fn apply_selection_view(&self, commands: &mut GuiCommandState) {
        let items = self.selected_model_items();
        let flat = ["face:", "plane/", "origin/plane/", "sketch:", "edge:"];
        let is_flat = |item: &String| flat.iter().any(|kind| item.starts_with(kind));
        commands.look_at_available =
            self.frame.in_sketch || matches!(items, [only] if is_flat(only));
        commands.orientation_selection_available = !items.is_empty();
        commands.orientation_selection_locked = !self.frame.navigation.locked.is_empty();
    }
}
