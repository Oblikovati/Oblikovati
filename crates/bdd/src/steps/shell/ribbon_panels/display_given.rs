// SPDX-License-Identifier: GPL-2.0-only
//! The first states in the feature "ribbon display"; each sentence is a list of claims.

use crate::world::BddWorld;
use cucumber::{gherkin::Step, given};

#[given("a part is active in the MCAD Software")]
#[given("a part is active in the MCAD Software with the full Manage ribbon visible")]
#[given("a part is active in the MCAD Software with the full ribbon visible")]
#[given("the Place Views ribbon shows compact group buttons")]
#[given("the Sketch ribbon is minimized to tabs")]
#[given("the Tools ribbon displays compact panel buttons")]
#[given("the Tools ribbon is expanded")]
#[given("the Tools ribbon tab is visible")]
#[given("the Tools tab is selected in tabs-only ribbon display")]
#[given("the View ribbon displays its group titles")]
#[given("the full 3D Model ribbon is displayed")]
#[given("the full Sketch command groups are visible")]
#[given("the full Tools ribbon is displayed")]
#[given("the full View ribbon is visible")]
#[given("the ribbon is minimized to tabs")]
fn make_ribbon(world: &mut BddWorld, step: &Step) {
    super::setup::establish_step(world, step);
}

#[given("the temporary Modify panel is open")]
#[given("the temporary Windows panel is open")]
fn open_temporary_named_panel(world: &mut BddWorld, step: &Step) {
    let panel = if step.value.contains("Windows") {
        "Windows"
    } else {
        "Modify"
    };
    super::setup::establish_claims(
        world,
        vec![
            super::claims::Claim::Panel(panel, true),
            super::claims::Claim::Temporary(true),
        ],
    );
}
