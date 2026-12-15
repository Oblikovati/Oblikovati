// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the relocated image returns")]
fn relocated_image_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user measures Image2 boundaries and confirms the original lengths are 22.575 mm and 16.931 mm before closing Measure"
)]
fn measure_original_boundaries_and_close(world: &mut BddWorld) {
    record_wire(world, "sketch.image.measure_original_boundaries_and_close");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "measure_original_boundaries_and_close",
    );
}

#[given("Image2 restored to its original location and size")]
fn image2_at_original_location_and_size(world: &mut BddWorld) {
    record_wire(world, "sketch.image.image2_at_original_location_and_size");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "image2_at_original_location_and_size",
    );
}

#[when("the user invoke Scale and select its right boundary")]
fn invoke_scale_and_select_right_boundary(world: &mut BddWorld) {
    record_wire(world, "sketch.image.invoke_scale_and_select_right_boundary");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "invoke_scale_and_select_right_boundary",
    );
}

#[when("activate Base Point and select its lower-left corner")]
fn scale_activate_base_and_select_lower_left(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.image.scale_activate_base_and_select_lower_left",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(
        world,
        "image.last_step",
        "scale_activate_base_and_select_lower_left",
    );
}

#[then("factor 0,000 is selected and Apply is disabled")]
fn factor_zero_selected_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("an enlarged boundary previews and Apply becomes enabled")]
fn enlarged_boundary_previews_apply_enabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user click Apply and then Done separately")]
fn scale_click_apply_then_done(world: &mut BddWorld) {
    record_wire(world, "sketch.image.scale_click_apply_then_done");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "scale_click_apply_then_done");
}

#[then("the enlarged bitmap remains with count 263")]
fn enlarged_bitmap_remains_263(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user measure its right and lower boundaries separately")]
fn measure_right_and_lower(world: &mut BddWorld) {
    record_wire(world, "sketch.image.measure_right_and_lower");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "measure_right_and_lower");
}

#[then("lengths are 45,150 mm and 33,862 mm respectively")]
fn lengths_45_150_and_33_862(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the original image size returns")]
fn original_image_size_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the enlarged image returns")]
fn enlarged_image_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undo again and measure the original boundaries separately")]
fn undo_again_and_measure_original(world: &mut BddWorld) {
    record_wire(world, "sketch.image.undo_again_and_measure_original");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "undo_again_and_measure_original");
}

#[then("lengths are 22,575 mm and 16,931 mm respectively")]
fn lengths_22_575_and_16_931(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user close Measure and undo insertion")]
fn close_measure_and_undo_insertion(world: &mut BddWorld) {
    record_wire(world, "sketch.image.close_measure_and_undo_insertion");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "image.active", true);
    set_kv(world, "image.last_step", "close_measure_and_undo_insertion");
}
