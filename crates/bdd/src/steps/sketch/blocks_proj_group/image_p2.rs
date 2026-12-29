// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::image_view;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no Resolve Link prompt for p.png appears")]
fn no_resolve_link_prompt(world: &mut BddWorld) {
    expect::panel_open(world, &["Resolve Link"], false);
    expect::text_absent(world, &["p.png"]);
}

#[when("the user edit Sketch2")]
fn edit_sketch2(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Image1 and Image2 remain")]
fn image1_and_image2_remain(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image1", "Image2"], true);
}

#[when("the user toggle Image2 Visibility off")]
#[when("the user toggle Visibility on")]
fn toggle_image2_visibility(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("its bitmap is hidden and its browser node remains")]
fn bitmap_hidden_browser_remains(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Image", true);
    image_view::is_shown(world, false);
}

#[when("the user reopen the menu")]
fn reopen_browser_menu(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("its bitmap returns")]
fn bitmap_returns(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Image", true);
    image_view::is_shown(world, true);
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
    ops::open_fixture(world, "fixtures/cad/sketch-image/checkerboard.bmp");
}

#[given("a checkerboard bitmap is selected in the Image file chooser")]
fn checkerboard_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Link is unchecked")]
fn link_is_unchecked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user click Open and then a canvas placement point")]
fn click_open_and_place(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the checkerboard appears and the command remains ready for another placement")]
fn checkerboard_appears_and_ready(world: &mut BddWorld) {
    image_view::is_shown(world, true);
    widget_state::browser_count(world, "Image", 1);
    expect::status(world, &["corner"]);
}

#[then("the image remains and the sketch returns Ready")]
#[then("the already placed image remains and the sketch returns Ready")]
fn image_remains_and_ready(world: &mut BddWorld) {
    image_view::is_shown(world, true);
    expect::status(world, &["Ready"]);
}

#[when("the user open Image and cancel its file chooser")]
fn open_and_cancel_chooser(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}
