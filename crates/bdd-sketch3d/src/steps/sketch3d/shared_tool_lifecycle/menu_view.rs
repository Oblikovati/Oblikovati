// SPDX-License-Identifier: GPL-2.0-only
//! Room for the menu of a right click in a 3D sketch (#4430). The menu stays in the window, thus it
//! moves up over the items when the click is in the lower half of the window.

use crate::steps::camera_view::{Pixel, Space, cross, unit};
use crate::steps::sketch3d::constraint_ops::set_camera_view;
use crate::steps::sketch3d::equation_curve::body::pixel_of;
use crate::steps::sketch3d::shared_live::viewport_offset;
use crate::world::BddWorld;
use oblikovati_api::wire::CameraView;

/// Half of the width of the menu with its border, in pixels.
const MENU_HALF: f64 = 234.0;
/// The menu with its rows is at least this high, in pixels.
const MENU_HEIGHT: f64 = 410.0;
/// The center of the directions of the menu is this far below its top, in pixels.
const TO_CENTER: f64 = 52.0;
/// A line that goes this far to each side of the click has its ends beside the menu, in pixels.
const LINE_HALF: f64 = 265.0;
/// The click on such a line is this far below the middle of the window, in pixels. An item high above
/// a single line is then below the ribbon.
const BELOW_ITEM: f64 = 290.0;
/// Two lines need less room above, and a dimension below them stays above the status bar.
const ABOVE_DIMENSION: f64 = 230.0;
/// Two places below the items of each scenario: on the right, and on the left.
const EMPTY: [[i16; 2]; 2] = [[300, 200], [-310, 200]];
/// The place in the scenario state for the eye of the near view.
const NEAR_LINE_EYE: &str = "menu_view_eye";

/// The empty place whose menu covers the fewest of the `items`, in centimeters.
///
/// # Example
/// `menu_view::empty_place(world, &[[3.0, 0.0, 0.0]])`
pub(super) fn empty_place(world: &BddWorld, items: &[Space]) -> [i16; 2] {
    let window = world.window_bounds().expect("bounds of the window");
    let bottom = f64::from(window[1]) + f64::from(window[3]);
    let items = items.iter().map(|item| pixel_of(world, *item));
    let items: Vec<Pixel> = items.map(|at| at.map(f64::from)).collect();
    let places = EMPTY.map(|[right, down]| viewport_offset(world, right, down));
    let hidden = |at: &[i16; 2]| {
        let covered = items.iter();
        let covered = covered.filter(|item| covers(at.map(f64::from), bottom, **item));
        covered.count()
    };
    let best = places.into_iter().min_by_key(hidden);
    best.expect("two empty places")
}

/// The menu of a right click at the first pixel covers the last one.
fn covers([x, y]: Pixel, bottom: f64, [across, down]: Pixel) -> bool {
    let top = (y - TO_CENTER).min(bottom - MENU_HEIGHT);
    (across - x).abs() <= MENU_HALF && down >= top
}

/// Look at the line from `start` to `end` from so near that a menu at its middle does not cover
/// its ends. The direction of the view stays. `is_single` tells that the sketch has no other line.
///
/// # Example
/// `menu_view::look_at_line(world, [[0.0; 3], [3.0, 0.0, 0.0]], true)`
pub(super) fn look_at_line(world: &mut BddWorld, line: [Space; 2], is_single: bool) {
    let [start, end] = line.map(|at| pixel_of(world, at).map(f64::from));
    let half = (end[0] - start[0]).abs() * 0.5;
    if half >= LINE_HALF {
        return;
    }
    let window = world.window_bounds().expect("bounds of the window");
    let camera = world.client().expect("wire client").view().camera();
    let camera = camera.expect("view.getCamera");
    let middle = (start[0] + end[0]) * 0.5;
    let across = middle - f64::from(window[0]) - f64::from(window[2]) * 0.5;
    let near = Near {
        zoom: LINE_HALF / half,
        across,
        down: if is_single {
            BELOW_ITEM
        } else {
            ABOVE_DIMENSION
        },
        height: f64::from(window[3]),
    };
    let [eye, target] = near.view(&camera, line);
    let text = serde_json::to_string(&eye).expect("eye as JSON");
    world.sketch.kv.insert(NEAR_LINE_EYE.into(), text);
    set_camera_view(world, eye, target, "aim-near-line");
}

/// The eye of the last view from [`look_at_line`].
///
/// # Example
/// `menu_view::near_eye(world)`
pub(super) fn near_eye(world: &BddWorld) -> Option<Space> {
    let text = world.sketch.kv.get(NEAR_LINE_EYE)?;
    serde_json::from_str(text).ok()
}

/// A view that is `zoom` times nearer and has the middle of a line at a place of the window.
struct Near {
    zoom: f64,
    /// The place of the middle to the right of the middle of the window, in pixels.
    across: f64,
    /// The place of the middle below the middle of the window, in pixels.
    down: f64,
    /// The height of the window, in pixels.
    height: f64,
}

impl Near {
    fn view(&self, camera: &CameraView, [start, end]: [Space; 2]) -> [Space; 2] {
        let from = [camera.eye.x, camera.eye.y, camera.eye.z];
        let to = [camera.target.x, camera.target.y, camera.target.z];
        let back: Space = std::array::from_fn(|i| (from[i] - to[i]) / self.zoom);
        let forward = unit(back.map(|part| -part), "view direction").expect("a camera");
        let up = [camera.up.x, camera.up.y, camera.up.z];
        let right = unit(cross(forward, up), "right of the camera").expect("a camera");
        let up = cross(right, forward);
        let distance = back.iter().map(|part| part * part).sum::<f64>().sqrt();
        let pixel = 2.0 * distance * (camera.fov * 0.5).tan() / self.height;
        let target: Space = std::array::from_fn(|i| {
            let middle = (start[i] + end[i]) * 0.5;
            middle + (up[i] * self.down - right[i] * self.across) * pixel
        });
        [std::array::from_fn(|i| target[i] + back[i]), target]
    }
}

#[cfg(test)]
mod tests {
    use super::{Near, covers};
    use crate::steps::camera_view::ScreenCamera;
    use oblikovati_api::{
        types::{ORTHOGRAPHIC_PROJECTION, Point, Vector},
        wire::CameraView,
    };

    fn camera(eye: [f64; 3], target: [f64; 3]) -> CameraView {
        let at = |[x, y, z]: [f64; 3]| Point { x, y, z };
        let up = Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        };
        CameraView {
            eye: at(eye),
            target: at(target),
            up,
            fov: 0.8,
            projection: ORTHOGRAPHIC_PROJECTION,
        }
    }

    #[test]
    fn a_menu_near_the_bottom_covers_items_above_the_click() {
        assert!(covers([500.0, 850.0], 1000.0, [600.0, 600.0]));
        assert!(!covers([500.0, 850.0], 1000.0, [600.0, 500.0]));
        assert!(!covers([500.0, 850.0], 1000.0, [800.0, 600.0]));
    }

    #[test]
    fn the_near_view_has_the_line_at_its_place_and_larger() {
        let line = [[0.0; 3], [3.0, 0.0, 0.0]];
        let window = [0, 0, 1000, 800];
        let near = Near {
            zoom: 1.5,
            across: 40.0,
            down: 230.0,
            height: 800.0,
        };
        let far = camera([3.7, -4.0, 5.7], [1.0; 3]);
        let [eye, target] = near.view(&far, line);
        let span = |camera: &CameraView| {
            let screen = ScreenCamera::new(camera, window).expect("a camera");
            let ends = line.map(|at| screen.pixel(at).expect("a place"));
            (ends[1][0] - ends[0][0], (ends[0][1] + ends[1][1]) * 0.5)
        };
        let (wide, down) = span(&camera(eye, target));
        assert!((wide / span(&far).0 - 1.5).abs() < 1e-9);
        assert!((down - 400.0 - near.down).abs() < 1e-9, "{down}");
    }
}
