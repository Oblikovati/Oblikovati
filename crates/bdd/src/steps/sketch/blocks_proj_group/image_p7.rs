// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user inserts a writable copy of i.bmp, opens Image Properties and selects the reflected orientation with Not transparent"
)]
fn insert_writable_i_bmp_reflected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[given("the reflected asymmetric image has Not transparent selected")]
fn reflected_asymmetric_not_transparent(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("its white corner becomes background-colored")]
fn white_corner_masked(_world: &mut BddWorld) {
    expect::not_implemented("its white corner becomes background-colored");
}

#[when("the user open Set Chroma Key and select basic red and accept Color")]
fn open_chroma_select_basic_red_accept(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the white corner returns and the fixture red remains visible")]
fn white_returns_fixture_red_visible(_world: &mut BddWorld) {
    expect::not_implemented("the white corner returns and the fixture red remains visible");
}

#[when("the user close Properties and save and reopen the document")]
fn close_props_save_reopen(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[when("the user inspect Properties and Set Chroma Key")]
fn inspect_properties_and_chroma_key(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Use Mask and the red selection are retained")]
fn use_mask_and_red_retained(_world: &mut BddWorld) {
    expect::not_implemented("Use Mask and the red selection are retained");
}

#[given("the restored linked Image2 at its original bounds and count 263")]
fn restored_linked_image2_263(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user perform interior and corner drags separately")]
fn interior_and_corner_drags(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("its visible bounds remain unchanged in those trials")]
fn visible_bounds_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("its visible bounds remain unchanged in those trials");
}

#[when("the user select Image2 in the browser and invoke Move")]
fn select_image2_invoke_move(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[when("select its right boundary and activate Base Point")]
fn move_select_right_boundary_and_base_point(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("Select base point appears")]
fn select_base_point_appears(world: &mut BddWorld) {
    expect::status(world, &["Select base point"]);
}

#[when("the user click its lower-left corner and an endpoint 100 pixels above it")]
fn move_click_lower_left_and_100px_above(world: &mut BddWorld) {
    ops::add_image(world, "sample.png");
}

#[then("the whole checkerboard moves upward and Select geometry to move appears")]
fn checkerboard_moves_upward_select_geometry(_world: &mut BddWorld) {
    expect::not_implemented(
        "the whole checkerboard moves upward and Select geometry to move appears",
    );
}

#[when("the user press Escape and then click Done separately")]
fn press_escape_then_done(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Move closes and the relocated image remains with count 263")]
fn move_closes_relocated_263(_world: &mut BddWorld) {
    expect::not_implemented("Move closes and the relocated image remains with count 263");
}

#[then("the original image location returns")]
#[then("the original location is restored")]
fn original_image_location_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
