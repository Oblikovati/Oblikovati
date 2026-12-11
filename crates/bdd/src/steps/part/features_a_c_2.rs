// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_a_c_2`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the table returns.")]
#[given(
    "the user opens Create iPart, adds Extrusion1 d0, inserts a second member and accepts the table"
)]
#[when("Edit Table is selected and the second member d0 value is replaced with 12 mm")]
#[when("Enter and OK are pressed")]
#[then("the table displays 12 mm before closing")]
#[when("the second member is activated")]
#[then("the second member is checked.")]
#[given("the iPart table is open on Properties")]
#[when("Category is selected and added with >>")]
#[then("the table shows a Category column with blank cells for the two members.")]
#[given("the iPart table is open on Other")]
#[when("the add-value entry is clicked")]
#[then("a New Item0 column and matching default row values appear")]
#[when("the item name is changed to CaptureCode and committed")]
#[then("the column header displays CaptureCode and the rows still display New Item0.")]
#[given("the user adds the width parameter, accepts the table and reopens it for editing")]
#[given("the user adds Category and CaptureCode during the table edit")]
#[when("Cancel is clicked and Edit Table is opened again")]
#[then("those two columns are absent")]
#[then("the previously accepted width and Fillet1 values remain.")]
fn features_a_c_step_9(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:9");
}

#[given(expr = "a writable copy of `{word}` is open in 3D Model")]
#[given(expr = "the native fixture {string} is open")]
#[given(expr = "the native project {string} is active")]
#[given(expr = "the native part {string} is open")]
fn features_a_c_step_10(world: &mut BddWorld, _a0: String) {
    driver::verify_part_live(world, "features_a_c:10");
}
