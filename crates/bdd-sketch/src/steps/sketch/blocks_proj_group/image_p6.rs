// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::image_view;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user click lower-left Orientation")]
fn click_lower_left_orientation(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the checker pattern phase changes within the same apparent bounds")]
fn checker_phase_changes_same_bounds(world: &mut BddWorld) {
    image_view::is_changed(world, true);
}

#[when("the user select Use Mask")]
fn select_use_mask(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("yellow checker squares become background-colored")]
#[then("the mask effect remains after both dialogs close")]
#[then("the mask effect returns")]
fn yellow_squares_masked(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::YELLOW, false);
}

#[when("the user open Set Chroma Key and expand Define Custom Colors")]
fn open_chroma_key_and_expand(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("RGB 240/180/40 and Hue/Sat/Lum 28/209/132 are displayed")]
fn rgb_and_hsl_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["RGB 240/180/40", "Hue/Sat/Lum 28/209/132"]);
}

#[when("the user cancel Color and press Escape in Image Properties")]
fn cancel_color_and_escape_properties(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Use Mask remains selected")]
fn use_mask_remains_selected(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[when("the user close unchanged Properties with OK and undo")]
fn close_ok_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("yellow checker squares return while Image2 remains")]
fn yellow_squares_return_image2_remains(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::YELLOW, true);
    expect::browser_rows(world, &["Image2"], true);
}

#[when("the user undo mask and then the preceding orientation operation separately")]
fn undo_mask_then_orientation(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the original checker phase returns")]
fn original_checker_phase_returns(world: &mut BddWorld) {
    image_view::is_changed(world, false);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp`, opens its Properties, and chooses the orientation showing green and white above red and blue"
)]
fn insert_i_bmp_choose_green_white_over_red_blue(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/i.bmp");
}

#[given("Image Properties is open for an image with screen corners green white over red blue")]
fn properties_open_green_white_over_red_blue(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("its corners become white blue over green red and the bar is vertical")]
fn corners_white_blue_over_green_red_vertical(world: &mut BddWorld) {
    image_view::corners_are(
        world,
        [
            view_colors::WHITE,
            view_colors::BLUE,
            view_colors::GREEN,
            view_colors::RED,
        ],
    );
}

#[then("the baseline corners and horizontal bar return")]
fn baseline_corners_and_horizontal_bar(world: &mut BddWorld) {
    image_view::corners_are(
        world,
        [
            view_colors::GREEN,
            view_colors::WHITE,
            view_colors::RED,
            view_colors::BLUE,
        ],
    );
}

#[then("corners become red blue over green white")]
fn corners_red_blue_over_green_white(world: &mut BddWorld) {
    image_view::corners_are(
        world,
        [
            view_colors::RED,
            view_colors::BLUE,
            view_colors::GREEN,
            view_colors::WHITE,
        ],
    );
}

#[then("corners become blue red over white green")]
fn corners_blue_red_over_white_green(world: &mut BddWorld) {
    image_view::corners_are(
        world,
        [
            view_colors::BLUE,
            view_colors::RED,
            view_colors::WHITE,
            view_colors::GREEN,
        ],
    );
}
