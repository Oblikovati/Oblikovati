// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::image_tool::{self, LOWER_RIGHT};
use super::ops;
use crate::steps::expect;
use crate::steps::shell::live_controls::click;
use crate::steps::sketch::image_view;
use crate::steps::sketch::view_colors::{self, Color};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The yellow of the scenarios is the orange of the file.
fn orange_is_shown(world: &mut BddWorld, shown: bool) {
    let area = image_tool::area_at(world, LOWER_RIGHT);
    view_colors::area_shows(world, area, image_view::ORANGE, shown);
}

fn corners_are(world: &mut BddWorld, wanted: [Color; 4]) {
    let area = image_tool::area_at(world, LOWER_RIGHT);
    image_view::corners_are(world, area, wanted);
}

#[when("the user click lower-left Orientation")]
fn click_lower_left_orientation(world: &mut BddWorld) {
    click(world, "button", "Flip Vertical");
}

#[then("the checker pattern phase changes within the same apparent bounds")]
fn checker_phase_changes_same_bounds(world: &mut BddWorld) {
    let area = image_tool::area_at(world, LOWER_RIGHT);
    image_view::is_changed(world, area, true);
}

#[when("the user select Use Mask")]
fn select_use_mask(world: &mut BddWorld) {
    click(world, "radio button", "Use Mask");
    expect::radio_chosen(world, "Use Mask");
}

#[then("yellow checker squares become background-colored")]
#[then("the mask effect remains after both dialogs close")]
#[then("the mask effect returns")]
fn yellow_squares_masked(world: &mut BddWorld) {
    orange_is_shown(world, false);
}

#[when("the user open Set Chroma Key and expand Define Custom Colors")]
fn open_chroma_key_and_expand(world: &mut BddWorld) {
    click(world, "button", "Set Chroma Key");
    click(world, "button", "Define Custom Colors");
}

#[then("RGB 240/180/40 and Hue/Sat/Lum 28/209/132 are displayed")]
fn rgb_and_hsl_displayed(world: &mut BddWorld) {
    let values = [
        ("Red", "240"),
        ("Green", "180"),
        ("Blue", "40"),
        ("Hue", "28"),
        ("Saturation", "209"),
        ("Luminance", "132"),
    ];
    for (field, value) in values {
        expect::field_value(world, field, value);
    }
}

#[when("the user cancel Color and press Escape in Image Properties")]
fn cancel_color_and_escape_properties(world: &mut BddWorld) {
    click(world, "button", "Cancel");
    expect::panel_open(world, &["Color"], false);
    ops::tap_key(world, "Escape");
    expect::panel_open(world, &[image_tool::PROPERTIES], false);
}

#[then("Use Mask remains selected")]
fn use_mask_remains_selected(world: &mut BddWorld) {
    expect::radio_chosen(world, "Use Mask");
}

#[when("the user close unchanged Properties with OK and undo")]
fn close_ok_and_undo(world: &mut BddWorld) {
    click(world, "button", "OK");
    expect::panel_open(world, &[image_tool::PROPERTIES], false);
    ops::undo_step(world);
}

#[then("yellow checker squares return while Image2 remains")]
fn yellow_squares_return_image2_remains(world: &mut BddWorld) {
    orange_is_shown(world, true);
    expect::browser_rows(world, &["Image2"], true);
}

#[when("the user undo mask and then the preceding orientation operation separately")]
fn undo_mask_then_orientation(world: &mut BddWorld) {
    ops::undo_step(world);
    orange_is_shown(world, true);
    ops::undo_step(world);
}

#[then("the original checker phase returns")]
fn original_checker_phase_returns(world: &mut BddWorld) {
    let area = image_tool::area_at(world, LOWER_RIGHT);
    image_view::is_changed(world, area, false);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp`, opens its Properties, and chooses the orientation showing green and white above red and blue"
)]
fn insert_i_bmp_choose_green_white_over_red_blue(world: &mut BddWorld) {
    image_tool::insert(world, ("i.bmp", false), LOWER_RIGHT, "Image1");
    image_tool::open_properties(world, "Image1");
    click(world, "button", "Rotate Left");
}

#[given("Image Properties is open for an image with screen corners green white over red blue")]
fn properties_open_green_white_over_red_blue(world: &mut BddWorld) {
    expect::panel_open(world, &[image_tool::PROPERTIES], true);
    baseline_corners_and_horizontal_bar(world);
}

#[then("its corners become white blue over green red and the bar is vertical")]
fn corners_white_blue_over_green_red_vertical(world: &mut BddWorld) {
    corners_are(
        world,
        [
            image_view::WHITE,
            image_view::BLUE,
            image_view::GREEN,
            image_view::RED,
        ],
    );
}

#[then("the baseline corners and horizontal bar return")]
fn baseline_corners_and_horizontal_bar(world: &mut BddWorld) {
    corners_are(
        world,
        [
            image_view::GREEN,
            image_view::WHITE,
            image_view::RED,
            image_view::BLUE,
        ],
    );
}

#[then("corners become red blue over green white")]
fn corners_red_blue_over_green_white(world: &mut BddWorld) {
    corners_are(
        world,
        [
            image_view::RED,
            image_view::BLUE,
            image_view::GREEN,
            image_view::WHITE,
        ],
    );
}

#[then("corners become blue red over white green")]
fn corners_blue_red_over_white_green(world: &mut BddWorld) {
    corners_are(
        world,
        [
            image_view::BLUE,
            image_view::RED,
            image_view::WHITE,
            image_view::GREEN,
        ],
    );
}
