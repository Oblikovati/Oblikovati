// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_d_e_2`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the base returns then the cylinder returns")]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open and the circle has been intersected with the base solid, then restored by Redo"
)]
#[given("the accepted Intersect result after Redo")]
#[when("its top face and cylindrical face are selected in Measure")]
#[then("the top face area is 7.069 square mm")]
#[then("the cylindrical face diameter is 3.000 mm and radius 1.500 mm")]
#[given(
    "`fixtures/cad/extrusion/extrusion-base-circle.opd` is open in Extrude with the circular profile selected"
)]
#[given("Advanced Settings offers Predict Boolean Operation")]
#[when("the user disables Predict Boolean Operation")]
#[when("the user specifies the Boolean operation and direction explicitly")]
#[then("the preview uses the specified operation and direction")]
#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with the source sketch for Extrusion1 made visible"
)]
#[when("the user starts Extrude and selects its closed region")]
#[when("the user confirms a valid second extrusion from the region")]
#[then("the source sketch is shared by both features")]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-dimension-pick.opd` is open with a rectangle and separate 3 mm circle dimensioned as d2"
)]
#[given("two disjoint closed loops and one rectangle selected for extrusion")]
#[given("the rectangular profile is selected in an active Extrude preview")]
#[when("the user opens the Distance A editor menu and chooses Measure")]
#[then("the status area asks the user to select a dimension to reference the parameter")]
#[when("the circle dimension annotation is picked")]
#[then("Distance A references d2 instead of adding another profile")]
#[then("a later pick produces invalid d2d2 and disabled OK")]
#[then("no new extrusion is accepted")]
#[given("the rectangle extrusion preview is open at Default direction")]
#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an active rectangular Extrude preview at Default direction"
)]
#[when("Flipped is selected in Direction")]
#[when("Symmetric is selected in Direction")]
#[when("Asymmetric is selected in Direction")]
#[then("Distance B and Taper B controls appear")]
#[then("the preview extends on both sides of the source plane")]
#[then("the preview changes its side or extent relative to Default direction")]
#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open in Extrude with its rectangle selected"
)]
#[given("the start reference is the sketch plane with both tapers zero")]
#[when("the user chooses Asymmetric and sets Distance A to 8 mm and B to 4 mm")]
#[then("the command is ready to accept")]
#[given("the rectangle extrusion preview is open with icon direction controls")]
#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an active rectangular Extrude preview and icon direction controls"
)]
#[when("the user opens the Direction menu")]
#[then("Selector Style offers Icons and Dropdown")]
fn features_d_e_step_9(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:9");
}

#[then("Icons is selected")]
#[when("the user chooses Dropdown")]
#[then("the Direction field displays Default")]
#[when("the user opens the Direction list")]
#[then("it offers Default, Flipped, Symmetric and Asymmetric")]
#[when("the user opens the Direction menu and chooses Icons")]
#[then("the four direction icons are visible again")]
#[given("Edit Feature is open for an existing extrusion")]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open with Edit Feature active"
)]
#[given("Extrusion1 in `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open for editing")]
#[given("Edit Feature with Distance A 8 mm")]
#[when("Tolerance is opened from its dropdown")]
#[when("the user opens Tolerance from the Distance A editor menu")]
#[then("Model Value is 8.000 mm and Type is Default")]
#[then(
    "Precision, evaluated-size controls, Upper and Lower fields, Hole and Shaft fields are visible"
)]
#[when("the Type list is opened")]
#[when("the user opens the Type choices")]
#[then(
    "it offers Default, Basic, Symmetric, Deviation, Limits-Stacked, Limits-Linear, MAX, MIN, Limits/Fits-Stacked, Limits/Fits-Linear, Limits/Fits-Show Size Limits and Limits/Fits-Show Tolerance"
)]
#[when("the Type list is dismissed and Cancel is clicked")]
#[when("the user cancels Tolerance")]
#[then("the extrusion panel remains at Distance A 8 mm")]
#[then("Distance A still shows 8 mm")]
#[when("the user opens the Distance A editor menu")]
#[then("it offers Measure, Select Feature Dimension, Parameters, Tolerance and List Parameters")]
#[when("the user chooses List Parameters")]
#[then("a list of parameters available in the active part appears")]
#[then("the extrusion edit closes without changing the feature")]
#[then("the accepted feature remains unchanged")]
#[when("the user opens the Distance A editor menu and chooses Select Feature Dimension")]
#[then("the status area asks the user to select a feature and then one of its dimensions")]
#[when("the user cancels the extrusion edit")]
#[when("the user opens the Distance A editor menu and chooses Parameters")]
#[then("a Parameters dialog opens for the active part")]
#[then(
    "the table includes parameter name, consumed-by, unit or type, equation, nominal value, tolerance and model value columns"
)]
#[then("the extrusion panel remains open")]
#[given("a fresh copy of `fixtures/cad/extrusion/profile-from-plane-3mm.opd` is open")]
#[given(
    "the user makes Sketch1 and Work Plane1 visible and selects the sketch's rectangular profile"
)]
#[given("Work Plane1 is parallel to and 3 mm from the sketch plane in the default direction")]
#[when("the user selects that work plane as From and specifies a distance of 8 mm")]
#[then("a valid extrusion starts at the work plane")]
fn features_d_e_step_10(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:10");
}

#[then("the other cap is 8 mm farther in the default direction")]
#[given("`fixtures/cad/revolve/revolve-profile.opd` is open in Extrude with a distance preview")]
#[when("the user drags the distance manipulator along the extrusion direction")]
#[then("Distance A changes with the viewport dimension and the preview depth")]
#[when("the user enters 8 mm in Distance A")]
#[then("the viewport dimension reads 8 mm and the preview returns to that depth")]
#[given("a fresh copy of `fixtures/cad/extrusion/profile-depth-4mm.opd` is open")]
#[given("the user makes Sketch1 visible and selects its rectangular profile")]
#[when("the user starts a fixed-distance extrusion and enters Depth * 2 into Distance A")]
#[then("the preview has a depth of 8 mm and OK is enabled")]
#[when("the user accepts the feature and changes Depth to 5 mm in the part parameters")]
#[then("the extrusion updates to a depth of 10 mm")]
#[given(
    "`fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with Extrusion1 and one solid body"
)]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with Edit Feature active for Extrusion1"
)]
#[given("Edit Feature is open for the captured solid extrusion")]
#[when("the user double-clicks Extrusion1 in the model browser")]
#[then("the Extrusion panel restores 1 Profile from 1 Sketch Plane")]
#[then("Distance A is 20 mm and a body name is displayed")]
#[then("Match Shape is visible and disabled")]
#[then("Taper A is 0 degrees with Match Shape checked and disabled")]
#[then("a 20 mm viewport preview appears")]
#[then("the panel closes and the committed solid remains unchanged")]
#[given("the user has entered a valid value in the active Properties field")]
#[then("the feature is committed and Properties closes")]
#[then("the value is applied to the preview and Properties remains open")]
#[given("a new part document is open for long feature history regression")]
#[when("the user builds a cylinder and applies fifty cuts to the same body")]
#[then("every feature in the long history is healthy")]
#[then("the modified base face keeps the same reference key across all fifty cuts")]
#[then("every reference key remains below the derived reference byte limit")]
#[given(
    "the rectangular and circular loops in `fixtures/cad/extrusion/extrusion-dimension-pick.opd` are visible in an active Extrude command"
)]
#[when(
    "the user chooses solid output and selects the interiors away from their dimension annotations"
)]
#[then("Profiles reports two selections and both regions have an extrusion preview")]
#[when("the user clears Profiles")]
#[then("Profiles requests selection again and OK is disabled")]
#[when("the user selects only the rectangle interior again")]
#[then("exactly one profile and its preview return")]
#[given("the finished sketch has two separate visible closed regions")]
#[given("Extrude is awaiting profile selection")]
#[when("the user clicks inside each region in turn without dragging")]
fn features_d_e_step_11(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:11");
}

#[then("Profiles shows 2 Profiles")]
#[then("the extrusion preview includes both regions")]
#[given("a 6 mm diameter cylinder 8 mm long with a 60 deg conical dimple cut into its end face")]
#[when(
    "a hexagon pocket is cut from the end face with offset-from-surface 3 mm from the conical face"
)]
#[then("the pocket floor lies 3 mm beyond the cone apex")]
#[then("the volume removed is about 27 mm3 for a 1.732 mm circumradius hexagon")]
#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open in a solid extrusion with its circular profile selected"
)]
#[when("the user changes the Boolean selector style from Icons to Dropdown")]
#[when("the user opens the Boolean dropdown")]
#[then("it offers Join, Cut, Intersect and New Solid")]
#[then("switching the selector style has not changed the currently selected operation")]
#[given("the rectangular sketch profile is selected for Extrude")]
#[given("the user saves a Extrude preset with Distance A set to 8 mm")]
#[given("the user accepts Extrude with Distance A set to 12 mm")]
#[given("the user reopens Extrude, reveals the preset row and selects the saved preset")]
#[when("the user cancels the uncommitted command draft")]
#[when("the user opens Extrude for a new feature")]
#[then("the panel starts with the command's built-in settings")]
#[then("the panel starts with the last-used command settings")]
#[then("the panel starts with the chosen named preset's settings")]
#[given(
    "the user saves two uniquely named presets and selects the first in the command's Properties panel"
)]
#[when("the user chooses Delete Current and confirms removal if prompted")]
#[then("that name is absent from the preset list")]
#[then("other presets remain available")]
#[given("for Revolve the long Y=0 sketch edge is the selected axis")]
#[when("the user saves the draft using the preset row add button and gives it a unique name")]
#[then("the named preset is selectable from the preset list")]
#[when("the user changes the main value and chooses Save Current")]
#[when("the user reselects the saved preset")]
#[then("the saved value is restored into the panel")]
#[when("the user chooses Rename Current and enters a different name")]
#[then("the list uses the new name for the same stored settings")]
#[given("Extrusion with Hide Presets checked")]
#[when("Hide Presets is unchecked from the panel menu")]
#[then("the No Preset row, plus and gear controls appear")]
#[when("the preset gear menu is inspected and dismissed")]
#[then("the menu offers sort-order and new-command-default choices")]
#[when("the user dismisses the menu without changing a choice")]
#[then("the feature Properties panel remains open")]
#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open in a disposable application profile"
)]
fn features_d_e_step_12(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:12");
}

#[given(
    "the user opens Extrude with the rectangular sketch profile selected and the preset row visible"
)]
#[given("Extrude is open with the rectangular profile selected, a valid draft and presets visible")]
#[when("the user opens Preset Settings")]
#[when("Hide Presets is restored")]
#[then("the preset row disappears")]
#[given("a valid feature is being edited and its Properties breadcrumb offers preview visibility")]
#[when("the user hides the preview using that control")]
#[then("the feature preview disappears while the input selections and values remain displayed")]
#[when("the user shows the preview again")]
#[then("it returns using the same definition")]
#[given("a solid whose two opposite sides are cylindrical faces about the same axis")]
#[given("a sketch on the plane midway between them contains a closed profile")]
#[when(
    "the user starts Extrude, sets Direction to Asymmetric, and chooses the To termination for both Distance A and Distance B"
)]
#[when("the user selects one cylindrical face for each distance")]
#[then("the preview extends the profile from the sketch plane to each selected face")]
#[then(
    "accepting creates a Join whose volume equals the profile area times the two distances to the faces, within 0.01 percent"
)]
#[given(
    "a solid with a planar face and a sketch whose closed profile lies between the face and the sketch plane"
)]
#[when("the user starts Extrude with Distance A set to To and the planar face selected")]
#[when("the user sets Distance B to a blind 4 mm in the opposite direction")]
#[then("the preview extends to the face in one direction and 4 mm in the other")]
#[then("accepting creates one feature that reports healthy")]
#[given("a solid with a cylindrical outer face and a sketch whose profile faces the cylinder axis")]
#[when("the user starts Extrude and chooses To with the cylindrical face selected")]
#[then("the preview ends on the cylinder surface, so the end face of the extrusion is curved")]
#[then("accepting creates a Join whose added volume is bounded by the cylinder")]
#[given("a part with two bodies and a sketch profile that points from one body toward the other")]
#[when("the user starts Extrude and chooses the To body termination with the second body selected")]
#[then("the preview ends on the surface of the selected body")]
#[then("accepting creates the feature and the model reports healthy")]
#[given("a solid and a sketch with one closed profile that lies inside the solid footprint")]
#[when(
    "the user starts a Cut extrusion, turns on Flip side to cut, and sets a 10 mm depth with a 20 degree taper"
)]
#[then(
    "the preview removes the material outside the profile within the depth and keeps the material inside"
)]
#[then("accepting reduces the part volume by the outside region only")]
#[given("a sketch with an outer loop and two inner loops that form three closed regions")]
#[when("the user starts Extrude and picks only the outer region and one inner region")]
#[then("Profiles shows 2 Profiles and the third region is not extruded")]
#[then("accepting creates one feature, not one per region")]
#[given("a sketch with one closed profile on the XY plane")]
#[when(
    "the user starts Extrude, sets Direction to Symmetric with a total distance of 19.4 mm, and enters a taper of 4 degrees"
)]
#[then(
    "the preview extends 9.7 mm to each side of the sketch plane with both walls leaning inward by 4 degrees"
)]
fn features_d_e_step_13(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:13");
}

#[then("accepting creates one feature whose volume equals the volume of the two tapered halves")]
#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open")]
#[given("a 23 mm cylinder is extruded from the XY plane")]
#[given("a sketch on a plane 23 mm beyond the cylinder base contains a closed profile")]
#[when("the user starts Extrude with that profile")]
#[when("the user chooses the offset-from-reference termination and selects the cylinder base face")]
#[when("the user enters an offset of 55 mm")]
#[then(
    "the preview ends on a plane parallel to the selected face and 55 mm from it, on the side away from the sketch"
)]
#[then("accepting creates a Join extrusion whose end face is 55 mm from the selected face")]
#[given("a 10 mm cylinder is extruded from the XY plane")]
#[when("the user adds fifty successive 1 mm hole cuts, each sketched on the base plane")]
#[then("every cut is accepted and every earlier feature still reports healthy")]
#[then("the part volume decreases after each cut")]
#[then("reopening the first cut for edit succeeds")]
#[given("a solid whose bottom face carries a sketch with a closed profile")]
#[when("the user starts a Cut extrusion with that profile")]
#[then("the preview removes material into the body without flipping the direction")]
#[then("accepting reduces the part volume")]
#[given(
    "a sketch contains two large arcs, four corner arcs and two lines whose consecutive ends coincide"
)]
#[given("the sketch reports Fully Constrained")]
#[when("the user extrudes the profile 32 mm with Join onto a solid below it")]
#[then("the extrusion is accepted and the model reports healthy")]
#[then("the added volume equals the profile area times 32 mm within 0.01 percent")]
#[given("a sketch closes a loop from an ellipse arc, two spline segments and two lines")]
#[when("the user extrudes that profile 4 mm with Join")]
#[then("the region selector lists the loop as one closed profile")]
#[given("a sketch-plane start and numeric distance")]
#[given("the numeric Distance A extrusion preview")]
#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected profile in an active Extrude preview"
)]
#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected profile and numeric Distance A preview"
)]
#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an uncommitted rectangular Extrude preview"
)]
#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with a selected rectangular profile and Default direction"
)]
#[when("the From reference control is activated")]
#[then("missing From and To references show Select Face")]
#[then("OK is disabled without a shaded solid preview")]
#[then("no reference means disabled OK")]
#[when("the reference control is restored")]
#[then("Sketch Plane and the numeric distance preview return")]
#[when("the user activates the termination control")]
#[then("a To reference selector appears")]
fn features_d_e_step_14(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:14");
}

#[given("a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with Sketch1 being edited")]
#[given("its rectangular profile has been selected by Extrude")]
#[given("a new part document is open for sketch-edit latency regression")]
#[when("the user builds the three-feature piston with cylinder, join, and cut")]
#[when("the user adds four lines to an unrelated sketch after each feature")]
#[then("every unrelated sketch edit avoids rebuilding or remeshing existing solids")]
#[then("every unrelated sketch edit stays within the latency budget")]
#[given("a feature Properties panel shows the accepted feature and its source sketch")]
#[when("the user chooses the source sketch in the breadcrumb")]
#[then("the source sketch becomes the active edit context")]
#[then("the breadcrumb distinguishes the current sketch from its parent feature")]
#[given("a new Standard (mm) part with no sketch")]
#[given("a copy of `fixtures/cad/revolve/revolve-blank.opd` is open with no sketch")]
#[when("Extrude is clicked and a displayed origin plane is selected")]
#[then("Sketch1 opens for profile creation")]
#[given("a rectangle was drawn in the sketch requested by Extrude")]
#[when("Finish Sketch is clicked")]
#[then("the Extrusion panel shows one selected profile")]
#[then("a solid preview displays Distance A of 10 mm")]
#[given("Default direction with a selected profile")]
#[when("Distance A is replaced with 0")]
#[when("the value is replaced with 8")]
#[then("a red error indicator appears and OK is disabled")]
#[then("the error clears and OK becomes available")]
#[given("the uncommitted rectangle extrusion preview")]
#[when("Cancel is clicked")]
#[then("the shaded preview disappears and Sketch1 remains")]
#[when("the user presses E")]
#[then("the extrusion panel reopens for the source sketch")]
#[given("a new part document is open for tangent-arc loop extrusion")]
#[when("the user authors the constrained tangent-arc and line loop on the XY plane")]
#[then("the sketch is fully constrained with zero degrees of freedom and zero redundancies")]
#[when("the user extrudes the tangent-arc loop profile by 55 mm")]
#[then("the extrusion feature is created from an 8-curve closed profile")]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open with its accepted untapered Extrusion1"
)]
#[given("the fixture contains its accepted untapered extrusion")]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/extrusion/extrusion-rect-8mm.opd\" is open in the part modeling workspace"
)]
#[given("the accepted untapered Extrusion1")]
#[when("Edit Feature is chosen from its browser context menu")]
#[given("Edit Feature is reopened")]
fn features_d_e_step_15(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:15");
}

#[when("the user opens the extrusion for editing")]
#[when("the user reopens the extrusion for editing")]
#[given("the user reopens the extrusion for editing")]
#[then("Distance A is retained as 8 mm and Taper A as zero degrees")]
#[then("Distance A is 8 mm and Taper A is zero")]
#[when("Taper A is replaced with 5 and OK is clicked")]
#[when("the user enters 5 degrees for Taper A and confirms the edit")]
#[given("the user edits Extrusion1, sets Taper A to positive 5 degrees, and accepts the edit")]
#[given("the user edits the fixture extrusion, sets Taper A to 5 degrees and accepts the edit")]
#[given("Extrusion1 has accepted positive taper of 5 degrees")]
#[then("the edited solid visibly widens toward the far end")]
#[then("the solid visibly widens toward its far end")]
#[when("Undo then Redo are invoked and Edit Feature is opened")]
#[then("the widening shape returns and Taper A shows 5 degrees")]
#[given("Edit Feature with Taper A 5 degrees")]
#[when("its sign control is clicked")]
#[when("the user reverses the taper sign")]
#[then("Taper A shows -5 degrees and the preview narrows")]
#[then("Taper A is -5 degrees and the preview narrows")]
#[when("Cancel is clicked and Edit Feature is reopened")]
#[when("the user cancels the edit and reopens the extrusion for editing")]
#[then("the retained value is positive 5 degrees")]
#[then("Taper A is 5 degrees")]
#[then("Taper A remains 5 degrees")]
#[given(
    "a cylinder 8 mm long and 6 mm in diameter with a circle of radius 1.91 mm sketched on its end face"
)]
#[when("a cut of depth 6 mm with an inward taper of 60 deg is added through the bridge")]
#[then("the cut ends at the cone apex 1.1 mm deep and removes about 4.2 mm3, as in SolidWorks")]
#[then("the result is one healthy solid with a conical face")]
#[then("a following extrude-to-offset-from-surface cut can reference that conical face")]
#[given("a part whose end face carries a circle sketch of radius 2.7 mm")]
#[when("a cut with extent through-all and a taper of 60 deg is added through the bridge")]
#[then(
    "the cut is created as in SolidWorks, where a draft is allowed with the Through All end condition"
)]
#[then("the error \"Extrude Taper A requires a distance extent\" is not raised")]
#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open in Extrude with the top circular profile selected"
)]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its circular profile on the existing solid"
)]
#[when("the user selects Through All and Cut in the direction into the base")]
#[when("the first auxiliary extent icon beside Distance A is clicked")]
#[then("direction shows Flipped and Boolean shows Cut")]
#[then("the displayed distance is parenthesized")]
#[then("the opening is retained")]
fn features_d_e_step_16(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:16");
}
