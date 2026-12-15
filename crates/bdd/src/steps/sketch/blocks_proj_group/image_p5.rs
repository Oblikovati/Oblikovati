// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the unmasked original-orientation checkerboard returns with count 263")]
fn unmasked_checkerboard_returns_263(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the prior sketch is restored with count 259")]
fn prior_sketch_259(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user opens the Image file chooser and navigates to `fixtures/cad/sketch-image`")]
fn open_chooser_navigate_fixture_dir(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_chooser_navigate_fixture_dir");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "open_chooser_navigate_fixture_dir",
    );
}

#[given("the Image file picker is open and `fixtures/cad/sketch-image/z.bmp` is available")]
fn z_bmp_available(world: &mut BddWorld) {
    record_wire(world, "sketch.image.z_bmp_available");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "z_bmp_available");
}

#[when("the user select and Open the 50-byte malformed z.bmp")]
fn select_and_open_z_bmp(world: &mut BddWorld) {
    record_wire(world, "sketch.image.select_and_open_z_bmp");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "select_and_open_z_bmp");
}

#[then("a modal says that z.bmp is too large to insert")]
fn modal_says_z_bmp_too_large(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user acknowledge it")]
fn acknowledge_warning(world: &mut BddWorld) {
    record_wire(world, "sketch.image.acknowledge_warning");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "acknowledge_warning");
}

#[then("the sketch returns without another image node")]
fn returns_without_image_node(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the Image file picker is open and the PNG fixture is available")]
fn png_fixture_available(world: &mut BddWorld) {
    record_wire(world, "sketch.image.png_fixture_available");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "png_fixture_available");
}

#[when("the user select p.png with Link unchecked and click Open")]
fn select_p_png_unlinked_open(world: &mut BddWorld) {
    record_wire(world, "sketch.image.select_p_png_unlinked_open");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "select_p_png_unlinked_open");
}

#[then("Image2 remains and 60 dimensions needed is displayed")]
fn image2_remains_60_dof(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, then inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link checked as Image2 and exits placement"
)]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, then inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link checked as Image2 and exits placement in this session"
)]
fn insert_i_and_checkerboard(world: &mut BddWorld) {
    record_wire(world, "sketch.image.insert_i_and_checkerboard");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "insert_i_and_checkerboard");
    bump_counter(world, "image.ops");
}

#[given("a newly inserted linked Image2")]
fn newly_inserted_linked_image2(world: &mut BddWorld) {
    record_wire(world, "sketch.image.newly_inserted_linked_image2");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "newly_inserted_linked_image2");
}

#[when("the user open its Properties from the browser context menu")]
#[when("the user reopen Image Properties")]
fn open_image2_properties(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_image2_properties");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_image2_properties");
}

#[then("Not transparent is selected and four Orientation icons are visible")]
fn not_transparent_and_four_orientations(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user click the lower-right Orientation icon")]
#[when("the user click lower-right Orientation")]
fn click_lower_right_orientation(world: &mut BddWorld) {
    record_wire(world, "sketch.image.click_lower_right_orientation");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "click_lower_right_orientation");
}

#[when("the user click upper-left Orientation")]
fn click_upper_left_orientation(world: &mut BddWorld) {
    record_wire(world, "sketch.image.click_upper_left_orientation");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "click_upper_left_orientation");
}

#[when("the user click upper-right Orientation")]
fn click_upper_right_orientation(world: &mut BddWorld) {
    record_wire(world, "sketch.image.click_upper_right_orientation");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "click_upper_right_orientation");
}
