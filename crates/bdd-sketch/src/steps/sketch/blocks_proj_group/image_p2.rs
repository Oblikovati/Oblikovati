// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::image_tool::{self, LOWER_RIGHT};
use super::ops;
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::image_view;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no Resolve Link prompt for p.png appears")]
fn no_resolve_link_prompt(world: &mut BddWorld) {
    expect::panel_open(world, &["Resolve Link"], false);
    expect::text_absent(world, &["p.png"]);
}

#[then("Image1 and Image2 remain")]
fn image1_and_image2_remain(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image1", "Image2"], true);
}

#[when("the user toggle Image2 Visibility off")]
fn toggle_image2_visibility(world: &mut BddWorld) {
    image_tool::toggle_visibility(world, "Image2");
}

/// An earlier step opened the menu and saw its check mark.
#[when("the user toggle Visibility on")]
fn choose_visibility_again(world: &mut BddWorld) {
    image_tool::choose_visibility(world);
}

#[then("its bitmap is hidden and its browser node remains")]
fn bitmap_hidden_browser_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image2"], true);
    let area = image_tool::area_at(world, LOWER_RIGHT);
    image_view::is_shown_in(world, area, false);
}

#[when("the user reopen the menu")]
fn reopen_browser_menu(world: &mut BddWorld) {
    tree::open_menu(world, "Image2");
}

#[then("its bitmap returns")]
fn bitmap_returns(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image2"], true);
    let area = image_tool::area_at(world, LOWER_RIGHT);
    image_view::is_shown_in(world, area, true);
}

#[given("a copy of `fixtures/cad/sketch-image/sketch2-52.opd` is open with Sketch2 being edited")]
#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch2-52.opd` is open with Sketch2 being edited"
)]
fn open_sketch2_52(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/sketch2-52.opd");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch-259.opd` is open with Sketch1 being edited"
)]
fn open_sketch_259(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/sketch-259.opd");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch-255.opd` is open with Sketch1 being edited"
)]
fn open_sketch_255(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-image/sketch-255.opd");
}

#[given("an editable planar sketch and a local reference image file")]
fn editable_planar_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user opens Image and selects `fixtures/cad/sketch-image/checkerboard.bmp` in the file chooser without enabling Link"
)]
fn open_and_select_checkerboard(world: &mut BddWorld) {
    image_tool::open_chooser(world);
    image_tool::choose_file(world, "checkerboard.bmp");
}

#[given("a checkerboard bitmap is selected in the Image file chooser")]
fn checkerboard_selected(world: &mut BddWorld) {
    image_tool::file_is_chosen(world, "checkerboard.bmp");
}

#[given("Link is unchecked")]
fn link_is_unchecked(world: &mut BddWorld) {
    image_tool::link_is(world, false);
}

#[when("the user click Open and then a canvas placement point")]
fn click_open_and_place(world: &mut BddWorld) {
    image_tool::accept_file(world);
    image_tool::place(world, LOWER_RIGHT);
}

#[then("the checkerboard appears and the command remains ready for another placement")]
fn checkerboard_appears_and_ready(world: &mut BddWorld) {
    image_tool::rows_are(world, 1);
    image_tool::waits_for_place(world);
    image_view::is_shown(world, true);
}

#[then("the image remains and the sketch returns Ready")]
#[then("the already placed image remains and the sketch returns Ready")]
fn image_remains_and_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    image_tool::rows_are(world, 1);
    image_view::is_shown(world, true);
}

#[when("the user open Image and cancel its file chooser")]
fn open_and_cancel_chooser(world: &mut BddWorld) {
    image_tool::open_chooser(world);
    image_tool::cancel_file(world);
}
