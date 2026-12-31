// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::image_tool::{self, LOWER_RIGHT, UPPER_LEFT};
use crate::steps::expect;
use crate::steps::shell::live_controls::click;
use crate::steps::sketch::image_view;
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
    image_tool::open_chooser(world);
}

#[given("the Image file picker is open and `fixtures/cad/sketch-image/z.bmp` is available")]
fn z_bmp_available(world: &mut BddWorld) {
    image_tool::chooser_is_open(world, true);
    image_tool::choose_file(world, "z.bmp");
}

#[when("the user select and Open the 50-byte malformed z.bmp")]
fn select_and_open_z_bmp(world: &mut BddWorld) {
    image_tool::file_is_chosen(world, "z.bmp");
    image_tool::accept_file(world);
}

#[then("a modal says that z.bmp is too large to insert")]
fn modal_says_z_bmp_too_large(world: &mut BddWorld) {
    expect::panel_open(world, &["Insert Image"], true);
    expect::text_shown(world, &["z.bmp is too large to insert"]);
}

#[when("the user acknowledge it")]
fn acknowledge_warning(world: &mut BddWorld) {
    click(world, "button", "OK");
    expect::panel_open(world, &["Insert Image"], false);
}

#[then("the sketch returns without another image node")]
fn returns_without_image_node(world: &mut BddWorld) {
    image_tool::chooser_is_open(world, false);
    expect::status(world, &["Ready"]);
    image_tool::rows_are(world, 0);
}

#[given("the Image file picker is open and the PNG fixture is available")]
fn png_fixture_available(world: &mut BddWorld) {
    image_tool::chooser_is_open(world, true);
    image_tool::choose_file(world, "p.png");
}

#[when("the user select p.png with Link unchecked and click Open")]
fn select_p_png_unlinked_open(world: &mut BddWorld) {
    image_tool::file_is_chosen(world, "p.png");
    image_tool::link_is(world, false);
    image_tool::accept_file(world);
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
    image_tool::insert(world, ("i.bmp", false), UPPER_LEFT, "Image1");
    image_tool::insert(world, ("checkerboard.bmp", true), LOWER_RIGHT, "Image2");
}

#[given("a newly inserted linked Image2")]
fn newly_inserted_linked_image2(world: &mut BddWorld) {
    image_tool::is_linked(world, "Image2");
}

#[when("the user open its Properties from the browser context menu")]
#[when("the user reopen Image Properties")]
fn open_image2_properties(world: &mut BddWorld) {
    image_tool::open_properties(world, "Image2");
}

#[then("Not transparent is selected and four Orientation icons are visible")]
fn not_transparent_and_four_orientations(world: &mut BddWorld) {
    expect::radio_chosen(world, "Not transparent");
    let area = image_tool::area_at(world, LOWER_RIGHT);
    image_view::note(world, area);
    let turns = [
        "Rotate Left",
        "Rotate Right",
        "Flip Vertical",
        "Flip Horizontal",
    ];
    expect::widget_enabled(world, &turns, true);
}

#[when("the user click the lower-right Orientation icon")]
#[when("the user click lower-right Orientation")]
fn click_lower_right_orientation(world: &mut BddWorld) {
    click(world, "button", "Flip Horizontal");
}

#[when("the user click upper-left Orientation")]
fn click_upper_left_orientation(world: &mut BddWorld) {
    click(world, "button", "Rotate Left");
}

#[when("the user click upper-right Orientation")]
fn click_upper_right_orientation(world: &mut BddWorld) {
    click(world, "button", "Rotate Right");
}
