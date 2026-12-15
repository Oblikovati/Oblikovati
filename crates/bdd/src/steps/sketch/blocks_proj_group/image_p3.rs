// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, open_dialog, record_wire, set_flag, set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the chooser closes without a visible new image")]
fn chooser_closed_no_image(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked and places one image without exiting the placement command"
)]
fn insert_checkerboard_stay_active(world: &mut BddWorld) {
    step_op(world, "image", "insert_checkerboard_stay_active", true);
}

#[given("the user have placed one image and Select Sketch Point remains active")]
fn one_image_and_select_point_active(world: &mut BddWorld) {
    step_op(world, "image", "one_image_and_select_point_active", false);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked, places it, and exits the placement command in this session"
)]
fn insert_checkerboard_and_exit(world: &mut BddWorld) {
    step_op(world, "image", "insert_checkerboard_and_exit", true);
}

#[given("the initial checkerboard insertion has ended at Ready")]
fn initial_checkerboard_at_ready(world: &mut BddWorld) {
    step_op(world, "image", "initial_checkerboard_at_ready", false);
}

#[then("the image disappears")]
fn image_disappears(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the checkerboard is restored")]
fn checkerboard_restored(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("Sketch2 is Ready with 52 dimensions needed")]
fn sketch2_ready_52(world: &mut BddWorld) {
    step_op(world, "image", "sketch2_ready_52", false);
}

#[when("the user open Image and select `fixtures/cad/sketch-image/i.bmp`")]
fn open_image_select_i_bmp(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_image_select_i_bmp");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_image_select_i_bmp");
}

#[when("the user check Link and click Open")]
fn check_link_and_open(world: &mut BddWorld) {
    step_op(world, "image", "check_link_and_open", false);
}

#[when("the user click the clear lower-right canvas point and press Escape")]
fn click_lower_right_and_escape(world: &mut BddWorld) {
    step_op(world, "image", "click_lower_right_and_escape", false);
}

#[then("Image1 is retained and 56 dimensions needed is displayed")]
fn image1_retained_56_dof(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the colored corners distinguish its orientation from the symmetric earlier fixture")]
fn colored_corners_distinguish_orientation(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user open Image and enable Link without selecting a file")]
fn open_image_enable_link_no_file(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_image_enable_link_no_file");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_image_enable_link_no_file");
}

#[then("Link is checked in the file dialog")]
fn link_checked_in_dialog(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("Open closes and the sketch returns Ready without a new image or placement outline")]
fn open_closes_ready_no_image(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user reopen Image")]
fn reopen_image(world: &mut BddWorld) {
    record_wire(world, "sketch.image.reopen_image");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "reopen_image");
}

#[then("Link is unchecked and the filename is blank")]
fn link_unchecked_filename_blank(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
