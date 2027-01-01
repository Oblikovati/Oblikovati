// SPDX-License-Identifier: GPL-2.0-only
//! The cameras of a document as icons in the view: the place of the eye and the frame that the
//! camera sees (#4405). A click on a line picks the camera.

use crate::runtime::{
    DesktopRuntime,
    object_looks::{distance_to_line, shown_kinds::ShownKind},
    shell_actions::requests::WireRequest,
};
use oblikovati_api::wire::{METHOD_VIEWS_DELETE_NAMED, NamedViewRefArgs};
use oblikovati_foundation::{NamedViewCamera, NamedViews};
use oblikovati_workspace::DocumentFiles;

/// The start of the text of a selected camera; its name follows.
pub(in crate::runtime) const CAMERA: &str = "camera/";
/// The size of an icon as a part of the distance from the eye to the target.
const DEPTH: f64 = 0.1;
/// Half of the height of the frame as a part of the depth. A wide view does not get a large icon.
const MOST_HALF_HEIGHT: f64 = 0.4;
const ASPECT: f64 = 4.0 / 3.0;
/// How far from a line a click still takes the icon.
const PICK_RADIUS_PIXELS: f64 = 5.0;

type Segments = Vec<[[f64; 3]; 2]>;

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

fn length(a: [f64; 3]) -> f64 {
    a.iter().map(|part| part * part).sum::<f64>().sqrt()
}

/// The vector `a` with the length `size`; `None` when it has no direction.
fn sized(a: [f64; 3], size: f64) -> Option<[f64; 3]> {
    let now = length(a);
    (now > 0.0).then(|| a.map(|part| part * size / now))
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn depth_of(camera: &NamedViewCamera) -> f64 {
    DEPTH * length(minus(camera.target, camera.eye))
}

/// Four lines from the eye to the frame, the frame, and a mark on its upper side. There are none
/// when the camera looks along its up direction.
fn icon_lines(camera: &NamedViewCamera) -> Segments {
    let depth = depth_of(camera);
    let half = depth * (camera.fov / 2.0).tan().clamp(0.0, MOST_HALF_HEIGHT);
    let forward = minus(camera.target, camera.eye);
    let axes = sized(forward, depth).zip(sized(cross(forward, camera.up), half * ASPECT));
    let axes =
        axes.and_then(|(ahead, right)| Some((ahead, right, sized(cross(right, ahead), half)?)));
    let Some((ahead, right, up)) = axes else {
        return Vec::new();
    };
    let at = |x: f64, y: f64| {
        std::array::from_fn(|i| camera.eye[i] + ahead[i] + x * right[i] + y * up[i])
    };
    let corners = [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)];
    let sides = (0..4).map(|i| [corners[i], corners[(i + 1) % 4]]);
    let mark = [[corners[3], at(0.0, 1.6)], [at(0.0, 1.6), corners[2]]];
    let rays = corners.map(|corner| [camera.eye, corner]);
    sides.chain(mark).chain(rays).collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The cameras whose icon `window` shows. The icon around the eye of the view itself would only
    /// be a frame in front of the model.
    fn cameras_in(&self, window: u64) -> Vec<(String, Segments)> {
        let is_hidden =
            self.frame.in_sketch || self.hidden_in(window).contains(&ShownKind::Cameras);
        let view = self.workspace.window_view(window);
        let Some(eye) = view.ok().filter(|_| !is_hidden).map(|view| view.0.eye) else {
            return Vec::new();
        };
        let cameras = self.workspace.document_cameras().into_iter();
        let cameras = cameras.flat_map(NamedViews::entries);
        let seen = cameras.filter(|(_, it)| length(minus(it.eye, eye)) > depth_of(it));
        seen.map(|(name, it)| (format!("{CAMERA}{name}"), icon_lines(&it)))
            .collect()
    }

    pub(in crate::runtime) fn camera_lines_in(&self, window: u64) -> Segments {
        let cameras = self.cameras_in(window).into_iter();
        cameras.flat_map(|(_, lines)| lines).collect()
    }

    /// The lines of the selected camera `item`; the selection draws them in its color.
    pub(in crate::runtime) fn camera_outline(&self, item: &str) -> Segments {
        let window = self.front_window_id().unwrap_or_default();
        let mut cameras = self.cameras_in(window).into_iter();
        let found = cameras.find(|(name, _)| name == item);
        found.map_or_else(Vec::new, |(_, lines)| lines)
    }

    /// The camera whose icon has a line at the pixel.
    pub(in crate::runtime) fn camera_at(&self, pixel: [i32; 2]) -> Option<String> {
        let cameras = self.cameras_in(self.front_window_id()?).into_iter();
        let gaps = cameras.map(|(item, lines)| (self.gap_to_icon(pixel, &lines), item));
        let nearest = gaps.min_by(|a, b| a.0.total_cmp(&b.0));
        let nearest = nearest.filter(|(gap, _)| *gap <= PICK_RADIUS_PIXELS);
        nearest.map(|(_, item)| item)
    }

    fn gap_to_icon(&self, pixel: [i32; 2], lines: &Segments) -> f64 {
        let ends = lines.iter().filter_map(|[from, to]| {
            let ends = [self.badge_pixel(*from)?, self.badge_pixel(*to)?];
            Some(distance_to_line(pixel, ends))
        });
        ends.fold(f64::INFINITY, f64::min)
    }

    /// Delete the picked cameras; `false` when no camera is picked.
    pub(in crate::runtime) fn delete_picked_cameras(&mut self) -> Result<bool, String> {
        let known = self.workspace.camera_names();
        let items = self.selected_model_items().iter();
        let picked = items.filter_map(|item| item.strip_prefix(CAMERA).map(String::from));
        let picked: Vec<_> = picked.filter(|name| known.contains(name)).collect();
        if picked.is_empty() {
            return Ok(false);
        }
        let left = picked
            .iter()
            .map(|name| format!("{CAMERA}{name}"))
            .collect();
        self.in_one_step("Delete Camera", |rt| {
            picked.iter().try_for_each(|name| rt.delete_camera(name))
        })?;
        self.leave_model_items(&left);
        self.status_message = format!("{} cameras deleted", picked.len());
        Ok(true)
    }

    fn delete_camera(&mut self, name: &str) -> Result<(), String> {
        let args = NamedViewRefArgs {
            document: 0,
            name: name.to_owned(),
        };
        self.run_request(&WireRequest::new(METHOD_VIEWS_DELETE_NAMED, &args)?)
    }
}

#[cfg(test)]
#[path = "camera_icons_tests.rs"]
mod tests;
