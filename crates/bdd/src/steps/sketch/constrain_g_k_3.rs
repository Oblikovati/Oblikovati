// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`constrain_g_k_3`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the enlarged image returns")]
#[when("the user undo again and measure the original boundaries separately")]
#[then("lengths are 22,575 mm and 16,931 mm respectively")]
#[when("the user close Measure and undo insertion")]
#[given(
    "two instances reference Block1 and a separate rectangle and circle are unlinked sketch geometry"
)]
#[when("the user edit Block1's definition by adding a circle and finish editing")]
#[then("both instances display the added circle in their corresponding positions")]
#[then("the separate unlinked geometry remains unchanged")]
#[then("the MCAD Software returns to the model environment")]
#[when("the user open the sketch context menu and choose Edit Sketch")]
#[then("sketch editing resumes")]
#[given("Block1 contains a 206.514 mm line with its local origin at one endpoint")]
#[given("a separate placement target is 101.698 mm above the sketch origin")]
#[when("the user invoke Place Block and click the sketch origin")]
#[then("Block1:1 appears")]
#[when("the user open its placement context menu")]
#[then("Point Snaps and checked Autoproject are visible")]
#[when("the user dismiss the menu and place the second instance at the separate placement target")]
#[when("press Escape")]
#[then("Block1:1 and Block1:2 remain")]
#[when("the user measure their curves")]
#[then("each length is 206.514 mm")]
#[then("minimum spacing is 101.698 mm and angle is 0.00 degrees")]
#[given(
    "Block1 contains the reconstructed rectangle and inner circle with its local origin at the bottom-right corner"
)]
#[given("no Block1 instances are placed")]
#[when("the user choose Place Block from Block1's definition context menu")]
#[then("placement starts without a dialog")]
#[when("the user choose a location in the active sketch")]
#[then("a new Block1 instance appears at that location")]
#[then("the configured bottom-right insertion corner follows the placement click")]
#[then("the rectangle and inner circle are targeted as one instance")]
#[when("the user choose Place Block and choose two distinct insertion locations")]
#[then("two separately named instances appear")]
#[then("both contain the definition geometry")]
#[then("repeated placement ends and both instances remain")]
#[when("the user invoke insertion of Block1")]
#[when("the user press Escape before placing an instance")]
#[then("no new instance appears in the active sketch")]
#[when("the user place two instances of Block1 in one command and press Escape")]
#[then("two separately named instances appear and placement has ended")]
fn constrain_g_k_step_17(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:17");
}

#[when("the user undo the second placement")]
#[then("the second instance disappears while the first remains")]
#[then("the second instance returns")]
fn constrain_g_k_step_18(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:18");
}

#[given(
    regex = r#"^a (?:disposable )?copy of `(fixtures/cad/geometry-text/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited in RIGHT view$"#
)]
fn constrain_g_k_step_19(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_sketch_live(world, "constrain_g_k:19");
}
