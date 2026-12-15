// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `diagnostic_runner` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("diagnostic failure")]
fn fail_step(world: &mut BddWorld) {
    step_op(world, "app_diagnostic", "fail_step");
}
#[when("diagnostic action")]
fn action_step(world: &mut BddWorld) {
    step_op(world, "app_diagnostic", "action_step");
}
#[then("diagnostic action happened")]
fn verify_step(world: &mut BddWorld) {
    step_check(world, "app_diagnostic", "verify_step");
}
#[given(regex = r"^ambiguous diagnostic .+$")]
fn ambiguous_first(world: &mut BddWorld) {
    step_op(world, "app_diagnostic", "ambiguous_first");
}
#[given(regex = r"^ambiguous diagnostic value$")]
fn ambiguous_second(world: &mut BddWorld) {
    step_op(world, "app_diagnostic", "ambiguous_second");
}
#[given("diagnostic fixture is unavailable")]
fn unavailable_fixture(world: &mut BddWorld) {
    step_op(world, "app_diagnostic", "unavailable_fixture");
}
#[given("diagnostic fixture has a textual decline")]
fn textual_fixture_decline(world: &mut BddWorld) {
    step_op(world, "app_diagnostic", "textual_fixture_decline");
}
