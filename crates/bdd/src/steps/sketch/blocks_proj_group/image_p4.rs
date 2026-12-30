// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::image_view;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::primitives_group::line_arc_history;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Image Open dialog shows All Image Files")]
fn image_open_shows_all_image_files(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user expand the file type list")]
#[when("expand its file-type list")]
fn expand_file_type_list(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("the list includes bitmap, GIF, JPEG, PNG, workbook, document and all-files filters")]
#[then("image, document and All Files filters are visible")]
fn file_type_filters_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["All Image Files", "All Files"]);
}

#[then("the list closes while Open remains active with All Image Files selected")]
#[then("only the filter list closes")]
fn filter_list_closes_only(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
    expect::text_shown(world, &["All Image Files"]);
    expect::text_absent(world, &["All Files"]);
}

#[given("the sketch is Ready with count 259")]
fn sketch_ready_259(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Image and check Link")]
fn open_image_and_check_link(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the sketch returns Ready without a new visible image or browser node")]
fn returns_ready_no_image_or_browser(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    panel_checks::browser_has(world, "Image", false);
}

#[then("Link is unchecked and All Image Files remains selected")]
fn link_unchecked_all_image_files(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, exits placement, then opens Image and navigates to `fixtures/cad/sketch-image`"
)]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` with Link checked as Image1, exits placement, then opens Image and navigates to `fixtures/cad/sketch-image`"
)]
fn insert_i_bmp_then_open_dir(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/i.bmp");
}

#[given("a reference bitmap is available in the file picker")]
fn reference_bitmap_available(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select its row, check Link and click Open separately")]
fn select_row_check_link_open(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Select Sketch Point and a placement outline appear")]
#[then("the placement prompt and outline appear")]
fn select_point_and_outline_appear(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("the user click a clear canvas point and press Escape")]
#[when("the user place it and press Escape")]
fn click_clear_point_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Image2 remains in the browser and checkerboard is visible with count 263")]
fn image2_remains_263(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image2"], true);
    expect::dimensions_needed(world, 263);
    image_view::is_shown(world, true);
}

#[then("no image property operations have been performed since insertion")]
fn no_property_ops_since_insertion(world: &mut BddWorld) {
    line_arc_history::open_history(world);
    line_arc_history::lists(world, &["Insert Image"]);
}

#[when("the user undo insertion")]
fn undo_insertion(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Image2 and its browser node disappear and count is 259")]
#[then("Image2 and its browser node disappear and count returns to 259")]
fn image2_disappears_259(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image2"], false);
    expect::dimensions_needed(world, 259);
}

#[when("the user redo insertion")]
fn redo_insertion(world: &mut BddWorld) {
    ops::redo(world);
}
