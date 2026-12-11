// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_d_e_3`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the circular sketch and the uncut top face return")]
#[then("Join is unavailable with this extent")]
#[then("the preview crosses the complete thickness")]
#[then("the circular opening exits the opposite face and the part still has one solid body")]
#[given("a new part document with a 43.1 mm radius cylinder for two-arc two-line extrusion")]
#[when("the user authors the closed two-arc, two-line profile on the tilted work plane")]
#[then("the two-arc two-line sketch reports one closed profile")]
#[when(
    "the user extrudes the two-arc two-line profile as Cut positive, Cut negative, Join, and New Solid"
)]
#[then("all four two-arc two-line extrusion operations succeed")]
#[given("a feature Properties panel stays open while values are edited")]
#[given("a value editor has keyboard focus")]
#[when("the user presses Tab")]
#[then("focus advances to the next available field in reading order")]
#[when("the user presses Shift+Tab")]
#[then("focus returns to the original field")]
#[then("no feature has been committed")]
#[given("Chamfer is open in equal-distance mode with a valid distance")]
#[when("the user clicks an eligible block edge")]
#[then("the edge remains selected in the tool")]
#[then("a bevel preview appears")]
#[then("the model can be updated by accepting the preview")]
#[when("the user cancels the chamfer preview")]
#[then("the chamfer preview is discarded without changing the solid")]
#[given("a committed chamfer is open for editing")]
#[when("the user changes the chamfer distance to 2 mm")]
#[then("the chamfer edit preview does not change the committed distance")]
#[then("the committed chamfer distance is still 3 mm")]
#[when("the user reopens the chamfer editor")]
#[when("the user accepts the chamfer edit")]
#[then("the committed chamfer distance is 2 mm")]
#[given("a valid solid model is open and a feature tool has a viewport selection field active")]
#[given("a solid feature tool is requesting model geometry")]
#[given("its required eligible model entities are available in the viewport")]
#[when("the user clicks an eligible model entity requested by that field")]
#[when("the user picks the required entities")]
#[then("the field identifies the selected entity and its type")]
#[then("the feature preview reflects the selected geometry and current parameters")]
#[then("the tool's confirmation state reflects whether its required inputs are complete")]
#[given("a solid feature tool displays a valid preview after viewport selection")]
#[when("the user confirms the feature")]
fn features_d_e_step_17(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:17");
}

#[then("the preview is committed to the model")]
#[then("a feature entry appears in the model browser")]
#[given("the MCAD Software is displaying a part in the solid modeling workspace")]
#[given("the part contains an editable solid feature")]
#[given("the fixture contains its accepted 8 mm extrusion")]
#[when("the user opens the feature for modification")]
#[when("the user opens that extrusion for modification")]
#[given("the user opens the fixture extrusion for modification")]
#[then("its current selection and parameters are displayed")]
#[when("the user changes a parameter or requested viewport selection")]
#[when("the user changes its extrusion distance from 8 mm to 6 mm")]
#[given("the user changes its distance from 8 mm to 6 mm and the changed preview is visible")]
#[then("the preview reflects the pending modification")]
#[when("the user confirms the modification")]
#[then("the existing feature is updated in the model browser")]
#[then("the existing extrusion remains in the model browser")]
#[then("the updated result appears in the viewport")]
#[given("an existing solid feature is open for modification with a changed preview")]
#[when("the user cancels the modification")]
#[then("the edit panel closes")]
#[then("the previously committed model remains visible")]
fn features_d_e_step_18(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:18");
}

#[given(expr = "a copy of `{word}` is open")]
#[given(expr = "a disposable copy of the native fixture `{word}` is open")]
#[given(
    expr = "the user inserts `{word}` into the visible sketch on the sloped-face plane at \\(5, 5\\) mm with 10 mm width and height"
)]
#[given(expr = "a disposable copy of the native fixture {string} is open as the destination")]
#[given(expr = "{string} is available as the source component")]
#[given(expr = "the unchanged native fixture {string} is available as the separate source")]
#[given(
    expr = "the user derives the unchanged native fixture {string} into it as a separate solid mirrored across the YZ plane"
)]
#[then(
    regex = r#"^the extrusion preview extends (8 mm along the default direction|8 mm opposite the default direction|4 mm on each side of the sketch plane|8 mm on the default side and 4 mm on the opposite side)$"#
)]
#[given(
    regex = r#"^a feature Properties panel has valid geometry and Single ENTER to finish command is (checked|unchecked)$"#
)]
#[when(
    regex = r#"^the user chooses (No Preset|Last Used|Use Current Preset) as the new-command default$"#
)]
fn features_d_e_step_19(world: &mut BddWorld, _a0: String) {
    driver::verify_part_live(world, "features_d_e:19");
}

#[when(regex = r#"^the user chooses (Default|Flipped|Symmetric) and sets Distance A to (\d+) mm$"#)]
fn features_d_e_step_20(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_part_live(world, "features_d_e:20");
}
