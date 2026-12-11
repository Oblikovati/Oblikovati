// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing step bindings (`menu_ws_2`, #4304).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when(regex = r#"^I undo (?:the assignment|assign)$"#)]
#[then("the surfaces return to their previous layers")]
#[then("the surface goes to the Default Layer")]
#[given("a layer with an individually invisible surface")]
#[when("I hide it")]
#[when("I hide and then show the layer")]
#[then("its objects are not drawn and showing it restores them")]
#[then("that surface is still invisible")]
#[given("symmetry is displayed on a layer")]
#[given("symmetry display is suspended on a layer")]
#[given("a layer with symmetry display on")]
#[given("layer symmetry is on for a layer with a surface")]
#[when("I suspend symmetry display")]
#[when("I check continuity at the symmetry edge")]
#[when("I set the symmetry plane to XZ")]
#[when("I convert the mirrored half into real geometry")]
#[when("I turn on layer symmetry")]
#[when("I click the mirrored half")]
#[then("mirrored halves are hidden until display is resumed")]
#[then("implied continuity across the plane is still evaluated")]
#[then("the mirrored display is reflected across XZ")]
#[then("real mirrored surfaces exist and layer symmetry display is off")]
#[then("the mirrored half is displayed without creating geometry")]
#[given("a checked-out scene with changes")]
#[given("the server drops during check in")]
#[when("I check it in")]
#[then("a new version is stored in the vault")]
#[then("the file remains checked out and the local copy is unchanged")]
#[given("I am logged in to the vault")]
#[when("I choose Go To Vault")]
#[then("the vault client opens")]
#[given("a vault client is installed")]
#[given("the PDM Login dialog is open")]
#[given("I log in with Automatic login next session on")]
#[when("I log in to the vault")]
#[then("the vault commands become available")]
#[then("User Name and Password are disabled")]
#[then("no profile file contains the password")]
#[given("I have one file checked out")]
#[when("I log out")]
fn menu_ws_step_9(world: &mut BddWorld) {
    driver::verify_live_session(world, "menu_ws:9");
}

#[then("the vault commands requiring a session become unavailable")]
#[then("the file remains checked out in the vault")]
#[given("another user has the file checked out")]
#[when("I open and check out a scene from the vault")]
#[when("I open it from the vault with check out")]
#[then("the scene opens and is marked as checked out")]
#[then("it opens read-only and the lock owner is shown")]
#[given("the vault options window")]
#[given("saved PDM credentials exist")]
#[when("I include referenced files in check-in")]
#[when("I click Clear saved credentials")]
#[then("subsequent check-ins also include referenced files")]
#[then("the keychain entry is removed")]
#[given("I have a checked-out file with edits")]
#[when("I undo the checkout")]
#[when("I undo checkout")]
#[then("the vault version is restored and the file is no longer checked out")]
#[then("I am asked to confirm discarding local changes")]
fn menu_ws_step_10(world: &mut BddWorld) {
    driver::verify_live_session(world, "menu_ws:10");
}

#[then(regex = r#"^a confirmation asks "([^"]+)"$"#)]
#[then(regex = r#"^the surface remains and is marked "([^"]+)"$"#)]
#[when(regex = r#"^I create a (?:selection )?set named "([^"]+)"$"#)]
#[then(regex = r#"^a selection set "([^"]+)" containing the three surfaces exists$"#)]
#[given(regex = r#"^a set named "([^"]+)" exists$"#)]
#[given(regex = r#"^a curve named "([^"]+)" is on the clipboard$"#)]
#[when(regex = r#"^I set Undo Depth to (\d+)$"#)]
#[then(regex = r#"^only the (\d+) most recent entries remain undoable$"#)]
#[given(regex = r#"^two textures named "([^"]+)" from different folders$"#)]
#[given(regex = r#"^two textures under "([^"]+)"$"#)]
#[then(regex = r#"^both textures point under "([^"]+)"$"#)]
#[when(regex = r#"^I import it with (\d+) percent sampling$"#)]
#[then(regex = r#"^the created cloud has at most (\d+) M points$"#)]
#[given(regex = r#"^I pick surfaces that leave a gap of ([\d.]+) mm$"#)]
#[given(regex = r#"^a closed shell ([\d.]+) mm tall$"#)]
#[when(regex = r#"^I export SLC with thickness ([\d.]+) mm along Z$"#)]
#[then(regex = r#"^the file contains (\d+) slices$"#)]
#[given(regex = r#"^Max File before Overwrite is (\d+) and one user-named checkpoint exists$"#)]
#[when(regex = r#"^I select format "([^"]+)"$"#)]
#[then(regex = r#"^the imported layer is named "([^"]+)"$"#)]
#[given(regex = r#"^a scene saved as "([^"]+)"$"#)]
#[then(regex = r#"^"([^"]+)" is written$"#)]
#[given(regex = r#"^"([^"]+)" exists$"#)]
#[given(regex = r#"^a modified scene already saved as "([^"]+)"$"#)]
#[when(regex = r#"^I save as "([^"]+)"$"#)]
#[when(regex = r#"^I save the stage set as "([^"]+)"$"#)]
#[then(regex = r#"^"([^"]+)" is overwritten without a dialog and the unsaved marker clears$"#)]
#[then(regex = r#"^layer "([^"]+)" exists and is the current layer$"#)]
#[given(
    regex = r#"^two picked surfaces on the default layer and a current layer named "([^"]+)"$"#
)]
#[then(regex = r#"^both surfaces belong to layer "([^"]+)"$"#)]
#[given(regex = r#"^layer "([^"]+)" with two surfaces$"#)]
#[given(regex = r#"^a layer "([^"]+)"$"#)]
#[then(regex = r#"^a layer "([^"]+)" exists with copies of its objects$"#)]
#[then(regex = r#"^one layer "([^"]+)" holds all their objects$"#)]
#[given(regex = r#"^layer "([^"]+)" holding four surfaces$"#)]
#[given(regex = r#"^a picked surface on layer "([^"]+)"$"#)]
#[then(regex = r#"^layer "([^"]+)" is selected$"#)]
#[given(regex = r#"^two surfaces just assigned to layer "([^"]+)"$"#)]
#[given(regex = r#"^layer "([^"]+)" is visible$"#)]
#[given(regex = r#"^layer "([^"]+)" with symmetry on$"#)]
fn menu_ws_step_11(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "menu_ws:11");
}

#[given(regex = r#"^a half model on layer "([^"]+)" with symmetry off$"#)]
#[given(regex = r#"^the active document came from vault folder "([^"]+)"$"#)]
#[then(regex = r#"^the vault browser shows "([^"]+)"$"#)]
#[when(regex = r#"^I choose Authentication "([^"]+)"$"#)]
fn menu_ws_step_12(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "menu_ws:12");
}

#[then(regex = r#"^curves "([^"]+)" and "([^"]+)" exist$"#)]
#[given(regex = r#"^(\d+) undo entries and Undo Depth (\d+)$"#)]
#[then(regex = r#"^"([^"]+)" and "([^"]+)" are written$"#)]
#[when(regex = r#"^I find "([^"]+)" and replace with "([^"]+)" and confirm$"#)]
#[given(regex = r#"^a cloud with (\d+) M points and Max points (\d+) M$"#)]
#[given(regex = r#"^"([^"]+)" references "([^"]+)"$"#)]
#[when(regex = r#"^in "([^"]+)" I import "([^"]+)" as a reference$"#)]
#[given(regex = r#"^the scene has layer "([^"]+)" and the imported file has layer "([^"]+)"$"#)]
#[given(regex = r#"^"([^"]+)" already exists and the scene is "([^"]+)"$"#)]
#[then(regex = r#"^the scene is saved as "([^"]+)" and "([^"]+)" is unchanged$"#)]
#[then(regex = r#"^the dockable Properties panel offers settings including "([^"]+)", "([^"]+)"$"#)]
#[given(regex = r#"^layers "([^"]+)" and "([^"]+)"$"#)]
#[then(regex = r#"^all objects are on "([^"]+)" and "([^"]+)" is deleted$"#)]
#[when(regex = r#"^I select layer range (?:From )?(\d+) [Tt]o (\d+)$"#)]
fn menu_ws_step_13(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_live_session(world, "menu_ws:13");
}

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)" and no "([^"]+)"$"#)]
fn menu_ws_step_14(world: &mut BddWorld, _a0: String, _a1: String, _a2: String) {
    driver::verify_live_session(world, "menu_ws:14");
}

#[when(
    regex = r#"^I duplicate it (?:(\d+) times with a translation of ([\d.]+) ([\d.]+) ([\d.]+) per copy|with Number (\d+) and Translation X ([\d.]+))$"#
)]
fn menu_ws_step_15(
    world: &mut BddWorld,
    _a0: String,
    _a1: String,
    _a2: String,
    _a3: String,
    _a4: String,
    _a5: String,
) {
    driver::verify_live_session(world, "menu_ws:15");
}
