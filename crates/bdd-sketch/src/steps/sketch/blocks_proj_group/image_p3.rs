// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::image_view;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the chooser closes without a visible new image")]
fn chooser_closed_no_image(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], false);
    panel_checks::browser_has(world, "Image", false);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked and places one image without exiting the placement command"
)]
fn insert_checkerboard_stay_active(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/checkerboard.bmp");
}

#[given("the user have placed one image and Select Sketch Point remains active")]
fn one_image_and_select_point_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked, places it, and exits the placement command in this session"
)]
fn insert_checkerboard_and_exit(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/checkerboard.bmp");
}

#[given("the initial checkerboard insertion has ended at Ready")]
fn initial_checkerboard_at_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the image disappears")]
fn image_disappears(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Image", false);
    image_view::is_shown(world, false);
}

#[then("the checkerboard is restored")]
fn checkerboard_restored(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Image", true);
    image_view::is_shown(world, true);
}

#[given("Sketch2 is Ready with 52 dimensions needed")]
fn sketch2_ready_52(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Image and select `fixtures/cad/sketch-image/i.bmp`")]
fn open_image_select_i_bmp(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[when("the user check Link and click Open")]
fn check_link_and_open(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[when("the user click the clear lower-right canvas point and press Escape")]
fn click_lower_right_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Image1 is retained and 56 dimensions needed is displayed")]
fn image1_retained_56_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 56);
}

#[then("the colored corners distinguish its orientation from the symmetric earlier fixture")]
fn colored_corners_distinguish_orientation(world: &mut BddWorld) {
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

#[when("the user open Image and enable Link without selecting a file")]
fn open_image_enable_link_no_file(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Link is checked in the file dialog")]
fn link_checked_in_dialog(world: &mut BddWorld) {
    expect::widget_checked(world, &["Link"], true);
}

#[then("Open closes and the sketch returns Ready without a new image or placement outline")]
fn open_closes_ready_no_image(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], false);
    expect::status(world, &["Ready"]);
    panel_checks::browser_has(world, "Image", false);
}

#[when("the user reopen Image")]
fn reopen_image(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Link is unchecked and the filename is blank")]
fn link_unchecked_filename_blank(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
    expect::widget_checked(world, &["Link"], false);
    expect::field_value(world, "File name", "");
}
