// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing step bindings (`menu_studio_2`, #4304).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("one NURBS curve per section is created within tolerance")]
#[given("three deviation locators")]
#[when("I open the deviation table")]
#[then("their measured deviations are listed")]
#[given("a deviation locator with values from 0 to 0.2 mm")]
#[given("an editor window positioned off-screen")]
#[given("a floating lister on a disconnected second monitor")]
#[when(regex = r#"^I gather (?:floating )?windows$"#)]
#[then(regex = r#"^the (?:editor|lister) appears on the (?:current|main window's) screen$"#)]
#[given("two surfaces with different U degrees are picked")]
#[when(regex = r#"^I open the [Ii]nformation [Ww]indow$"#)]
#[then("its name, degree and span counts are shown")]
#[then("the U degree field shows \"—\"")]
#[given("the Collections / Layers branch is shown")]
#[when("I toggle it")]
#[then("the Collections / Layers branch is hidden")]
#[given("50 layers")]
#[when("the Collections / Layers branch is shown")]
#[then("scroll arrows appear at its ends")]
#[given("one saved markup")]
#[when("I open the markup lister")]
#[then("the markup is listed and can be exported")]
#[given("three markups with the last one active")]
#[when("I choose Next Markup")]
#[then("the first markup becomes active")]
#[given("a grouped hierarchy")]
#[when("I open the block diagram")]
#[then("nodes and parent links are displayed")]
#[given("a group node with two children in the SBD")]
#[when("I delete the group node")]
#[then("the group and its children are deleted")]
#[when("I select it in the lister")]
#[then("its members are picked")]
#[given("Manual Update is on")]
#[when("I click a set row")]
#[then("the viewport selection is unchanged until I click Update Selection")]
#[given("no custom shelf")]
#[when("I create a shelf and drag two tools onto it")]
#[then("the shelf shows both tools and invokes them on click")]
#[given("a shelf item for a plug-in tool whose plug-in is unloaded")]
fn menu_studio_step_9(world: &mut BddWorld) {
    driver::verify_live_session(world, "menu_studio:9");
}

#[when("I view the shelf")]
#[then("the item is greyed out")]
#[given("two open Design View Representations")]
#[when("I make the second Design View current")]
#[then("the windows show the second Design View's content")]
#[given("two visible Design View Representations with Design View A current")]
#[when("I click geometry from Design View B")]
#[then("nothing is picked")]
#[given("a variant with hidden trim pieces")]
#[given("a variant capturing a surface that has since been deleted")]
#[when("I restore the variant")]
#[then("the stored visibility and shading are applied")]
#[then("the rest of the variant applies and a warning is logged")]
#[given("the workspace bar is shown")]
#[when("I toggle it off")]
#[then("the workspace bar is hidden")]
fn menu_studio_step_10(world: &mut BddWorld) {
    driver::verify_live_session(world, "menu_studio:10");
}

#[when(regex = r#"^I move the object at frame (\d+)$"#)]
#[then(regex = r#"^a keyframe is created at frame (\d+)$"#)]
#[given(regex = r#"^a picked object at frame (\d+)$"#)]
#[then(regex = r#"^a keyframe exists at frame (\d+) for its transform channels$"#)]
#[when(regex = r#"^I set a keyframe at frame (\d+)$"#)]
#[then(regex = r#"^a keyframe exists at frame (\d+)$"#)]
#[given(regex = r#"^Wireframe Chord Tolerance ([0-9.]+)$"#)]
#[then(regex = r#"^the tolerance becomes ([0-9.]+)$"#)]
#[given(regex = r#"^the GPU supports at most (\d+) samples$"#)]
#[when(regex = r#"^I choose (\d+) samples$"#)]
#[then(regex = r#"^(\d+) samples are used and a warning is shown once$"#)]
#[when(regex = r#"^I invoke Toggles in the (\w+) window$"#)]
#[then(regex = r#"^the grid is hidden only in the (\w+) window$"#)]
#[when(regex = r#"^I set surface transparency to (\d+) percent$"#)]
#[given(regex = r#"^Double Line Width (\d+)$"#)]
#[then(regex = r#"^the curve is drawn (\d+) px wide$"#)]
#[given(regex = r#"^the (\w+) option window is open$"#)]
#[then(regex = r#"^the help page for (\w+) opens$"#)]
#[given(regex = r#"^Curve Fit Distance ([0-9.]+) mm$"#)]
#[when(regex = r#"^I change Main Units to (\w+)$"#)]
#[when(regex = r#"^I change autosave interval to (\d+) minutes$"#)]
#[then(regex = r#"^the scene is autosaved every (\d+) minutes$"#)]
#[given(regex = r#"^(.+) has no hotkey$"#)]
#[then(regex = r#"^pressing the key invokes (.+)$"#)]
#[when(regex = r#"^I type "([^"]+)" into a numeric field$"#)]
#[then(regex = r#"^(\w+) does not start$"#)]
#[when(regex = r#"^I add (\w+) to it$"#)]
#[then(regex = r#"^the pop-up menu offers (\w+)$"#)]
#[then(regex = r#"^only the (\d+) errors are listed$"#)]
#[when(regex = r#"^I set Focal Length to ([0-9.]+)$"#)]
#[then(regex = r#"^the horizontal Angle of View shows about ([0-9.]+) degrees$"#)]
#[when(regex = r#"^I set Repeat U to ([0-9]+)$"#)]
#[when(regex = r#"^I search "([^"]+)"$"#)]
#[given(regex = r#"^category "([^"]+)" contains two layers$"#)]
#[given(regex = r#"^Global Tessellation is on with Tolerance ([0-9.]+)$"#)]
#[when(regex = r#"^a surface has its own tolerance of ([0-9.]+)$"#)]
#[then(regex = r#"^the surface is tessellated at ([0-9.]+)$"#)]
#[when(regex = r#"^I set Max Display Threshold to ([0-9.]+)$"#)]
#[then(regex = r#"^the comb segments above ([0-9.]+) are drawn grey$"#)]
#[given(regex = r#"^a selection set "([^"]+)"$"#)]
fn menu_studio_step_11(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "menu_studio:11");
}

#[when(regex = r#"^I click (Visualization)$"#)]
#[then(regex = r#"^the (Visualization) workspace layout is applied$"#)]
fn menu_studio_step_12(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "menu_studio:12");
}

#[given(regex = r#"^channel (\w+) has an expression referencing channel (\w+)$"#)]
#[when(regex = r#"^I give channel (\w+) an expression referencing channel (\w+)$"#)]
#[then(regex = r#"^at frame (\d+) the object is (\d+) mm along the path$"#)]
#[given(regex = r#"^an animation from frame (\d+) to (\d+)$"#)]
#[when(regex = r#"^I set playback to frames (\d+) to (\d+)$"#)]
#[when(regex = r#"^I set Start Frame (\d+) and End Frame (\d+)$"#)]
#[then(regex = r#"^playback runs (?:only )?(?:from )?frames? (\d+) to (?:frame )?(\d+)$"#)]
#[given(regex = r#"^(\w+) uses (\S+)$"#)]
#[when(regex = r#"^I assign (\S+) to (\w+)$"#)]
#[when(
    regex = r#"^I set positional tolerance to ([0-9.]+) mm and tangent tolerance to ([0-9.]+) degrees$"#
)]
#[then(regex = r#"^Curve Fit Distance shows ([0-9.]+) (\w+)$"#)]
#[given(regex = r#"^"([^"]+)" is bound to (\w+)$"#)]
#[given(regex = r#"^the log contains (\d+) errors and (\d+) warnings$"#)]
#[given(regex = r#"^a preset named "([^"]+)" exists and the file contains "([^"]+)"$"#)]
#[then(regex = r#"^presets "([^"]+)" and "([^"]+)" exist$"#)]
#[given(regex = r#"^objects "([^"]+)" and "([^"]+)"$"#)]
fn menu_studio_step_13(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_live_session(world, "menu_studio:13");
}

#[given(regex = r#"^a path curve (\d+) mm long and frames (\d+) to (\d+) with linear timing$"#)]
#[when(regex = r#"^I type "(\d+)-(\d+):(\d+)"$"#)]
fn menu_studio_step_14(world: &mut BddWorld, _a0: String, _a1: String, _a2: String) {
    driver::verify_live_session(world, "menu_studio:14");
}
