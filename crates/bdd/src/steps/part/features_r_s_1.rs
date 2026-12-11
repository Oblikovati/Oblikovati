// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_r_s_1`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part contains a saved 1 mm raised Emboss1 from the circular top-face profile")]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/chamfer-first-candidate.opd\" is open with Chamfer1"
)]
#[when("the user opens Rectangular Pattern and selects Emboss1")]
#[when("the user opens Rectangular Pattern and selects Chamfer1")]
#[then("the input selector shows 1 Feature")]
#[when("the user selects an origin axis for Direction A")]
#[then("a patterned occurrence and direction indicator are previewed")]
#[then("OK becomes available")]
#[given("Rectangular Pattern is open with Emboss1 selected and two occurrences along the Y axis")]
#[when("the user reverses Direction A and enters 5 mm as the distance")]
#[then("a second raised circular occurrence appears below the original")]
#[then("Rectangular Pattern1 appears in the browser")]
#[given("a rectangular pattern using Chamfer1 and an origin axis is being configured")]
#[when("the user adds an irregular distance")]
#[then("a row appears with Select Members and a distance field")]
#[when("the user removes the row and later edit the created pattern")]
#[then("Creation Method offers Optimized, Identical, and Adjust")]
#[given(
    "the user creates Rectangular Pattern1 from Emboss1 with two occurrences at 5 mm along the reversed Y axis"
)]
#[given("Rectangular Pattern1 is open for editing")]
#[when("the user sets Direction B to the X axis with two occurrences and 5 mm distance")]
#[then("additional occurrences appear in the preview")]
#[then("the preview displays additional occurrences")]
#[when("the user accepts and reopens the pattern")]
#[then("Direction B shows the X axis, two occurrences and 5 mm")]
#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis and accepts"
)]
#[given("the two-direction pattern is reopened for editing")]
#[when("the user adds an irregular distance under Direction B and selects a preview occurrence")]
#[then("the row shows 1 Member")]
#[when("the user enters 3 and accepts the edit")]
#[when("the user reopens the pattern")]
#[then("the irregular row shows 1 Member and 3 mm")]
#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis, adds an irregular Direction B member at 3 mm and accepts"
)]
#[given("Rectangular Pattern1 is reopened with Direction A Number 2")]
#[when("the user chooses the first Direction A Distribution option and enters 3 for Number")]
#[then("Direction A shows Number 3, the first Distribution option and Distance 5 mm")]
#[then("Direction B still shows Number 2 and one irregular member at 3 mm")]
#[given(
    "the user edits Direction A to use the first Distribution option with three occurrences at 5 mm and accepts"
)]
#[given("Rectangular Pattern1 is open for editing with no Extents boundary")]
#[when("the user selects the top planar face as Boundary")]
#[then("the selector shows 1 Boundary and Offset and Inclusion become available")]
fn features_r_s_step_1(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:1");
}

#[when("the user chooses the third Inclusion option")]
#[then("Occurrence Base appears and OK is disabled")]
#[when("the user selects the origin Center Point")]
#[then("Occurrence Base shows 1 Point and OK is enabled")]
#[then("the MCAD Software reports Edit rectangular pattern failed")]
#[when("the user chooses Edit")]
#[then("the properties return with the boundary and occurrence base selected")]
#[when("the user cancels the pending edit")]
#[then("the properties close")]
#[when("the user enters 0 for Direction A Number")]
#[when("the user replaces it with 3")]
#[when("the user enters 0 for Direction A Distance")]
#[then("the model view returns")]
#[when("Repair Bodies is opened from the Surface panel")]
#[given("the user opens Repair Bodies from the Surface panel")]
#[given("the user opens Repair Bodies")]
#[then("a dialog displays a Bodies selector")]
#[then("OK is disabled before a body is selected.")]
#[given("the user creates a separate zero-offset surface from each of the six planar block faces")]
#[given("the user creates a seventh surface by offsetting the block top face outward by 1 mm")]
#[given("the toroidal solid and a surface body named Srf7 are visible")]
#[when(
    "the user clicks the toroidal solid, selects Srf7 in the browser, and clicks a visible surface"
)]
#[then("no qualifying selection is identified and OK remains disabled")]
#[given(
    "`fixtures/cad/import/stage-two-bodies-plus-import.py` stages a disposable native part and its source in a new directory"
)]
#[given("the staged copy of `fixtures/cad/import/two-bodies-plus-import-candidate.opd` is open")]
#[given("the converted STEP solid is present in the browser")]
#[when("the user selects it in Repair Bodies and clicks OK")]
#[then(
    "the MCAD Software opens the Repair environment and displays Repaired Geometry1 containing Solid1:1."
)]
#[given(
    "the user opens Repair Bodies, selects the converted STEP solid and accepts to enter Repair"
)]
#[when("the user clicks Find Errors, selects all bodies and clicks OK")]
#[then("the selected count is one and a green check appears beside Solid1:1")]
#[when("the user clicks Finish Repair")]
#[given("the user finishes Repair, retaining Repaired Geometry1")]
#[then("the MCAD Software returns to 3D Model with Repaired Geometry1 in the browser.")]
#[when("the user double-clicks it")]
#[then("the MCAD Software opens the Repair environment.")]
#[when("the user selects one four-edge planar face in Unstitch and clicks Apply")]
#[then("the selection clears and the browser shows two solid bodies and one surface body")]
#[when("the user chooses Body in Stitch, selects the repair body and clicks OK")]
#[then("the browser shows three solid bodies and the resulting entry is named Base3.")]
fn features_r_s_step_2(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:2");
}

#[given("Transfer Surface is open")]
#[when("the user checks Create New Composite")]
#[then(
    "the destination body selector, gap tolerance and Maintain as surface controls are disabled."
)]
#[when("the user opens Reverse Normal and selects a face")]
#[then("a direction arrow appears and Apply becomes enabled")]
#[when("the user chooses the second selection-mode icon")]
#[then("the status prompt asks for a lump to reverse.")]
#[given(
    "the user unstitches one four-edge planar face and stitches the repair body back into a solid named Base3"
)]
#[given("Reverse Normal is open with a four-edge planar face of Base3 selected")]
#[then("the normal arrow reverses and Base3 displays a warning indicator")]
#[when("the user clicks Apply again while the face remains selected")]
#[then("the arrow returns to its earlier direction and Base3 displays a green check.")]
#[given("the user reverses the normal of a four-edge planar face of Base3 once")]
#[when("the user runs Find Errors on the body")]
#[then("the MCAD Software reports four Face Orientation Issues")]
#[when("the user selects the body in Heal Errors and analyze at an allowable change of 0.010 mm")]
#[then("the dialog reports four errors fixed at that allowable change")]
#[then("the dialog closes and Base3 displays a green check.")]
#[when("the user opens Edit Regions")]
#[then("a Regions selector is shown and Apply is disabled before a selection")]
#[when("the user closes it and opens Extract Loop")]
#[then("a Loop selector, Delete Wires option and disabled Apply are shown.")]
#[when("the user opens Intersect Face")]
#[then("it shows Face and Body choices and two Method icons")]
#[when("the user opens Boundary Trim")]
#[then("Cutting Edges is active while Face or Loop and Apply are disabled initially")]
#[when("the user opens Extend Faces")]
#[then("an edge selector and a 0.250 mm distance are shown and Apply is initially disabled.")]
#[given("Boundary Patch is open in Repair with Automatic Edge Chain checked")]
#[given(
    "the converted body has a four-edge planar face whose source-space corners include (-20, -20, 0), (20, -20, 0) and (20, 20, 0) mm"
)]
#[when("the user selects the two straight face edges meeting at source-space (20, -20, 0) mm")]
#[then("two edge entries and a green preview appear and OK and Apply become enabled")]
#[then("the dialog and preview close.")]
#[when("Replace Face is opened")]
#[given("Replace Face is open")]
#[given("Replace Face is open without selections")]
#[then("Existing Faces and New Faces selectors and Automatic Face Chain are displayed")]
#[given("the user creates OffsetSrf1 by offsetting the top planar face outward by 1 mm")]
#[when("the original top face and the offset surface face are selected")]
#[then("OK becomes available.")]
fn features_r_s_step_3(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:3");
}

#[given(
    "the user revolves Sketch9 through 360 degrees about its centerline to create a separate toroidal solid"
)]
#[given("the user creates a separate offset surface 1 mm from an exposed planar block face")]
#[given("the toroidal solid and offset surface are visible")]
#[given(
    "Replace Face is open with a torus face selected as an existing face and the separate surface selected as a new face"
)]
#[then("the MCAD Software reports that creation of the Replace Face feature failed")]
#[when("Edit is clicked")]
#[then("the Replace Face dialog returns with selections visible")]
#[then("the Replace Face dialog closes.")]
#[when("Automatic Face Chain is checked")]
#[then("the checkbox is checked.")]
#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-boolean-base.opd` is open with its block and XZ sketch visible"
)]
#[given(
    "a writable copy of `fixtures/cad/revolve/revolve-boolean-base.opd` is open with the block and XZ sketch visible"
)]
#[given(
    "the rectangle in the visible XZ sketch is selected with its long edge at Z=10 mm as the axis for a full turn"
)]
#[when("OK is clicked with the first Boolean icon selected")]
#[then("Revolution1 appears with a protrusion on the existing solid")]
#[then("Revolution1 and its protrusion return")]
#[then("the browser shows Solid Bodies(1)")]
#[then("Solid Bodies(1) remains visible")]
#[then("the original block and the XZ sketch return")]
#[given(
    "I create and accept a full-turn Revolution1 using the XZ rectangle, its long edge at Z=10 mm as axis, and Join"
)]
#[when("Boolean selector style is changed to Dropdown")]
#[then("the current selection is named Join")]
#[then("Join Cut Intersect and New Solid are listed")]
#[when("Cut is selected and OK is clicked")]
#[then("the protrusion is replaced by a recess")]
#[given("I edit Revolution1, select Cut, accept it and reopen the feature for editing")]
#[when("Intersect is selected and OK is clicked")]
#[then("the large block is replaced by a small curved solid")]
#[then("Revolution1 and Solid Bodies(1) remain in the browser")]
#[given("I edit Revolution1 to Cut and accept it")]
#[given("I reopen Revolution1, change Cut to Intersect, accept it and reopen it for editing")]
#[when("New Solid is selected")]
#[then("Body Name displays Solid2 and a preview appears")]
#[then("the block and revolved shape are visible")]
#[given(
    "I create and accept a full solid Revolution1 from the rectangular profile using its long edge at Y=0 as the axis"
)]
#[when("Edit Feature is selected from its context menu")]
#[then("its profile axis and full angle setting are retained")]
#[when("Angle A is made editable and replaced with 90")]
#[then("Revolution1 remains with one solid body and a partial shape")]
#[then("the partial shape returns")]
fn features_r_s_step_4(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:4");
}

#[then("the full cylinder returns")]
#[given(
    "I edit Revolution1 to a 90 degree partial revolution, accept it and reopen it for editing"
)]
#[when("the angle is replaced by 4 then appended with 0 then 0")]
#[then("400 shows a red error marker and disables OK")]
#[when("the full revolution control is clicked")]
#[then("the angle displays the full 360 degree setting")]
#[then("the cylinder preview and enabled OK return")]
#[given("I reopen Revolution1 for editing with a valid full preview")]
#[when("the adjacent extent control is selected")]
#[then("From shows 1 Sketch Plane")]
#[then("To requests a face")]
#[given(
    "I create and accept a 90 degree solid Revolution1 using the rectangle region and its long Y=0 edge as axis"
)]
#[given(
    "I reopen Revolution1, select the alternate reference extent and attempt to select the YZ origin plane for To"
)]
#[given("the To reference remains unselected")]
#[then("the accepted partial Revolution1 solid returns")]
#[given("the rectangle profile is selected, Axis is empty and Angle A is set to 90 degrees")]
#[when("the output type control is clicked")]
#[then("Profiles displays 4 Curves")]
#[then("Body Name displays Srf1")]
#[when("the rectangle edge is selected as axis")]
#[then("an orange partial surface preview appears")]
#[given("Surface mode shows 4 Curves and 1 Axis and Angle A is 90 degrees")]
#[then("RevolutionSrf1 and Surface Bodies(1) appear")]
#[then("RevolutionSrf1 and its surface body return")]
#[then("Sketch1 remains and the surface disappears")]
#[given(
    "I create and accept a 90 degree surface revolution from the four rectangle curves using the long Y=0 edge as the axis"
)]
#[given("I reopen RevolutionSrf1 for editing")]
#[when("the Profiles clear control is clicked")]
#[then("selects Profiles is required and OK is disabled")]
#[then("1 Axis remains selected")]
#[when("the rectangle edge is clicked")]
#[then("Profiles displays 4 Curves and the valid preview returns")]
#[then("the panel closes and the accepted surface remains")]
#[then("the accepted asymmetric surface remains")]
#[given("Direction uses icon selector style")]
#[when("Dropdown is selected from Selector Style")]
#[then("Direction displays Default in a dropdown")]
#[when("that dropdown is opened")]
#[then("Default Flipped Symmetric and Asymmetric choices are visible")]
#[given("Angle A shows 90 degrees")]
fn features_r_s_step_5(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:5");
}

#[when("Asymmetric is selected")]
#[then("Angle B 45,00 deg is displayed with a changed preview")]
#[when("OK is clicked and the feature is reopened")]
#[then("Asymmetric and both angle values are retained")]
#[then("4 Curves and 1 Axis remain selected")]
#[given("I reopen Revolution1 for editing")]
#[given("I reopen Revolution1 for editing and switch Full off")]
#[when("Full is switched off and Angle A is set to -90 deg")]
#[then("a red validation indicator appears and OK is disabled")]
#[when("Angle A is set to 360.01 deg")]
#[when("Angle A is replaced with 360 deg")]
#[when("Angle A is set to 0 deg")]
#[when("Angle A is replaced with 0.01 deg")]
#[then("the field reports Out of Range and OK is disabled")]
#[then("the error indicator clears and OK is enabled")]
#[then("the indicator clears and OK is enabled")]
#[then("a validation indicator appears and OK is disabled")]
#[given("a solid and a sketch containing a closed profile and a centerline on one side of it")]
#[when("the user starts Revolve with Cut, the profile and the centerline as the axis")]
#[then("the preview removes the revolved volume from the body")]
#[when("I open Revolve")]
#[then(
    "the Revolution Properties panel opens at 280px default width with content-fitted height anchored upper-left clear of the ViewCube and XYZ Triad"
)]
#[then(
    "the compact header displays the Revolution breadcrumb with icon-only Preview Eye and Advanced Settings triggers"
)]
#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) with no text Preview button in the footer"
)]
#[given("a fresh copy of `fixtures/cad/revolve/revolve-blank.opd` is open with no sketch or solid")]
#[when("Revolve is invoked and a plane is selected")]
#[then("sketch creation is entered")]
#[when("a rectangle is drawn and Finish Sketch is clicked")]
#[then("Revolution shows 1 Profile and requests an Axis")]
#[when("Parameters is chosen from Angle A options")]
#[then("Parameters shows d0 consumed by RevolutionSrf1")]
#[then("its unit is deg and equation is 90 deg")]
#[then("its nominal and model values are 90")]
#[then("the Revolution property panel is visible again")]
#[given("a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open and Revolve is active")]
#[given("Revolution has its rectangular profile selected and no axis")]
#[when("the straight rectangle edge is selected")]
#[then("the Axis selector shows 1 Axis")]
#[then("a full cylindrical preview appears")]
#[given("a valid profile and the long rectangle edge at Y=0 are selected with editable Angle A")]
fn features_r_s_step_6(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:6");
}

#[when("Angle A is replaced with 0")]
#[then("a red error marker appears")]
#[then("the preceding preview remains visible")]
#[given("the profile and axis are selected, Angle A is zero and OK is disabled")]
#[when("the selected value is replaced with 9 then appended with 0")]
#[then("the field shows 90")]
#[then("the preview changes to a partial revolution")]
#[given("the profile and axis are selected and a 90 degree preview uses the first direction icon")]
#[when("the second direction icon is selected")]
#[then("the preview moves to the opposite side of the sketch")]
#[when("the third direction icon is selected")]
#[then("a different preview placement appears")]
#[given("the profile and axis are selected and Angle A is 90 degrees")]
#[when("the fourth direction icon is selected")]
#[then("Angle B displays 45,00 deg")]
#[then("both angle controls are visible")]
#[given(
    "the profile and axis are selected and the preferences menu is open over the uncommitted preview"
)]
#[then("the Revolution panel and preview close")]
#[then("Sketch1 remains without a solid body")]
#[then("Sketch1 remains and the solid disappears")]
#[when("R is pressed")]
#[then("Revolution reopens with 1 Profile and no selected axis")]
#[then("the full 360 degree setting and first direction are shown")]
#[given("the rectangular profile and its long edge at Y=0 are selected with the full-turn setting")]
#[then("Revolution1 and Solid Bodies(1) appear with a cylinder")]
#[then("Revolution1 and the solid return")]
#[given("the part has no visible unadaptive sketch")]
#[when("Rib is opened")]
#[then("the MCAD Software displays a tip requesting a visible unadaptive sketch or a new sketch")]
#[given("the user shells the block by removing its top face")]
#[given("the single-line Sketch2 on the XZ origin plane is visible")]
#[when("Rib is opened and acceptance is attempted with the displayed 1 mm thickness")]
#[then("the MCAD Software reports Create rib feature failed and offers Edit and Cancel")]
#[when("Edit is chosen and the other orientation is selected before acceptance is attempted")]
#[then("the MCAD Software again reports Create rib feature failed")]
#[when("the user cancels")]
#[then("the dialog closes without a Rib feature in the browser")]
#[given("the open-line sketch is visible and the Rib dialog is open without a selected profile")]
#[when("the user opens the Boss tab")]
#[then("Centers, Select All, Diameter, Offset and Draft Angle controls are shown")]
fn features_r_s_step_7(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:7");
}

#[when("the user opens the Draft tab")]
#[then("Hold Thickness offers At Top and At Root and a Draft Angle field is shown")]
#[when("the user selects At Root")]
#[then("the diagram changes to illustrate thickness held at the root")]
#[then("OK remains disabled without a profile")]
#[given("Sketch3 is visible and attached to the block side face on Y=0")]
#[given("its open line runs from (20, 0, 10) mm on the face to (50, 0, 10) mm beyond its edge")]
#[when("the user starts Rib and selects the Sketch3 line and the block as the solid")]
#[when("the user accepts with 1 mm thickness and Extend Profile enabled")]
#[then("the MCAD Software reports \"Create rib feature failed\"")]
#[then("cancelling the error returns to the model with the sketch visible")]
#[given("the second sketch containing an open line is visible and the Rib dialog is open")]
#[when("the user replaces Thickness with zero")]
#[then("zero is displayed in red")]
#[when("the user clicks OK and then cancels while the dialog remains open")]
#[then("the MCAD Software displays an out-of-range expression warning")]
#[when("the user dismisses the warning, replaces zero with 1, and clicks Cancel")]
#[then("the Rib dialog closes")]
#[given("Ruled Surface is open with Automatic Edge Chain checked")]
#[when("the user clicks one edge of the rectangular surface")]
#[then("the selection list contains its four edges and Apply is available.")]
#[given(
    "Ruled Surface is open in the first mode with Automatic Edge Chain selecting all four offset-surface edges"
)]
#[then("a surface body is added, the selection is cleared, and the dialog remains open.")]
#[given("Ruled Surface is open in the third mode with Automatic Edge Chain unchecked")]
#[when("the user selects one edge")]
#[then("the list contains one edge and Apply is disabled")]
#[when("the user chooses the Z Axis as Vector")]
#[then("a direction arrow appears and Apply becomes available.")]
#[given("the user applies a first-mode ruled surface using the offset-surface edge chain")]
#[given(
    "the user selects one offset-surface edge in the third mode with the Z Axis as Vector and a preview is present"
)]
#[when("the user reverses its direction")]
#[then("the direction arrow reverses")]
#[then("the dialog closes and the previously applied surface remains.")]
#[given("Ruled Surface is open in the second mode with Automatic Edge Chain unchecked")]
#[when("the user selects one edge and clicks Apply")]
#[then("another surface body is added and the selection clears.")]
#[given(
    "Ruled Surface is open in the third mode with one offset-surface edge and the Z Axis selected"
)]
#[when("the user replaces Distance with 20 and clicks Apply")]
#[then("another surface body is added and the dialog resets for another selection.")]
#[given(
    "the user creates Ruled Surface1 from one offset-surface edge in the third mode using the Z Axis and 20 mm distance"
)]
fn features_r_s_step_8(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:8");
}
