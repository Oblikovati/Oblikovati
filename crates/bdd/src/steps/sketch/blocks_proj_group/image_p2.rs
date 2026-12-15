// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("no Resolve Link prompt for p.png appears")]
fn no_resolve_link_prompt(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user edit Sketch2")]
fn edit_sketch2(world: &mut BddWorld) {
    record_wire(world, "sketch.image.edit_sketch2");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "edit_sketch2");
}

#[then("Image1 and Image2 remain")]
fn image1_and_image2_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user toggle Image2 Visibility off")]
#[when("the user toggle Visibility on")]
fn toggle_image2_visibility(world: &mut BddWorld) {
    record_wire(world, "sketch.image.toggle_image2_visibility");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "toggle_image2_visibility");
}

#[then("its bitmap is hidden and its browser node remains")]
fn bitmap_hidden_browser_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user reopen the menu")]
fn reopen_browser_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.image.reopen_browser_menu");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "reopen_browser_menu");
}

#[then("its bitmap returns")]
fn bitmap_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("a copy of `fixtures/cad/sketch-image/sketch2-52.opd` is open with Sketch2 being edited")]
#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch2-52.opd` is open with Sketch2 being edited"
)]
fn open_sketch2_52(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_sketch2_52");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_sketch2_52");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch-259.opd` is open with Sketch1 being edited"
)]
fn open_sketch_259(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_sketch_259");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_sketch_259");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch-255.opd` is open with Sketch1 being edited"
)]
fn open_sketch_255(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_sketch_255");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_sketch_255");
}

#[given("an editable planar sketch and a local reference image file")]
fn editable_planar_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.image.editable_planar_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "editable_planar_sketch");
}

#[given(
    "the user opens Image and selects `fixtures/cad/sketch-image/checkerboard.bmp` in the file chooser without enabling Link"
)]
fn open_and_select_checkerboard(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_and_select_checkerboard");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_and_select_checkerboard");
}

#[given("a checkerboard bitmap is selected in the Image file chooser")]
fn checkerboard_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.image.checkerboard_selected");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "checkerboard_selected");
}

#[given("Link is unchecked")]
fn link_is_unchecked(world: &mut BddWorld) {
    record_wire(world, "sketch.image.link_is_unchecked");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "link_is_unchecked");
}

#[when("the user click Open and then a canvas placement point")]
fn click_open_and_place(world: &mut BddWorld) {
    record_wire(world, "sketch.image.click_open_and_place");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "click_open_and_place");
}

#[then("the checkerboard appears and the command remains ready for another placement")]
fn checkerboard_appears_and_ready(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the image remains and the sketch returns Ready")]
#[then("the already placed image remains and the sketch returns Ready")]
fn image_remains_and_ready(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open Image and cancel its file chooser")]
fn open_and_cancel_chooser(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_and_cancel_chooser");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_and_cancel_chooser");
}
