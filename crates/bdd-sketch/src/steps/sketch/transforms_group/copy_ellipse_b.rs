// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (ellipse_steps part b) (#4306, #4430).

use super::{
    rotate_state,
    shift_precise::{self, XY},
    shift_tool::{self, COPY},
};
use crate::steps::{expect, sketch::format_text_group::precise_tool};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const ELLIPSE: &str = "ellipse";
/// A place away from the ellipse and the origin, in centimeters.
const REMOTE: [f64; 2] = [0.5, -0.8];

#[when("individual keys enter X=0 and Y=0")]
fn enter_x0_y0(world: &mut BddWorld) {
    shift_precise::type_pair(world, XY, ["0", "0"]);
    let [x, y] = shift_tool::center_of(world, ELLIPSE);
    shift_tool::typed(world, [-x, -y]);
}

#[then("a copied ellipse appears centered at the visible axes intersection")]
fn origin_positioned_copy_exists(world: &mut BddWorld) {
    shift_tool::is_copied(world);
}

#[then("the original ellipse and the origin-positioned copy remain")]
fn both_ellipses_remain(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("only the trial origin-positioned copy disappears")]
fn trial_origin_copy_disappears(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[when("Reposition Triad is activated")]
fn activate_reposition_triad(world: &mut BddWorld) {
    precise_tool::press(world, "Reposition Triad");
}

#[when("the triad center and recorded remote canvas point are clicked")]
fn click_triad_center_and_remote(world: &mut BddWorld) {
    let center = shift_tool::center_of(world, ELLIPSE);
    shift_precise::click_triad_then(world, center, REMOTE);
}

#[then("the settled reference still shows the triad near the ellipse center")]
fn triad_still_near_ellipse_center(world: &mut BddWorld) {
    let center = shift_tool::center_of(world, ELLIPSE);
    shift_precise::triad_is_at(world, center);
}

#[then("no copied ellipse appears")]
fn no_copied_ellipse(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    expect::sketch_has(world, ELLIPSE, 1);
}

#[given(
    "the user opens Copy, selects the ellipse, enables precise X/Y input and attempts to reposition the triad at a remote canvas point"
)]
fn setup_after_reposition_attempt(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::pick_round(world, ELLIPSE);
    shift_tool::request_base(world, COPY);
    shift_precise::switch_on(world, COPY);
    shift_precise::choose_mode(world, XY);
    let center = shift_tool::center_of(world, ELLIPSE);
    shift_precise::reposition(world, center, REMOTE);
}

#[when("Reset to Origin is clicked")]
fn click_reset_to_origin(world: &mut BddWorld) {
    precise_tool::press(world, "Reset to Origin");
}

#[then("the triad moves to the visible sketch origin and X/Y fields clear")]
fn triad_moves_to_origin_and_fields_clear(world: &mut BddWorld) {
    shift_precise::triad_is_at(world, [0.0; 2]);
    shift_precise::is_blank(world, XY);
}

#[then("the source ellipse remains selected in its original location")]
fn source_ellipse_selected_unchanged(world: &mut BddWorld) {
    expect::selected(world, 1);
    rotate_state::is_at(world, 0);
}
