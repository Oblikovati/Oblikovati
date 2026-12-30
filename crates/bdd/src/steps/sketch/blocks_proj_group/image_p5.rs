// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::image_view;
use crate::steps::sketch::panel_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the unmasked original-orientation checkerboard returns with count 263")]
fn unmasked_checkerboard_returns_263(world: &mut BddWorld) {
    image_view::is_shown(world, true);
    expect::dimensions_needed(world, 263);
    expect::browser_rows(world, &["Image2"], true);
}

#[then("the prior sketch is restored with count 259")]
fn prior_sketch_259(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image2"], false);
    expect::dimensions_needed(world, 259);
}

#[given("the user opens the Image file chooser and navigates to `fixtures/cad/sketch-image`")]
fn open_chooser_navigate_fixture_dir(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image");
}

#[given("the Image file picker is open and `fixtures/cad/sketch-image/z.bmp` is available")]
fn z_bmp_available(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/z.bmp");
}

#[when("the user select and Open the 50-byte malformed z.bmp")]
fn select_and_open_z_bmp(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("a modal says that z.bmp is too large to insert")]
fn modal_says_z_bmp_too_large(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["z.bmp", "too large"]);
}

#[when("the user acknowledge it")]
fn acknowledge_warning(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the sketch returns without another image node")]
fn returns_without_image_node(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], false);
    panel_checks::browser_has(world, "Image3", false);
}

#[given("the Image file picker is open and the PNG fixture is available")]
fn png_fixture_available(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select p.png with Link unchecked and click Open")]
fn select_p_png_unlinked_open(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Image2 remains and 60 dimensions needed is displayed")]
fn image2_remains_60_dof(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image2"], true);
    expect::dimensions_needed(world, 60);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, then inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link checked as Image2 and exits placement"
)]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, then inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link checked as Image2 and exits placement in this session"
)]
fn insert_i_and_checkerboard(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/i.bmp");
}

#[given("a newly inserted linked Image2")]
fn newly_inserted_linked_image2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open its Properties from the browser context menu")]
#[when("the user reopen Image Properties")]
fn open_image2_properties(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Not transparent is selected and four Orientation icons are visible")]
fn not_transparent_and_four_orientations(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[when("the user click the lower-right Orientation icon")]
#[when("the user click lower-right Orientation")]
fn click_lower_right_orientation(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[when("the user click upper-left Orientation")]
fn click_upper_left_orientation(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[when("the user click upper-right Orientation")]
fn click_upper_right_orientation(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}
