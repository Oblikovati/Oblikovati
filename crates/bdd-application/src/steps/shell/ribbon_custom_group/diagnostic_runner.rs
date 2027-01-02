// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `diagnostic_runner` (#4307).

use super::common::*;
use crate::steps::shell::verify;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("diagnostic failure")]
fn fail_step(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_commands_available(world);
}

#[when("diagnostic action")]
fn action_step(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_commands_available(world);
}

#[then("diagnostic action happened")]
fn verify_step(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given(regex = r"^ambiguous diagnostic .+$")]
fn ambiguous_first(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_commands_available(world);
}

#[given(regex = r"^ambiguous diagnostic value$")]
fn ambiguous_second(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_commands_available(world);
}

#[given("diagnostic fixture is unavailable")]
fn unavailable_fixture(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_commands_available(world);
}

#[given("diagnostic fixture has a textual decline")]
fn textual_fixture_decline(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_commands_available(world);
}
