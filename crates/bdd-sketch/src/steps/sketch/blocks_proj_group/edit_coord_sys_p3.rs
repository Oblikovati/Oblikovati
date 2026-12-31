// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use super::{
    edit_coord_sys_p2::sketch_rotates,
    frame_place,
    frame_tool::{self, START, Y_AXIS},
    new_sketch_tool::model_pixel,
};
use crate::steps::sketch::measure_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const ROTATED: &str = "edit frame: Sketch3 after the rotation";

#[then("the editor closes and Sketch3 rotates")]
fn editor_closes_and_sketch_rotates(world: &mut BddWorld) {
    frame_tool::is_closed(world);
    sketch_rotates(world);
}

#[when("the user measure the tracked circle")]
fn measure_tracked_circle(world: &mut BddWorld) {
    let [x, y, z] = frame_place::placement(world).circle(6.0);
    measure_tool::open(world);
    let side = 0.3 * std::f64::consts::FRAC_1_SQRT_2;
    let edge = model_pixel(world, [x, y + side, z + side]);
    world.click_at(edge).expect("click the circle");
}

#[then("its global center is (0, 5, -30) mm and its diameter remains 6 mm")]
fn verify_measured_circle(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Diameter 6.000 mm"]);
    measure_tool::first_center_is(world, "(0.000, 5.000, -30.000) mm");
}

#[given("Sketch3 contains the upright slot")]
fn assert_upright_slot(world: &mut BddWorld) {
    let size = frame_place::extent(&frame_place::placement(world).slot());
    assert!(size[1] > size[2], "slot: expected it upright, got {size:?}");
}

#[when("the user open Edit Coordinate System, select the Y-axis arrow and choose Origin > Y Axis")]
fn open_select_y_and_origin_y(world: &mut BddWorld) {
    frame_tool::open(world);
    frame_tool::click_part(world, Y_AXIS);
    frame_tool::choose_origin_axis(world, "Y Axis");
}

#[then("the sketch geometry has the accepted rotated placement")]
fn assert_rotated_slot_placement(world: &mut BddWorld) {
    sketch_rotates(world);
    let y = frame_place::placement(world).axes[1];
    assert!(
        frame_place::is_near(y, [0.0, 1.0, 0.0]),
        "Y axis of the sketch: expected the Y axis of the model, got {y:?}"
    );
    frame_place::keep(world, ROTATED);
}

#[then("the prior upright-slot placement returns")]
#[then("the prior visible placement is restored")]
fn assert_upright_slot_restored(world: &mut BddWorld) {
    frame_place::settles(world, START, true);
}

#[then("the rotated placement returns")]
fn assert_rotated_slot_restored(world: &mut BddWorld) {
    frame_place::settles(world, ROTATED, true);
}
