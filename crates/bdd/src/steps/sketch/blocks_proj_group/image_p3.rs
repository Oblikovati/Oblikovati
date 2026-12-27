// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the chooser closes without a visible new image")]
fn chooser_closed_no_image(_world: &mut BddWorld) {
    expect::not_implemented("the chooser closes without a visible new image");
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
fn image_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the image disappears");
}

#[then("the checkerboard is restored")]
fn checkerboard_restored(_world: &mut BddWorld) {
    expect::not_implemented("the checkerboard is restored");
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
fn image1_retained_56_dof(_world: &mut BddWorld) {
    expect::not_implemented("Image1 is retained and 56 dimensions needed is displayed");
}

#[then("the colored corners distinguish its orientation from the symmetric earlier fixture")]
fn colored_corners_distinguish_orientation(_world: &mut BddWorld) {
    expect::not_implemented(
        "the colored corners distinguish its orientation from the symmetric earlier fixture",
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
fn open_closes_ready_no_image(_world: &mut BddWorld) {
    expect::not_implemented(
        "Open closes and the sketch returns Ready without a new image or placement outline",
    );
}

#[when("the user reopen Image")]
fn reopen_image(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Link is unchecked and the filename is blank")]
fn link_unchecked_filename_blank(_world: &mut BddWorld) {
    expect::not_implemented("Link is unchecked and the filename is blank");
}
