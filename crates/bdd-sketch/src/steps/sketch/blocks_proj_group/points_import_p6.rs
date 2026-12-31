// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306, #4430).

use super::{placed_block, points_tool};
use crate::steps::expect;
use crate::steps::sketch::{splines_ellipse_group::spline_draw, trace, view_colors};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user select Create spline, accept Options and open the workbook")]
fn select_create_spline_accept_and_open(world: &mut BddWorld) {
    points_tool::choose_form(world, points_tool::SPLINE);
    points_tool::leave_options(world, "OK");
    points_tool::accept_file(world);
}

#[then("a blue curved result appears near the imported L")]
fn blue_curved_result_appears(world: &mut BddWorld) {
    points_tool::came_in(world, points_tool::SPLINE);
    let at = spline_draw::curve_pick_cm(world);
    placed_block::places_show(world, &[at], view_colors::PURPLE);
}

#[then("status displays 255 dimensions needed")]
fn status_displays_255(world: &mut BddWorld) {
    expect::dimensions_needed(world, 255);
}

#[then("that curved result disappears and status returns to 249")]
fn curved_result_disappears_249(world: &mut BddWorld) {
    trace::went_away(world);
    expect::dimensions_needed(world, 249);
}

#[then("the curved result returns and status displays 255")]
fn curved_result_returns_255(world: &mut BddWorld) {
    trace::came_back(world);
    points_tool::came_in(world, points_tool::SPLINE);
    expect::dimensions_needed(world, 255);
}
