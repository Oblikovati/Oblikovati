// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_r_s_3`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the second Seat icon")]
#[then("the diagram and Counterbore field show the seat dimensions")]
#[then("the counterbore seat remains selected")]
#[when("the user selects the fourth Seat icon")]
#[then("the Countersink field shows 90 degrees")]
#[then("the fourth Seat icon and angle remain selected")]
#[when("the user chooses the second Hole type and Loose fit")]
#[then("Fastener fields appear and the displayed width changes")]
#[when("the user selects the fourth Center Marks icon and accepts the edit")]
#[when("the user reopens Slot1")]
#[then("Loose fit and the fourth Center Marks icon remain selected")]
#[given("the user starts a new Slot with no position or target surface selected")]
#[when("the second End Mill icon is selected")]
#[then("a Point field appears showing 90 degrees")]
#[when("the first End Mill icon is selected")]
#[then("the Point field is hidden")]
#[when("iMate and Extend Start are checked")]
#[then("both checkboxes are selected")]
#[then("the Slot panel closes")]
#[given("its open sketch line is visible across the solid")]
#[when("the user opens Split and enables All Faces")]
#[when("the user selects the line as the tool")]
#[when("the user selects the visible sketch line")]
#[then("the tool selector displays 1 Curve and the faces selector displays 14 Faces")]
#[given(
    "the user opens Split, enables All Faces and selects the visible open sketch line as the tool"
)]
#[when("the user accepts Split")]
#[then("Split1 appears in the model browser and new edges are visible on the model")]
#[when("the user double-clicks Split1")]
#[when("the user reopens Split1")]
#[given("the user reopens Split1 for editing")]
#[given("Split1 is open for editing")]
#[then("its properties reopen with the curve and 14 faces selected")]
#[given("the user creates Split1 using the open sketch line with All Faces enabled")]
#[when("the user disables All Faces")]
#[then("the face selection is cleared and OK is unavailable")]
#[when("the user selects one planar face")]
#[then("the selector displays 1 Face and OK becomes enabled")]
#[then("the property panel closes and Split1 remains in the browser")]
#[given("the Split panel is in Faces mode")]
#[when("the user clicks the icon beside the Faces selector")]
fn features_r_s_step_17(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:17");
}

#[then("the selector changes to Solid")]
#[then("three Keep Side options appear")]
#[given("no other document with the same native identity is open")]
#[given("the part has two solid bodies and the rectangular body crossing XY is named Solid3")]
#[given("Split is in Solid mode")]
#[when("the user selects XY Plane as the tool and Solid3 as the solid")]
#[when("the user selects Work Plane1 as the tool and the rectangular solid")]
#[then("the selectors show 1 Work Plane and 1 Solid")]
#[when("the user accepts with the first Keep Side option selected")]
#[then("the Solid Bodies folder shows three bodies, including Solid4 and Solid5")]
#[then("the Solid Bodies folder shows two bodies")]
#[given(
    "the user creates Split1 in Solid mode using Work Plane1, the rectangular solid and the first Keep Side option"
)]
#[when("the user selects the second Keep Side option and clicks OK")]
#[then("the second option is selected")]
#[when("the user selects the third Keep Side option and clicks OK")]
#[then("the third option is selected")]
#[then("the work plane and solid selections are still present")]
#[given(
    "the user creates Split1 in Faces mode using the crossing sketch line and the top planar face"
)]
#[given("Split1 is open in Faces mode with one curve and one face")]
#[when("the user clears the tool")]
#[then("Split requests a tool and OK is disabled")]
#[then("Tool shows one curve and OK is enabled")]
#[when("the user clears the selected face")]
#[then("Split requests faces and OK is disabled")]
#[then("the Split panel closes")]
#[given(
    "the user creates separate zero-offset surface bodies from two adjacent planar faces of the block"
)]
#[given("the user hides the original solid so the two surfaces are selectable")]
#[given("Stitch is open without selected surfaces")]
#[when("the user selects one surface")]
#[then("the count is one and Apply remains disabled")]
#[when("the user selects Srf1 as a second surface")]
#[then("the count is two and Apply becomes available")]
#[given("the user opens Stitch and its Analyze tab")]
#[when("the user enables Show Edge Conditions and Show Near Tangent")]
#[then("both options are checked and their color legends remain visible")]
#[given("the part contains three surface bodies and a separate rounded body")]
#[given("the user hides the rounded body so the surfaces are selectable")]
#[given(
    "the user opens Stitch and selects the two coaxial surfaces centered at X = -100 mm, spanning Z = 0 to 10 mm and Z = 10 to 20 mm"
)]
#[given("Maintain as surface is checked")]
#[then("Stitch Surface1 and Srf4 appear and the surface body count increases from three to four")]
fn features_r_s_step_18(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:18");
}

#[then("remaining free edges are listed")]
#[then("the remaining free-edge list is populated.")]
#[given(
    "the user opens Stitch, selects both surfaces, checks Maintain as surface and clicks Apply"
)]
#[given("the Stitch dialog remains open")]
#[given("the user creates Stitch Surface1 from both surfaces with Maintain as surface checked")]
#[when("the user reopens it, enters 0.5 mm for Maximum Tolerance, and clicks Apply")]
#[when("the user clicks Done and reopens Stitch Surface1")]
#[then("the dialog displays 0.500 mm and 2 Selected.")]
#[given("the user creates a zero-offset surface from a vertical block side face crossing XZ Plane")]
#[given("the user hides the original solid")]
#[given("Trim Surface is open without selections")]
#[when("the user selects XZ Plane as the cutting tool and clicks a surface region")]
#[then("the region is highlighted and OK and Apply become available")]
#[given(
    "the user opens Trim Surface, selects XZ Plane as the cutting tool and selects a surface region for removal"
)]
#[when("the user clicks the control beside Remove")]
#[then("the highlighted region selection changes")]
#[given(
    "the user clicks the control beside Remove twice, restoring the original highlighted region"
)]
#[then("the dialog closes and the large vertical surface is no longer visible in the canvas")]
#[then("Trim Surface remains open with Cutting Tool active and OK and Apply disabled")]
#[given("the user creates Trim1 using XZ Plane and a selected removal region")]
#[when("the user edits Trim1, clicks the control beside Remove, and cancels")]
#[then("reopening Trim1 restores the highlighted removal region and enables OK")]
#[when("Advanced Properties is expanded")]
#[then("Optimize for Single Selection is shown unchecked")]
#[given("Sweep1 is open for editing with a valid preview")]
#[when("Optimize for Single Selection is checked and OK is clicked")]
#[then("the checkbox is shown unchecked")]
#[given(
    "the preset name Follow Path_0 deg_90 deg is available for creation in an isolated preference profile"
)]
#[given(
    "Sweep1 is open for editing with Follow Path, taper 0 degrees and twist 90 degrees entered"
)]
#[when("the preset plus control is clicked")]
#[then("a preset named Follow Path_0 deg_90 deg is shown")]
#[when("No Preset is selected and Twist is changed to 0")]
#[when("the saved preset is selected")]
#[then("the profile and path remain selected")]
#[given("the user edits Sweep1, enters 45 degrees for Twist and accepts")]
#[given("Sweep1 is reopened for editing and the Twist expression menu contains 45")]
#[when("45 is selected from the menu")]
#[then("the Twist field displays 45")]
#[when("the edit is cancelled")]
#[then("the existing Sweep1 solid remains")]
fn features_r_s_step_19(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:19");
}

#[then("OK and Help are available")]
#[when("OK is clicked")]
#[given("an existing solid has a circular profile on its top face")]
#[given("a straight path extending upward from the profile")]
#[when("Sweep is invoked and New Solid is selected")]
#[then("Body Name shows Solid2 and OK is enabled")]
#[then("Sweep1 and Solid Bodies(2) appear")]
#[when("Sweep1 is edited to Join and accepted")]
#[then("the raised boss remains and Solid Bodies(1) is shown")]
#[given(
    "the user creates Sweep1 by joining the circular profile along the outward straight path at zero taper"
)]
#[when("Sweep1 is edited to Cut and OK is clicked")]
#[then("an Edit Sweep Feature warning is displayed")]
#[then("its expanded detail reports that the feature did not change the number of faces")]
#[when("Cancel is clicked in the warning")]
#[then("the joined boss and one solid body return")]
#[given("Sweep1 is open for editing with its path and zero taper")]
#[then("the preview narrows toward its upper end")]
#[then("the preview widens toward its upper end")]
#[then("the edit closes")]
#[given("a circular sketch curve and a straight path are available")]
#[given("the user opens Sweep and selects the circular profile and straight path")]
#[when("the Sweep is switched to surface output")]
#[then("Profiles shows 1 Curve and Body Name shows Srf1")]
#[when("the Sweep is accepted")]
#[then("SweepSrf1 and Surface Bodies(1) appear")]
#[then("the Surface Bodies folder contains Srf1")]
#[then("Solid Bodies(1) remains")]
#[given("a surface Sweep is started with Guide orientation and no path or guide selected")]
#[when("the circular profile curve is selected")]
#[then("Profiles shows 1 Curve")]
#[then("Path and Guide still request geometry")]
#[when("the path sketch is clicked in the browser")]
#[then("Path still requests a curve or edge")]
#[then("the incomplete command closes")]
#[given("the part contains no sketches or solid bodies")]
#[given("its circle profile and straight path sketches are visible")]
#[when("Sweep is clicked")]
#[when("Sweep is invoked")]
#[then(
    "the MCAD Software displays a tip describing the geometry combinations required to create a sweep"
)]
#[then("the panel shows 1 Profile and 1 Curve")]
fn features_r_s_step_20(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:20");
}

#[then("a solid preview and enabled OK are displayed")]
#[then("Sweep1 and Solid Bodies(1) appear")]
#[then("Sweep1 and its solid return")]
#[when("Undo is invoked")]
#[then("the two sketches return without the solid")]
#[when("Redo is invoked")]
#[given(
    "the user creates Sweep1 from its circle profile and straight path with Follow Path orientation and 5 degrees taper"
)]
#[when("Sweep1 is reopened for editing")]
#[when("Sweep1 is reopened")]
#[then("1 Profile 1 Curve and taper 5 deg are retained")]
#[when("taper is replaced with 0")]
#[then("the preview changes to straight sides and OK is enabled")]
#[then("Sweep1 remains with one solid body")]
#[when("Follow Path is selected and Twist is set to 90 degrees")]
#[when("the edit is accepted")]
#[then("Sweep1 and its solid remain")]
#[then("Twist displays 90 deg")]
#[when("q is entered as the Twist expression")]
#[then("an error indicator appears and OK is disabled")]
#[when("the expression is replaced with 0")]
#[then("the error indicator disappears and OK is enabled")]
#[given("Sweep1 is open for editing with its profile and path selected")]
#[when("the path is cleared while editing")]
#[then("the path selector requests a curve or edge")]
#[then("the solid preview disappears and OK is disabled")]
#[then("the existing Sweep1 solid returns")]
#[then("reopening Sweep1 shows its profile and path retained")]
#[when("the profile is cleared")]
#[then("selects Profiles is shown and OK is disabled")]
#[then("the selected path remains")]
#[when("the circular region is selected again")]
#[then("1 Profile and the solid preview return")]
#[when("orientation selector style is changed to Dropdown")]
#[then("Follow Path Fixed and Guide are listed")]
#[given("the user selects Guide orientation without a guide reference")]
#[when("Guide is selected without a guide reference")]
#[then("selects Rail or Surfaces is required")]
#[when("Fixed is selected")]
#[then("a solid preview returns and OK is enabled")]
#[then("the Taper and Twist fields are absent")]
fn features_r_s_step_21(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:21");
}

#[then("Sweep1 and one solid body remain")]
#[when("the user starts a 3D sketch and invokes Helical Curve")]
#[when("the user picks two points for a helix axis and a helix start point")]
#[when(
    "the user sets Pitch and Revolution to diameter 20 mm, pitch 6 mm, revolutions 5 and taper 0 degrees"
)]
#[then("the viewport shows a five-turn helical preview and OK is enabled")]
#[when("the user clicks OK and finishes the 3D sketch")]
#[then("the helical sketch curve remains visible")]
#[when("the user creates a work plane normal to the helix at its endpoint")]
#[when("the user starts a 2D sketch on that plane")]
#[when(
    "the user draws a small circle visually centered at the helix endpoint and finishes the sketch"
)]
#[when(
    "the user invokes Sweep, chooses solid output and selects the circular region as the profile"
)]
#[when("the user selects the helical sketch curve as the path and chooses Follow Path orientation")]
#[then("Sweep shows 1 Profile and 1 Curve")]
#[then("a solid spring preview appears with OK enabled")]
#[then("a spring-shaped solid and Solid Bodies(1) appear")]
#[then(
    "expanding the Sweep in the Model browser shows the 3D path sketch and 2D profile sketch as children"
)]
#[given("the user creates a 20 mm diameter 5-turn helix with a 6 mm pitch in a 3D sketch")]
#[given(
    "the user creates a plane normal to the helix at its endpoint and draws a small circle visually centered there"
)]
#[given("the user creates a solid Sweep from the circle and helix using Follow Path orientation")]
#[when("the user edits the 3D sketch and opens Edit Helical Curve from the helix context menu")]
#[then("the dialog shows diameter 20 mm, pitch 6 mm and 5 revolutions")]
#[when("the user changes the diameter to 24 mm and accepts the helix edit")]
#[when("the user finishes the 3D sketch")]
#[then("the spring recomputes with the larger helix diameter")]
#[then("the Model browser still shows Sweep1 and Solid Bodies(1)")]
fn features_r_s_step_22(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:22");
}

#[given(expr = "a disposable copy of the native fixture {string} is open in 3D Model")]
#[when(expr = "Angle A is set to {string}")]
#[when(expr = "Angle A is replaced with {string}")]
#[given(expr = "a disposable copy of the native fixture {string} is open in Shape Generator")]
#[given(
    expr = "a disposable copy of the native fixture {string} is open in a Shape Generator study"
)]
#[given(expr = "a fresh MCAD Software session opens a disposable copy of `{word}`")]
#[when(expr = "the taper is changed to {int} degrees and the preview updates")]
fn features_r_s_step_23(world: &mut BddWorld, _a0: String) {
    driver::verify_part_live(world, "features_r_s:23");
}
