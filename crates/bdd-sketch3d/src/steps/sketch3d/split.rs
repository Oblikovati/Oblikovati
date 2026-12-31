// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Split (`features/sketch3d/split`) (#4303).

use crate::{
    steps::{
        drawing::frame_probe::{RgbaImage, capture_place, red_pixels, rgb_at},
        expect,
        sketch3d::{
            arc::live::tap_key_checked,
            shared_live::{assert_accessible_contains, ensure_active_sketch3d},
        },
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user hovers over Split in the 3D Sketch ribbon's Modify panel")]
fn when_hover_split_in_modify_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    world
        .hover_widget("Split")
        .expect("hover Split ribbon button");
}

#[then("the tooltip says curve entities split into two or more sections")]
fn then_tooltip_says_split_into_sections(world: &mut BddWorld) {
    assert_accessible_contains(world, "two or more sections");
}

#[then(
    "the tooltip says that in a 3D sketch curves split to an intersection with a face, work plane, or surface"
)]
fn then_tooltip_says_3d_intersection_targets(world: &mut BddWorld) {
    assert_accessible_contains(world, "face, work plane, or surface");
}

#[then(
    "the illustration shows a red curve crossing wireframe geometry at a highlighted split point"
)]
fn then_tooltip_illustration_shows_red_curve_and_split_point(world: &mut BddWorld) {
    let picture = world.find_widget(PICTURE).expect("picture of the tooltip");
    let place = picture.bounds.expect("area of the picture");
    let (img, [x, y, width, height]) = capture_place(world, place);
    let part = |column: i32| [x + column * width / 5, y, width / 5, height];
    for column in [0, 1, 3, 4] {
        let red = red_pixels(&img, part(column));
        assert!(
            red >= MIN_CURVE,
            "red curve in part {column}: got {red} pixels"
        );
    }
    let middle = rgb_at(&img, x + width / 2, y + height / 2).expect("middle of the picture");
    assert!(
        is_yellow(middle),
        "split point: expected yellow, got {middle:?}"
    );
    let gray = gray_pixels(&img, part(2));
    assert!(gray >= height as usize, "wireframe: got {gray} gray pixels");
    f1_opens_the_help(world);
}

/// The footer of the tooltip promises more help with F1, and Escape goes back to the tooltip.
fn f1_opens_the_help(world: &mut BddWorld) {
    expect::panel_open(world, &[HELP], false);
    tap_key_checked(world, "F1");
    expect::panel_open(world, &[HELP], true);
    assert_accessible_contains(world, "two or more sections");
    tap_key_checked(world, "Escape");
    expect::panel_open(world, &[HELP], false);
}

const HELP: &str = "Split Help";

/// A part of the picture has at least this many red pixels where the curve goes through it.
const MIN_CURVE: usize = 60;
const PICTURE: &str = "Split illustration";

fn is_yellow([red, green, blue]: [u8; 3]) -> bool {
    red > 200 && green > 150 && blue < 100
}

/// The pixels of a gray line that is much lighter than the background of a dark window.
fn gray_pixels(img: &RgbaImage, [x, y, width, height]: [i32; 4]) -> usize {
    let places = (y..y + height).flat_map(|row| (x..x + width).map(move |column| (column, row)));
    let colors = places.filter_map(|(column, row)| rgb_at(img, column, row));
    let is_gray = |[red, _, blue]: &[u8; 3]| (100..190).contains(red) && blue.abs_diff(*red) < 40;
    colors.filter(is_gray).count()
}

#[cfg(test)]
mod tests {
    use super::is_yellow;

    #[test]
    fn the_red_curve_is_not_the_split_point() {
        assert!(is_yellow([255, 217, 26]));
        assert!(!is_yellow([230, 41, 36]));
    }
}
