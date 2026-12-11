// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell step bindings (`app_s_u`, #4307).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a rectangular solid part and no active section view")]
#[given("a rectangular solid part with no active section view")]
#[given("the staged solid is visible and no section view is active")]
#[then("a plane preview and a toolbar with a Next arrow appear")]
#[then("a translucent plane, a section preview and a toolbar with Next appear")]
#[when("I activate Next")]
#[then("the status prompt requests another work plane or face for sectioning")]
#[when("I select a second perpendicular planar face")]
#[then("the toolbar offers Section Plane 1 and Section Plane 2 controls")]
#[then("the second plane and its section preview are displayed")]
#[then("the model preview shows section surfaces at the two planes")]
#[then("the toolbar disappears and the quarter section remains displayed")]
#[then("both section faces have a distinct cut-surface appearance")]
#[given("the user creates and accepts a Quarter Section View using two perpendicular planar faces")]
#[given(
    "the user requests Quarter Section View again, chooses Yes to edit and advances to the second plane"
)]
#[given("an accepted quarter section is open for editing at its second plane")]
#[when("I select Three Quarter Section View in the viewport toolbar")]
#[then("the preview changes to the three-quarter section mode")]
#[then("the section plane and toolbar remain available")]
#[then("the previously accepted quarter section is restored")]
#[given("the user expands the assembly-independent part Origin branch in the model browser")]
#[given("the user expands the part Origin branch in the model browser")]
#[when("I select the YZ origin work plane in the browser")]
#[when("I activate Next and select the XZ origin work plane in the browser")]
#[then("the toolbar closes and the three-quarter section remains displayed")]
#[when("I choose Three Quarter Section View and select the YZ origin work plane in the browser")]
#[then("the selected work plane is highlighted")]
#[then("the first-plane editing toolbar appears")]
#[given("a section view is active")]
#[when("I request another section view and cancel the existing-section prompt")]
#[then("the existing section view remains displayed")]
#[when("I request another section view and choose No in the existing-section prompt")]
#[then("the existing section is removed and setup for a new section begins")]
#[when("I choose Delete Section View")]
#[then("the complete unsectioned model is displayed")]
#[when("I create and accept a half section through a planar face of the solid")]
#[when("I save the part and close it")]
#[when("I reopen the saved part in the same design view")]
#[then("the section view state follows the saved design view")]
#[given("the user creates a visible work plane offset 5 mm from a planar face")]
fn app_s_u_step_1(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_s_u:1");
}

#[given("a sectioned part with a visible work plane")]
#[when("I turn off User Work Planes in Object Visibility")]
#[when("I turn User Work Planes back on")]
#[then("the work plane is hidden")]
#[then("the work plane is displayed again")]
#[then("the sectioned solid remains displayed")]
#[given("the user reopens the section, moves the plane by 5 mm and accepts the edit")]
#[given("the MCAD Software has a rectangular solid with an accepted half section")]
#[given("the section has been moved through the solid using a nonzero Move value")]
#[when("the user requests Half Section View and chooses Yes to edit the existing section")]
#[then("the cut surface remains displayed in its accepted position")]
#[then("the previously accepted cut remains displayed")]
#[then("the Move field displays 0.000 mm")]
#[when("the user cancels the edit without moving the section")]
#[given(
    "a writable disposable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open in a fresh MCAD Software session with isolated default preferences"
)]
#[given("the solid is visible, no section view is active, and the user selects the View ribbon")]
#[given("no section view is active")]
#[when("I open the section-view menu")]
#[then("it lists Quarter Section View, Half Section View and Three Quarter Section View")]
#[then("Delete Section View is disabled")]
#[then("Delete Section View is enabled")]
#[when("I choose Half Section View")]
#[when("I choose Quarter Section View")]
#[when("I choose Three Quarter Section View")]
#[then("the status prompt requests a work plane or face for sectioning")]
#[when("I select a planar face of the solid")]
#[when("I select a planar face")]
#[then("the selected face is highlighted blue")]
#[then("a translucent section plane and clipped model preview appear")]
#[then("a compact viewport toolbar offers Flip, Move, Rotate, an offset field, accept and cancel")]
#[then("the offset field initially displays zero millimeters")]
#[then("the model remains visually sectioned with a distinct cut surface")]
#[then("the model browser has no new modeling feature for the section")]
#[given("the user creates and accepts a Half Section View using a planar face")]
#[given("a half section view is active in the current design view")]
#[then("a dialog says that a section view already exists")]
#[then("it offers Yes to edit the existing section, No to replace it, and Cancel")]
#[then("the dialog offers a message preference selector")]
#[then("the existing section opens for editing with its plane and viewport toolbar")]
#[given("the user requests Half Section View again and chooses Yes to edit the existing section")]
fn app_s_u_step_2(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_s_u:2");
}

#[given("an existing half section is open for editing")]
#[when("I activate Flip")]
#[then("the opposite side of the section plane is displayed in the preview")]
#[then("the plane and editing toolbar remain visible")]
#[given(
    "the user requests Half Section View again, chooses Yes to edit the section and selects Move"
)]
#[given("an existing half section is open for editing in Move mode")]
#[when("I enter 5 mm in the offset field and leave the field")]
#[then("the section plane moves")]
#[then("the clipped model preview updates")]
#[then("the offset field displays 5 mm")]
#[when("I choose Rotate")]
#[then("an angular manipulator appears on the section plane")]
#[then("the numeric field displays an angle initially at zero degrees")]
#[when("I enter 30 degrees and leave the field")]
#[then("the plane rotates and the clipped model preview updates")]
#[given(
    "the user reopens it for editing, flips the section, sets a 5 mm offset and sets a 30 degree rotation"
)]
#[given("I have changed the flip, offset and rotation in the preview")]
#[when("I cancel the editing toolbar")]
#[then("the toolbar and manipulation plane disappear")]
#[then("the previous accepted section display is restored")]
fn app_s_u_step_3(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_s_u:3");
}
