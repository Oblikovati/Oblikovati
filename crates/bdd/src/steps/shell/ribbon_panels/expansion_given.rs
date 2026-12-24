// SPDX-License-Identifier: GPL-2.0-only
//! The first states in the feature "ribbon panel expansion"; each sentence is a list of claims.

use crate::world::BddWorld;
use cucumber::{gherkin::Step, given};

#[given("the 3D Model Modify additional command area is open")]
#[given("the 3D Model Modify panel is expanded and unpinned")]
#[given("the 3D Model Modify panel's unpinned additional command area is open")]
#[given("the 3D Model tab is selected")]
#[given("the Constrain additional command area is open")]
#[given("the Constrain additional-command area is closed")]
#[given("the Constrain additional-command area is open")]
#[given("the Constrain panel's additional command area is closed")]
#[given("the Create additional-command area is closed")]
#[given("the Create panel's additional command area is closed")]
#[given("the Modify additional command area is unpinned")]
#[given("the Modify panel's additional command area is closed")]
#[given("the Options additional command area is closed")]
#[given("the Options additional command area is open and pinned")]
#[given("the Options additional command area is open and unpinned")]
#[given("the Options panel displays its additional commands")]
#[given("the Sketch Create panel's additional command area is open")]
#[given("the Sketch ribbon is expanded and the Constrain panel is visible")]
#[given("the Sketch ribbon is expanded and the Create panel is visible")]
#[given("the full 3D Model ribbon is visible with Modify unpinned")]
#[given("the full 3D Model ribbon is visible with the Modify panel")]
#[given("the full Sketch ribbon is selected")]
#[given("the full Sketch ribbon is visible")]
#[given("the full ribbon is displayed")]
#[given("the unpinned Modify additional command area is open")]
fn make_ribbon(world: &mut BddWorld, step: &Step) {
    super::setup::establish_step(world, step);
}
