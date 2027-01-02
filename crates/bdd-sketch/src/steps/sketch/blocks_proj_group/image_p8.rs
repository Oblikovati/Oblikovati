// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::{image_frame, ops};
use crate::steps::expect;
use crate::steps::shell::live_controls::click;
use crate::steps::sketch::measure_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const ORIGINAL: [&str; 2] = ["Length 22.575 mm", "Length 16.931 mm"];

#[then("the relocated image returns")]
fn relocated_image_returns(world: &mut BddWorld) {
    image_frame::is_lifted(world);
}

#[given(
    "the user measures Image2 boundaries and confirms the original lengths are 22.575 mm and 16.931 mm before closing Measure"
)]
fn measure_original_boundaries_and_close(world: &mut BddWorld) {
    image_frame::note(world);
    image_frame::measure_sides(world, 1.0);
    image_frame::lengths_are(world, ORIGINAL);
    measure_tool::close(world);
}

#[given("Image2 restored to its original location and size")]
fn image2_at_original_location_and_size(world: &mut BddWorld) {
    expect::browser_rows(world, &["Image2"], true);
    image_frame::look_closely(world);
    image_frame::is_original(world);
}

#[when("the user invoke Scale and select its right boundary")]
fn invoke_scale_and_select_right_boundary(world: &mut BddWorld) {
    image_frame::open_tool(world, "Scale");
    image_frame::click_right_side(world);
}

#[when("activate Base Point and select its lower-left corner")]
fn scale_activate_base_and_select_lower_left(world: &mut BddWorld) {
    image_frame::request_base(world);
    image_frame::click_corner(world);
}

/// The next step types one key, and the field then has only this key: the zero is selected.
#[then("factor 0,000 is selected and Apply is disabled")]
fn factor_zero_selected_apply_disabled(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "0");
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("an enlarged boundary previews and Apply becomes enabled")]
fn enlarged_boundary_previews_apply_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "2");
    expect::widget_enabled(world, &["Apply"], true);
    image_frame::enlarged_frame_is_drawn(world);
}

#[when("the user click Apply and then Done separately")]
fn scale_click_apply_then_done(world: &mut BddWorld) {
    click(world, "button", "Apply");
    image_frame::is_enlarged(world);
    click(world, "button", "Done");
}

#[then("the enlarged bitmap remains with count 263")]
fn enlarged_bitmap_remains_263(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], false);
    expect::dimensions_needed(world, 263);
    image_frame::is_enlarged(world);
}

#[when("the user measure its right and lower boundaries separately")]
fn measure_right_and_lower(world: &mut BddWorld) {
    image_frame::measure_sides(world, 2.0);
}

#[then("lengths are 45,150 mm and 33,862 mm respectively")]
fn lengths_45_150_and_33_862(world: &mut BddWorld) {
    image_frame::lengths_are(world, ["Length 45.150 mm", "Length 33.862 mm"]);
}

#[then("the original image size returns")]
fn original_image_size_returns(world: &mut BddWorld) {
    image_frame::is_original(world);
}

#[then("the enlarged image returns")]
fn enlarged_image_returns(world: &mut BddWorld) {
    image_frame::is_enlarged(world);
}

#[when("the user undo again and measure the original boundaries separately")]
fn undo_again_and_measure_original(world: &mut BddWorld) {
    ops::undo(world);
    image_frame::is_original(world);
    image_frame::measure_sides(world, 1.0);
}

#[then("lengths are 22,575 mm and 16,931 mm respectively")]
fn lengths_22_575_and_16_931(world: &mut BddWorld) {
    image_frame::lengths_are(world, ORIGINAL);
}

#[when("the user close Measure and undo insertion")]
fn close_measure_and_undo_insertion(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}
