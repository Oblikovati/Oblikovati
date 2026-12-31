// SPDX-License-Identifier: GPL-2.0-only
//! Finds in the picture of the view if a flat panel is drawn. The wire reports only the own state
//! of a surface, and not that a hidden layer hides it (#4405).

use super::collections::body_box;
use crate::{
    steps::{
        advanced_surfacing::geometry_probe::Point3, camera_view::ScreenCamera,
        drawing::frame_probe::pictures_at,
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::{
    types::{Point, Vector},
    wire::SetCameraArgs,
};
use std::time::Duration;

/// Distance in cm along X from the centre of a panel of 10 cm to the empty space beside it.
const BESIDE_CM: f64 = 7.5;
/// Height in cm of the camera, from which a panel and the space beside it are in the view.
const CAMERA_CM: f64 = 40.0;
/// Width and height in pixels of an area that is compared.
const AREA: i16 = 8;
/// Smallest difference in one colour channel between a panel and the background.
const CONTRAST: u8 = 12;

/// Look straight down at the place `at` of the XY plane.
///
/// # Example
/// `look_down_at(world, [5.0, 5.0, 0.0]);`
pub(crate) fn look_down_at(world: &BddWorld, [x, y, z]: Point3) {
    let client = world.client().expect("wire client");
    let camera = SetCameraArgs {
        eye: Point {
            x,
            y,
            z: z + CAMERA_CM,
        },
        target: Point { x, y, z },
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    let view = client.view();
    view.set_camera(&camera)
        .unwrap_or_else(|e| panic!("view.setCamera({camera:?}): {e}"));
}

/// The pixel of the screen where the camera shows the place `at` of the model.
///
/// # Example
/// `let [x, y] = pixel_of(world, [5.0, 5.0, 0.0]);`
pub(crate) fn pixel_of(world: &BddWorld, at: Point3) -> [i16; 2] {
    let window = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window")
        .bounds;
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.camera");
    let camera = ScreenCamera::new(&camera, window).expect("screen camera");
    let pixel = camera
        .pixel(at)
        .unwrap_or_else(|| panic!("{at:?}: expected it in the view"));
    pixel.map(|value| value.round() as i16)
}

/// The area of the screen around the place `at` of the model.
pub(crate) fn area_at(world: &BddWorld, at: Point3) -> [i16; 4] {
    let [x, y] = pixel_of(world, at).map(|value| value - AREA / 2);
    [x, y, AREA, AREA]
}

fn differs([a, b]: [[u8; 3]; 2]) -> bool {
    a.iter().zip(b).any(|(a, b)| a.abs_diff(b) >= CONTRAST)
}

/// The view shows the flat panel `name` when `drawn`, and the background in its place when not.
///
/// # Example
/// `assert_drawn(world, "HoodPanel1", false);`
pub(crate) fn assert_drawn(world: &mut BddWorld, name: &str, drawn: bool) {
    let [low, high] = body_box(world, name);
    let centre: Point3 = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    assert_drawn_around(world, centre, drawn);
}

/// The view shows something at `centre` when `drawn`, and the background there when not. The space
/// 7.5 cm before it along X must be empty.
///
/// # Example
/// `assert_drawn_around(world, [7.0, -8.0, 0.0], true);`
pub(crate) fn assert_drawn_around(world: &mut BddWorld, centre: Point3, drawn: bool) {
    look_down_at(world, centre);
    let beside = [centre[0] - BESIDE_CM, centre[1], centre[2]];
    let places = [centre, beside].map(|at| area_at(world, at));
    let mut read = [[0; 3]; 2];
    // The picture follows a change of the model with a delay.
    let agrees = wait_for(Duration::from_secs(5), || {
        let pictures = pictures_at(world, &places, 1);
        read = [pictures[0][0], pictures[1][0]];
        (differs(read) == drawn).then_some(())
    });
    assert!(
        agrees.is_some(),
        "{centre:?} cm: expected drawn = {drawn}, got the colours {read:?}"
    );
}

/// Click the centre of the flat panel `name` in the view.
///
/// # Example
/// `click_panel(world, "HoodPanel1");`
pub(crate) fn click_panel(world: &mut BddWorld, name: &str) {
    let [low, high] = body_box(world, name);
    let centre: Point3 = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    look_down_at(world, centre);
    click_place(world, centre);
}

/// Click the place `at` of the model, as the camera shows it now.
///
/// # Example
/// `click_place(world, [4.0, 3.0, 0.0]);`
pub(crate) fn click_place(world: &mut BddWorld, at: Point3) {
    let place = pixel_of(world, at);
    let clicked = world.click_at(place);
    clicked.unwrap_or_else(|e| panic!("click {at:?} cm at {place:?}: {e}"));
    // The application reads the click in a later frame.
    std::thread::sleep(Duration::from_millis(500));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_difference_is_the_same_background() {
        assert!(!differs([[40, 40, 44], [42, 41, 44]]));
        assert!(differs([[40, 40, 44], [90, 92, 96]]));
    }
}
