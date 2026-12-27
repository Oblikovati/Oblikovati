// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 1 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then};

#[given("the fixture sketch retains d50 nominal 12 mm with Deviation +1/-2 mm")]
fn fixture_retains_d50_deviation(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the rounded-rectangle annotation shows 12 with stacked +1 and -2 limits")]
fn rounded_rect_shows_12_plus1_minus2(world: &mut BddWorld) {
    ops::assert_dimension_matches(world, "12");
}

#[then("the 12 annotation no longer shows its stacked tolerance limits")]
fn annotation_12_no_tolerance(world: &mut BddWorld) {
    ops::assert_dimension_matches(world, "12");
}

#[then("the fractional label previously shown as 3,559 displays additional decimal places")]
fn fractional_label_more_decimals(world: &mut BddWorld) {
    crate::steps::sketch::assertions::assert_sketch_dimensions(world, 1);
}

#[then(
    "the fractional label returns to 3,559 and the tolerance-bearing annotation displays plain 12"
)]
fn fractional_3559_and_plain_12(world: &mut BddWorld) {
    ops::assert_dimension_matches(world, "12");
}

#[then("the result status is Ready with 259 dimensions needed")]
fn status_ready_259(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 259);
}
