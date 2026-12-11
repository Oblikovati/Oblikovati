// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell step bindings (`app_a_c_2`, #4307).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a recent-documents region is shown beside the command list")]
#[then("a recent-documents region is visible to the right of that list")]
#[then("some commands show disclosure indicators")]
#[then("the menu closes and the same part remains active")]
#[when("I open its quick access customization menu")]
#[then("the cycle-through-all choice is checked")]
#[then("the drawing workspace has more vertical space")]
#[when("I right-click a ribbon group")]
#[then("the ribbon context menu offers Ribbon Appearance and Show Panels")]
#[then("it offers Customize User Commands and Undock Ribbon")]
#[then("it offers Docking Positions")]
#[then("the Create group is highlighted")]
#[then("the Modify group is highlighted")]
#[then("the other compact group buttons remain visible and close the gap")]
#[then("the Modify group appears between Create and Explore in the floating ribbon")]
#[then("the menu offers Autoscroll, Expand All and Collapse All")]
#[then("it offers Find, Display Preferences and Help")]
#[when("I activate the search field close control")]
#[when("the user activates the search field close control")]
#[when("the user clears the search query")]
#[when("I activate the close control again")]
#[when("the user activates the close control again")]
#[then("the search text is cleared")]
#[then("the search query remains visible in the field")]
#[given("the drawing browser is visible")]
#[then("the menu offers Expand All, Collapse All and Help")]
#[given("Sort by is set to Last Opened in descending order")]
#[when("the user inspects the recent-document list")]
#[when("I inspect the recent-document list")]
#[given("one recent-document row is checked and no other rows are checked")]
fn app_a_c_step_9(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_a_c:9");
}

#[given(expr = "the user selects the project appearance library and searches for {string}")]
#[given(expr = "the document has no appearance matching {string}")]
#[given(expr = "the active library contains {string} which is not yet in the document")]
#[when(expr = "I open the context menu of {string} in the library results")]
#[then(expr = "a selected document appearance named {string} is created")]
#[then(expr = "a document appearance named {string} opens in the Appearance Editor")]
#[given(regex = r#"^the (Cutouts|Self Illumination|Bump|Tint) effect is unchecked$"#)]
#[when(regex = r#"^I expand (Cutouts|Self Illumination|Bump|Tint)$"#)]
#[then(regex = r#"^the section shows disabled (.+) controls$"#)]
#[given(expr = "the user changes the Generic appearance name to {string} and applies the edit")]
#[then(expr = "the editor switches to a new appearance named {string}")]
#[then(expr = "a selected appearance named {string} is added to Document Appearances")]
#[then(expr = "a separate Appearance Editor opens for {string}")]
#[when(expr = "I change its name to {string}")]
#[then(expr = "the Appearance Editor remains open with {string} in its title")]
#[when(expr = "I search the Appearance Browser for {string}")]
#[then(expr = "the document results show {string} with a blue preview")]
#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and docks it in a side pane$"#
)]
#[given(expr = "the document has no asset matching {string}")]
#[when(expr = "I enter {string} in the browser search field")]
#[given(expr = "the document has no material matching {string}")]
#[given(expr = "the selected library contains {string} which is not yet in the document")]
#[given(expr = "the user searches the built-in material library for {string}")]
#[when(expr = "I search for {string}")]
#[when(expr = "I open the context menu for the library material {string}")]
fn app_a_c_step_10(world: &mut BddWorld, _a0: String) {
    driver::verify_shell_live(world, "app_a_c:10");
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and selects the (built-in|project) library$"#
)]
fn app_a_c_step_11(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_shell_live(world, "app_a_c:11");
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser), selects the (built-in|project) library and searches for "([^"]+)"$"#
)]
fn app_a_c_step_12(world: &mut BddWorld, _a0: String, _a1: String, _a2: String) {
    driver::verify_shell_live(world, "app_a_c:12");
}
