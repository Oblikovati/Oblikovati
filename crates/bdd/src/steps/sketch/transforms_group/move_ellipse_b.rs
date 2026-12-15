// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (ellipse_steps part b) (#4306).

use crate::{steps::sketch::helpers::set_flag, world::BddWorld};
use cucumber::given;

#[given(
    "the user opens Move, disables Copy, enables Precise Input and single-selection optimization, selects the ellipse and chooses X coordinate and X axis angle"
)]
fn setup_move_19(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_b.setup_move_19", true);
}

#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects X coordinate and X axis angle, closes Move and reopens it"
)]
fn setup_move_20(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_b.setup_move_20", true);
}

#[given(
    "the user opens Move, enables Precise Input, selects the ellipse, and unchecks Pin Mini-Toolbar Position"
)]
fn setup_move_21(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_b.setup_move_21", true);
}

#[given(
    "the user opens Move, enables Precise Input, selects the ellipse, checks Pin Mini-Toolbar Position, and unchecks Auto Fade"
)]
fn setup_move_22(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_b.setup_move_22", true);
}
