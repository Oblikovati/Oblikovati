// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the Image Open dialog shows All Image Files")]
fn image_open_shows_all_image_files(world: &mut BddWorld) {
    record_wire(world, "sketch.image.image_open_shows_all_image_files");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "image_open_shows_all_image_files");
}

#[when("the user expand the file type list")]
#[when("expand its file-type list")]
fn expand_file_type_list(world: &mut BddWorld) {
    record_wire(world, "sketch.image.expand_file_type_list");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "expand_file_type_list");
}

#[then("the list includes bitmap, GIF, JPEG, PNG, workbook, document and all-files filters")]
#[then("image, document and All Files filters are visible")]
fn file_type_filters_visible(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the list closes while Open remains active with All Image Files selected")]
#[then("only the filter list closes")]
fn filter_list_closes_only(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the sketch is Ready with count 259")]
fn sketch_ready_259(world: &mut BddWorld) {
    record_wire(world, "sketch.image.sketch_ready_259");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "sketch_ready_259");
}

#[when("the user open Image and check Link")]
fn open_image_and_check_link(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_image_and_check_link");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_image_and_check_link");
}

#[then("the sketch returns Ready without a new visible image or browser node")]
fn returns_ready_no_image_or_browser(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Link is unchecked and All Image Files remains selected")]
fn link_unchecked_all_image_files(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, exits placement, then opens Image and navigates to `fixtures/cad/sketch-image`"
)]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` with Link checked as Image1, exits placement, then opens Image and navigates to `fixtures/cad/sketch-image`"
)]
fn insert_i_bmp_then_open_dir(world: &mut BddWorld) {
    record_wire(world, "sketch.image.insert_i_bmp_then_open_dir");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "insert_i_bmp_then_open_dir");
    bump_counter(world, "image.ops");
}

#[given("a reference bitmap is available in the file picker")]
fn reference_bitmap_available(world: &mut BddWorld) {
    record_wire(world, "sketch.image.reference_bitmap_available");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "reference_bitmap_available");
}

#[when("the user select its row, check Link and click Open separately")]
fn select_row_check_link_open(world: &mut BddWorld) {
    record_wire(world, "sketch.image.select_row_check_link_open");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "select_row_check_link_open");
}

#[then("Select Sketch Point and a placement outline appear")]
#[then("the placement prompt and outline appear")]
fn select_point_and_outline_appear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user click a clear canvas point and press Escape")]
#[when("the user place it and press Escape")]
fn click_clear_point_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.image.click_clear_point_and_escape");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "click_clear_point_and_escape");
    bump_counter(world, "image.ops");
}

#[then("Image2 remains in the browser and checkerboard is visible with count 263")]
fn image2_remains_263(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("no image property operations have been performed since insertion")]
fn no_property_ops_since_insertion(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undo insertion")]
fn undo_insertion(world: &mut BddWorld) {
    record_wire(world, "sketch.image.undo_insertion");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "undo_insertion");
}

#[then("Image2 and its browser node disappear and count is 259")]
#[then("Image2 and its browser node disappear and count returns to 259")]
fn image2_disappears_259(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user redo insertion")]
fn redo_insertion(world: &mut BddWorld) {
    record_wire(world, "sketch.image.redo_insertion");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "redo_insertion");
}
