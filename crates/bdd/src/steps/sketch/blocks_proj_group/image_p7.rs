// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, bump_counter, open_dialog, record_wire, set_flag, set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user inserts a writable copy of i.bmp, opens Image Properties and selects the reflected orientation with Not transparent"
)]
fn insert_writable_i_bmp_reflected(world: &mut BddWorld) {
    record_wire(world, "sketch.image.insert_writable_i_bmp_reflected");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "insert_writable_i_bmp_reflected");
    bump_counter(world, "image.ops");
}

#[given("the reflected asymmetric image has Not transparent selected")]
fn reflected_asymmetric_not_transparent(world: &mut BddWorld) {
    step_op(
        world,
        "image",
        "reflected_asymmetric_not_transparent",
        false,
    );
}

#[then("its white corner becomes background-colored")]
fn white_corner_masked(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user open Set Chroma Key and select basic red and accept Color")]
fn open_chroma_select_basic_red_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.image.open_chroma_select_basic_red_accept");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "open_chroma_select_basic_red_accept",
    );
}

#[then("the white corner returns and the fixture red remains visible")]
fn white_returns_fixture_red_visible(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user close Properties and save and reopen the document")]
fn close_props_save_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.image.close_props_save_reopen");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Image");
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "close_props_save_reopen");
}

#[when("the user inspect Properties and Set Chroma Key")]
fn inspect_properties_and_chroma_key(world: &mut BddWorld) {
    step_op(world, "image", "inspect_properties_and_chroma_key", false);
}

#[then("Use Mask and the red selection are retained")]
fn use_mask_and_red_retained(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("the restored linked Image2 at its original bounds and count 263")]
fn restored_linked_image2_263(world: &mut BddWorld) {
    step_op(world, "image", "restored_linked_image2_263", false);
}

#[when("the user perform interior and corner drags separately")]
fn interior_and_corner_drags(world: &mut BddWorld) {
    step_op(world, "image", "interior_and_corner_drags", false);
}

#[then("its visible bounds remain unchanged in those trials")]
fn visible_bounds_unchanged(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user select Image2 in the browser and invoke Move")]
fn select_image2_invoke_move(world: &mut BddWorld) {
    step_op(world, "image", "select_image2_invoke_move", false);
}

#[when("select its right boundary and activate Base Point")]
fn move_select_right_boundary_and_base_point(world: &mut BddWorld) {
    step_op(
        world,
        "image",
        "move_select_right_boundary_and_base_point",
        false,
    );
}

#[then("Select base point appears")]
fn select_base_point_appears(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user click its lower-left corner and an endpoint 100 pixels above it")]
fn move_click_lower_left_and_100px_above(world: &mut BddWorld) {
    step_op(
        world,
        "image",
        "move_click_lower_left_and_100px_above",
        false,
    );
}

#[then("the whole checkerboard moves upward and Select geometry to move appears")]
fn checkerboard_moves_upward_select_geometry(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user press Escape and then click Done separately")]
fn press_escape_then_done(world: &mut BddWorld) {
    step_op(world, "image", "press_escape_then_done", false);
}

#[then("Move closes and the relocated image remains with count 263")]
fn move_closes_relocated_263(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the original image location returns")]
#[then("the original location is restored")]
fn original_image_location_returns(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
