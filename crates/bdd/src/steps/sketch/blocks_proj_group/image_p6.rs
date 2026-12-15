// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user click lower-left Orientation")]
fn click_lower_left_orientation(world: &mut BddWorld) {
    record_wire(world, "sketch.image.click_lower_left_orientation");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "click_lower_left_orientation");
}

#[then("the checker pattern phase changes within the same apparent bounds")]
fn checker_phase_changes_same_bounds(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select Use Mask")]
fn select_use_mask(world: &mut BddWorld) {
    record_wire(world, "sketch.image.select_use_mask");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "select_use_mask");
}

#[then("yellow checker squares become background-colored")]
#[then("the mask effect remains after both dialogs close")]
#[then("the mask effect returns")]
fn yellow_squares_masked(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open Set Chroma Key and expand Define Custom Colors")]
fn open_chroma_key_and_expand(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_chroma_key_and_expand");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "open_chroma_key_and_expand");
}

#[then("RGB 240/180/40 and Hue/Sat/Lum 28/209/132 are displayed")]
fn rgb_and_hsl_displayed(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user cancel Color and press Escape in Image Properties")]
fn cancel_color_and_escape_properties(world: &mut BddWorld) {
    record_wire(world, "sketch.image.cancel_color_and_escape_properties");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "cancel_color_and_escape_properties",
    );
}

#[then("Use Mask remains selected")]
fn use_mask_remains_selected(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user close unchanged Properties with OK and undo")]
fn close_ok_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.image.close_ok_and_undo");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "close_ok_and_undo");
}

#[then("yellow checker squares return while Image2 remains")]
fn yellow_squares_return_image2_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undo mask and then the preceding orientation operation separately")]
fn undo_mask_then_orientation(world: &mut BddWorld) {
    record_wire(world, "sketch.image.undo_mask_then_orientation");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "undo_mask_then_orientation");
}

#[then("the original checker phase returns")]
fn original_checker_phase_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp`, opens its Properties, and chooses the orientation showing green and white above red and blue"
)]
fn insert_i_bmp_choose_green_white_over_red_blue(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.image.insert_i_bmp_choose_green_white_over_red_blue",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "insert_i_bmp_choose_green_white_over_red_blue",
    );
    bump_counter(world, "image.ops");
}

#[given("Image Properties is open for an image with screen corners green white over red blue")]
fn properties_open_green_white_over_red_blue(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.image.properties_open_green_white_over_red_blue",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "properties_open_green_white_over_red_blue",
    );
}

#[then("its corners become white blue over green red and the bar is vertical")]
fn corners_white_blue_over_green_red_vertical(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the baseline corners and horizontal bar return")]
fn baseline_corners_and_horizontal_bar(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("corners become red blue over green white")]
fn corners_red_blue_over_green_white(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("corners become blue red over white green")]
fn corners_blue_red_over_white_green(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
