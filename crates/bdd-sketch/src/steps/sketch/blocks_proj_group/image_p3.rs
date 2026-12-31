// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::image_tool::{self, LOWER_RIGHT};
use crate::steps::expect;
use crate::steps::sketch::image_view;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the chooser closes without a visible new image")]
fn chooser_closed_no_image(world: &mut BddWorld) {
    image_tool::chooser_is_open(world, false);
    image_tool::rows_are(world, 0);
    image_view::is_shown(world, false);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked and places one image without exiting the placement command"
)]
fn insert_checkerboard_stay_active(world: &mut BddWorld) {
    image_tool::open_chooser(world);
    image_tool::choose_file(world, "checkerboard.bmp");
    image_tool::link_is(world, false);
    image_tool::accept_file(world);
    image_tool::place(world, LOWER_RIGHT);
}

#[given("the user have placed one image and Select Sketch Point remains active")]
fn one_image_and_select_point_active(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image1"], true);
    image_tool::waits_for_place(world);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked, places it, and exits the placement command in this session"
)]
fn insert_checkerboard_and_exit(world: &mut BddWorld) {
    image_tool::insert(world, ("checkerboard.bmp", false), LOWER_RIGHT, "Image1");
}

#[given("the initial checkerboard insertion has ended at Ready")]
fn initial_checkerboard_at_ready(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image1"], true);
    expect::status(world, &["Ready"]);
}

#[then("the image disappears")]
fn image_disappears(world: &mut BddWorld) {
    image_tool::rows_are(world, 0);
    image_view::is_shown(world, false);
}

#[then("the checkerboard is restored")]
fn checkerboard_restored(world: &mut BddWorld) {
    image_tool::rows_are(world, 1);
    image_view::is_shown(world, true);
}

#[given("Sketch2 is Ready with 52 dimensions needed")]
fn sketch2_ready_52(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 52);
}

#[when("the user open Image and select `fixtures/cad/sketch-image/i.bmp`")]
fn open_image_select_i_bmp(world: &mut BddWorld) {
    image_tool::open_chooser(world);
    image_tool::choose_file(world, "i.bmp");
}

#[when("the user check Link and click Open")]
fn check_link_and_open(world: &mut BddWorld) {
    image_tool::check_link(world);
    image_tool::accept_file(world);
}

#[when("the user click the clear lower-right canvas point and press Escape")]
fn click_lower_right_and_escape(world: &mut BddWorld) {
    image_tool::place(world, LOWER_RIGHT);
    image_tool::end_placement(world);
}

#[then("Image1 is retained and 56 dimensions needed is displayed")]
fn image1_retained_56_dof(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image1"], true);
    expect::dimensions_needed(world, 56);
}

#[then("the colored corners distinguish its orientation from the symmetric earlier fixture")]
fn colored_corners_distinguish_orientation(world: &mut BddWorld) {
    // The order of the colors in the file, which an image without a turn shows.
    let wanted = [
        image_view::RED,
        image_view::GREEN,
        image_view::BLUE,
        image_view::WHITE,
    ];
    let area = image_tool::area_at(world, LOWER_RIGHT);
    image_view::corners_are(world, area, wanted);
}

#[when("the user open Image and enable Link without selecting a file")]
fn open_image_enable_link_no_file(world: &mut BddWorld) {
    image_tool::open_chooser(world);
    image_tool::check_link(world);
}

#[then("Link is checked in the file dialog")]
fn link_checked_in_dialog(world: &mut BddWorld) {
    expect::widget_checked(world, &["Link"], true);
}

#[then("Open closes and the sketch returns Ready without a new image or placement outline")]
fn open_closes_ready_no_image(world: &mut BddWorld) {
    image_tool::chooser_is_open(world, false);
    expect::status(world, &["Ready"]);
    image_tool::rows_are(world, 0);
}

#[when("the user reopen Image")]
fn reopen_image(world: &mut BddWorld) {
    image_tool::open_chooser(world);
}

#[then("Link is unchecked and the filename is blank")]
fn link_unchecked_filename_blank(world: &mut BddWorld) {
    image_tool::link_is(world, false);
    expect::field_value(world, "File name", "");
}
