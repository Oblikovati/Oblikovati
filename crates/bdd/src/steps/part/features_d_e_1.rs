// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_d_e_1`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("no visible 2D sketch with an inserted image exists in the part")]
#[when("Decal is opened")]
#[then("the MCAD Software shows a tip requesting a visible 2D sketch with an inserted image.")]
#[given("the user extrudes the closed trapezoid 20 mm in the positive Z direction")]
#[given("Decal is open")]
#[then("the Image and Face selectors are empty and OK is disabled.")]
#[then("Automatic Face Chain is checked and Wrap to Face is unchecked.")]
#[when("the user selects the inserted image")]
#[then("the Image selector shows 1 Image.")]
#[when("the user selects the sloped face")]
#[then("Face shows 1 Face and OK becomes enabled.")]
#[then("Wrap to Face is disabled for the selected face.")]
#[given("Decal is open with the fixture image and sloped face selected")]
#[given("Automatic Face Chain is enabled")]
#[then("the properties close and Decal1 appears in the browser.")]
#[given("the user creates Decal1 from the inserted image and the sloped face")]
#[when("the user double-clicks Decal1")]
#[then("the properties show 1 Image and 1 Face with Automatic Face Chain checked.")]
#[when("the user clears Automatic Face Chain and clicks Cancel")]
#[then("the properties close.")]
#[given("Delete Face is open with no face selected")]
#[given("Delete Face is open on the cylindrical solid")]
#[when("the user clicks a face on the part")]
#[then("the face is highlighted, the selector shows 1 Face, and OK becomes enabled.")]
#[given("a separate reconstructed cylindrical surface is centered at X = -10 mm")]
#[given("the part has three solid bodies and one surface body")]
#[given("its cylindrical body has an exposed lower circular end face centered at (10, 15, -10) mm")]
#[given(
    "Delete Face is open with the lower circular face selected and Heal Remaining Faces enabled"
)]
#[then("the MCAD Software reports âCreate DelFace feature failedâ and offers Edit and Cancel.")]
#[when("the user clicks Edit")]
#[then("the properties return with the face selected and healing still enabled.")]
#[given("the user attempts the deletion and chooses Edit after the failure")]
#[given("Delete Face has returned with that face selected and healing enabled")]
#[when("the user clears Heal Remaining Faces and clicks OK")]
#[then("the properties close and the selected face is removed from the displayed model.")]
#[then("the browser shows two solid bodies and two surface bodies in this part.")]
#[given("Delete Face contains one selected face and OK is enabled")]
#[when("I click the clear control in the Faces selector")]
#[then("the selector returns to Select Faces and OK is disabled")]
#[when("I select its curved side face and then its top face")]
fn features_d_e_step_1(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:1");
}

#[then("the Faces selector displays 2 Faces and OK is enabled")]
#[when("I enable Heal Remaining Faces and clear the face selector")]
#[then("Heal Remaining Faces remains checked")]
#[when("the user clicks Derive")]
#[then("the MCAD Software opens a component file picker.")]
#[when("the user selects and opens the native source component")]
#[then("the Derived Part dialog opens with an object tree and preview.")]
#[given("the Derived Part dialog is open for the native source component")]
#[given("the native source component is open in Derived Part")]
#[when("the user opens Objects")]
#[then("the object tree includes Solid Bodies, Sketches, Work Geometry and Parameters")]
#[then("derive-style choices are available")]
#[when("the user opens Options")]
#[then("link controls, a scale factor and Mirror part are visible")]
#[when("the user selects Representation")]
#[then("Model State and Design View show [Primary].")]
#[given("the native source component is open in Derived Part with the Options tab selected")]
#[when("the user enables Mirror part")]
#[then("the mirror-plane selector becomes available with XY, YZ and XZ planes.")]
#[when("the user chooses YZ Plane")]
#[then("YZ Plane is selected.")]
#[given(
    "the user selects the source in Derive, chooses separate-solid output and enables mirroring across the YZ plane"
)]
#[then(
    "the dialog closes, the native source component appears in the browser, and the solid-body count is two."
)]
#[given("the destination contains the derived source component")]
#[when("the user double-clicks its browser entry")]
#[then("the MCAD Software opens the native source document.")]
#[when(
    "the user returns to the destination and chooses Edit Derived Part from the entry context menu"
)]
#[then("the Derived Part dialog opens.")]
#[when("the user opens Options and changes the scale factor from 1 to 2")]
#[then("the preview becomes larger.")]
#[then("the dialog closes.")]
#[given("the part has a planar circular end face")]
#[when("I open Direct Edit")]
#[then("the floating toolbar displays Move, Size, Scale, Rotate, and Delete")]
#[when("I select the circular face in Move mode")]
#[then("the face is highlighted and a manipulator appears")]
#[given("a planar end face is selected in Direct Edit")]
#[when("I choose Size")]
#[then("Size is highlighted and a size manipulator is displayed")]
#[when("I choose Scale, Rotate, and Delete in turn")]
fn features_d_e_step_2(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:2");
}

#[then("the corresponding toolbar mode is highlighted")]
#[given("Direct Edit is open with no geometry selected")]
#[when("I click its red X")]
#[when("I click the red X")]
#[when("I click the red X again")]
#[then("the floating toolbar closes and the model remains visible")]
#[given("Direct Edit is in Scale mode and the cylindrical solid is selected")]
#[when("I focus the Uniform factor field and enter 2")]
#[then("the solid preview enlarges")]
#[when("I click the green plus")]
#[then("Direct Edit1 and Scale1 appear in the browser")]
#[then("the enlarged solid remains after I close Direct Edit")]
#[given(
    "I open Direct Edit in Scale mode, select the cylindrical solid and apply a uniform factor of 2 with the green plus"
)]
#[given("I close Direct Edit with Direct Edit1 and Scale1 retained")]
#[when("I reopen Direct Edit1 and then Scale1")]
#[then("Uniform and factor 2 are displayed")]
#[when("I select Non Uniform")]
#[then("separate X, Y, and Z fields initially display 2")]
#[when("I change X to 1 and apply")]
#[when("I reopen Scale1")]
#[then("Non Uniform is displayed with X, Y, and Z at 1")]
#[given("Direct Edit is in Move mode with a planar end face selected")]
#[when("I open the selection menu and choose Solids")]
#[when("I select the solid")]
#[then("the solid is highlighted and the move manipulator appears")]
#[given("the cylindrical solid is selected in Rotate mode and Local is displayed")]
#[when("I open the coordinate menu")]
#[then("World and Local are available")]
#[when("I choose World")]
#[then("World is displayed")]
#[then("the selection clears and the toolbar remains")]
#[then("the toolbar closes")]
#[given("Direct Edit is in Rotate mode with a planar end face selected")]
#[when("I click Snap Parallel")]
#[then("the status bar asks for a face to specify the rotation angle")]
#[given("a solid with a vertical face and a plane through its base")]
#[when(
    "the user opens Draft, selects the plane as neutral plane and the face, and enters 70 degrees"
)]
#[then("the preview tilts the face by 70 degrees and accepting creates the draft")]
#[given("a solid whose side faces form a tangent-continuous loop")]
#[when("the user drafts one of those faces by 12 degrees with tangent propagation on")]
fn features_d_e_step_3(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:3");
}

#[then("every face of the loop is drafted by 12 degrees")]
#[given("a part with twenty earlier features")]
#[when("the user applies a 2 degree face draft to one face")]
#[then("the draft is accepted and every earlier feature reports healthy")]
#[given(
    "a solid with two cylindrical side faces and a work plane 27 mm from the origin that crosses them"
)]
#[when(
    "the user opens Draft, selects the work plane as neutral plane, selects both cylindrical faces, and enters 15 degrees"
)]
#[then("the preview tilts both faces about their intersection with the work plane")]
#[then(
    "accepting creates the draft and the part volume changes by the tilted wedge volume on both faces"
)]
#[given("a part with a planar face and a cylindrical face that need 12 degree and 2 degree drafts")]
#[when("the user creates the 12 degree draft and then the 2 degree draft in two separate features")]
#[then("both features report healthy and each face keeps its own angle")]
#[given("a solid with a 4 degree tapered planar flank face tangent to a conical face")]
#[when(
    "the user drafts both the tilted planar face and the tangent conical face by 60 degrees about the top neutral plane"
)]
#[then("the draft succeeds and both faces tilt to 60 degrees")]
#[given("a 3-feature connecting rod solid with 4 degree tapered flanks")]
#[when(
    "the automation bridge drafts both positive-side flanks by 60 degrees about the outer planar face"
)]
#[then("the draft succeeds and the part volume increases by 2.929 cm3")]
#[given("the part contains a 2 mm inside shell with its top face removed")]
#[given("Face Draft is open on the shelled part")]
#[when(
    "I select the planar rim at Z = 20 mm for Pull Direction and the outer face at Y = 0 mm for Faces"
)]
#[when("I accept the 2.5 degree draft")]
#[then("the MCAD Software reports that face draft creation failed")]
#[then("the Face Draft dialog returns with the selection visible")]
#[then("the dialog closes without adding a Draft feature")]
#[given("the part contains a rectangular extruded block")]
#[given("the user opens the Draft command in face-draft mode")]
#[given("the user opens the Draft command")]
#[when("I select its top face for Pull Direction and a side face for Faces")]
#[when("I accept the 2.5 degree preview")]
#[then("FaceDraft1 appears in the model browser")]
#[then("FaceDraft1 appears in the browser")]
#[when("I reopen it and change Draft Angle to 5 degrees")]
#[then("the preview changes and accepting the edit updates the face")]
#[given("the user opens the Draft command and selects the second Draft mode")]
#[when("I choose the top face as Fixed Plane and a side face to draft")]
#[given("the user opens the Draft command and selects the third Draft mode")]
#[when("I select a pull direction and an origin work plane as Parting Tool")]
#[then("the Faces selector becomes active")]
#[when("I cancel the incomplete setup")]
#[then("no additional Draft feature appears")]
fn features_d_e_step_4(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:4");
}

#[given("the rectangular block has a top planar face and an XZ origin work plane")]
#[when("I expand Draft options and choose Relative")]
#[when(
    "I select parting-tool mode, the top face for Pull Direction, the XZ plane for Parting Tool, and a side face"
)]
#[when("I reopen the feature and expand its options")]
#[then("the parting-tool controls and Relative angle setting are shown")]
#[given(
    "the user creates a relative parting-tool draft using the top face for Pull Direction, the XZ origin plane for Parting Tool, a side face, and a 2.5 degree angle"
)]
#[given("the user opens the resulting FaceDraft1 for editing")]
#[when("the angle is replaced with zero and OK is clicked")]
#[then("the MCAD Software reports that editing the face draft failed")]
#[then("the expanded detail reports errors during the part update")]
#[when("I cancel the failure and reopen FaceDraft1")]
#[then("the draft angle is 2.5 degrees")]
#[then("the Draft dialog closes")]
#[given(
    "the user creates an iPart factory with the default Member and Part Number columns and one member"
)]
#[given("the Manage tab is selected")]
#[given("the Manage tab is selected and Edit Factory Scope is displayed on the ribbon")]
#[when("the scope drop-down is opened")]
#[then("Edit Factory Scope and Edit Member Scope are shown")]
#[then("Edit Multiple is greyed out")]
#[when("Edit Member Scope is selected from the drop-down")]
#[then("the ribbon label displays Edit Member Scope")]
#[when("Edit Factory Scope is selected from the drop-down")]
#[then("the ribbon label displays Edit Factory Scope")]
#[given("the available sketch contains an open line")]
#[when("Emboss is started")]
#[then("Sketch Doctor identifies an open loop in the profile")]
#[then("Cancel is selected to return to the model")]
#[given("a circular sketch on a planar face of a solid body")]
#[when("Emboss is started and the first operation is accepted at depth 1 mm")]
#[then("a raised circular feature appears on the face")]
#[then("Emboss1 appears in the model browser")]
#[given("Emboss1 is a raised circular feature")]
#[when("Emboss1 is double-clicked and the second operation is chosen at depth 1 mm")]
#[then("the face displays a circular recess")]
#[given("the circular profile is selected in Emboss")]
#[when("I choose the third operation")]
#[then("the dialog shows a Taper field initially displaying 0,0")]
#[when("I return to the first operation and reverse direction")]
#[then("the direction marker reverses on the selected profile")]
#[given("Emboss1 is a circular recess on a planar face")]
fn features_d_e_step_5(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:5");
}

#[when("I edit it to use the third operation at zero taper and accept")]
#[then("the MCAD Software reports \"Edit Emboss Feature Failed\"")]
#[then("Edit returns to the Emboss settings")]
#[given("Emboss1 is open for editing with a circular profile")]
#[when("I select the raised operation and enable Wrap to Face")]
#[then("a Face selector appears and OK is unavailable until a face is selected")]
#[when("I select the planar face and accept at 1 mm depth")]
#[given("Emboss1 is open with the raised, wrapped definition")]
#[when("I replace its depth with zero and click OK")]
#[then("the MCAD Software reports that the expression is out of the expected range")]
#[when("I dismiss the warning, replace zero with 1 and click Cancel")]
#[then("the Emboss edit dialog closes")]
#[given("Export Objects is open for the part")]
#[given("Export Objects is open")]
#[when("Solid Bodies is expanded and Solid1 is selected")]
#[then("Solid1 is listed and its model body is highlighted.")]
#[given("Solid1 is selected in Export Objects and has the green export overlay")]
#[when("UnExport is clicked")]
#[then("the green overlay disappears from its tree icon")]
#[when("Export is clicked")]
#[then("that overlay returns.")]
#[when("Sort is opened")]
#[then("Default, Alphabetical Ascending and Alphabetical Descending are offered")]
#[when("Alphabetical Ascending is selected")]
#[then("it is displayed in the Sort field.")]
#[given("the user creates iMate:1 on a planar side face")]
#[given("the user opens Export Objects and ensures iMate:1 has no green export overlay")]
#[when("it is selected, Export is clicked, and the dialog is canceled")]
#[then("reopening Export Objects shows iMate:1 without the green overlay.")]
#[when("it is selected, Export is clicked, and OK is clicked")]
#[then("reopening Export Objects shows the green overlay on iMate:1")]
#[when("iMate:1 is selected and UnExport is clicked")]
#[then("the green overlay disappears.")]
#[given("the user creates a 1 mm offset surface from the top planar face")]
#[given("Extend Surface is open and Edge Chain is cleared")]
#[when("I select the upper boundary edge of the surface")]
#[then("a 5 mm extension preview appears and OK becomes available")]
#[given(
    "Extend Surface is open with one offset-surface boundary edge selected and Distance extent active"
)]
#[when("I choose To")]
#[then(
    "a termination selector replaces the distance field and OK is disabled until a target is supplied"
)]
fn features_d_e_step_6(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:6");
}

#[when("I choose Stretch and change the distance from 5 to 10 mm")]
#[then("the extension preview becomes larger")]
#[given(
    "Extend Surface is open with one offset-surface boundary edge selected and a 10 mm Stretch preview"
)]
#[then("the dialog closes and the enlarged surface remains visible")]
#[given(
    "the user creates Extend1 from one offset-surface boundary edge with 10 mm Distance and Stretch"
)]
#[when("I edit it, select Extend, and cancel")]
#[then("reopening Extend1 shows 10 mm and Stretch selected")]
#[given("Extend Surface is open with Edge Chain checked")]
#[when("I select the right edge of the rectangular boundary")]
#[then("the visible rectangular perimeter is highlighted and OK becomes available")]
#[when("Extract iFeature is selected from command search")]
#[then("the Extract iFeature dialog opens in Standard iFeature mode")]
#[then("Save is disabled before features are selected.")]
#[given("the user opens Extract iFeature and selects Extrusion1")]
#[given("the selected-feature tree contains Extrusion1 and its 8 mm model parameter d0")]
#[when("d0 is selected and >> is clicked")]
#[then("Size Parameters lists d0 with its value, limit and prompt.")]
#[given("the user opens Extract iFeature, selects Extrusion1 and exposes d0 as a size parameter")]
#[when("Save is clicked")]
#[then("a Save As dialog offers a reusable-feature file")]
#[then("the extraction dialog remains open.")]
#[when("Sheet Metal Punch iFeature is selected")]
#[then("the MCAD Software reports that the sketch does not qualify as a punch placement sketch")]
#[then("punch mode remains selected and Save is disabled.")]
#[given("Distance A 8 mm and zero taper")]
#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with the rectangular Extrude preview at Distance A 8 mm and zero taper"
)]
#[when("OK is clicked then Undo then Redo")]
#[then("Extrusion1 and Solid Bodies(1) return with the shaded solid")]
#[then("the subsequent Measure result lists two extrusion edges of length 8.000 mm")]
#[given("a feature Properties panel has a valid preview in a disposable part")]
#[when("the user clicks Apply and create new in the footer")]
#[then("the current feature is committed once and appears in the model browser")]
#[then(
    "Properties stays open for another feature with the carried configuration and fresh input requirements"
)]
#[when("the user cancels the second feature")]
#[then("the first feature remains committed and no second feature is added")]
#[given("a fresh copy of `fixtures/cad/extrusion/extrusion-dimension-pick.opd` is open")]
#[given("the user opens Extrude with the rectangular profile selected and a valid preview")]
#[given("a part-feature draft uses one profile in a sketch with another eligible profile")]
#[given("Keep sketches visible on (+) is checked in Advanced Settings")]
#[when("the user clicks Apply and create new")]
fn features_d_e_step_7(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:7");
}

#[then("the first feature is committed")]
#[then("the first extrusion is committed")]
#[then("the sketch remains visible for selecting a profile for the next feature")]
#[then(
    "the same sketch remains visible with the separate circular profile available for selection"
)]
#[when("the user selects the circular profile for the next draft")]
#[then("the second draft uses that profile without changing the first extrusion")]
#[given("the user makes Sketch2 visible and starts Extrude with its circle selected")]
#[given("the profile plane lies between the block's top and bottom planar faces")]
#[given("the projected profile lies inside both face boundaries")]
#[when("the user selects the first face as From and the second as To")]
#[then("the extrusion preview starts on the first face and terminates on the second")]
#[then("neither cap lies on the original sketch plane")]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its diameter-3 mm circle sketch on the top face"
)]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its circular sketch on the top plane and one existing solid"
)]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its diameter-3 mm circle sketch on the base top face"
)]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its base solid and circular sketch on the top plane"
)]
#[given("a diameter-3 circular sketch on the top face of the existing solid")]
#[given("the restored circular Sketch2 and existing Solid1")]
#[given("the diameter-3 circle on the base top face")]
#[given("the base and restored circular Sketch2")]
#[when("Extrude uses Default direction, Distance A 8 mm, zero taper and Join")]
#[then("a cylindrical boss and Extrusion2 are visible")]
#[then("the browser still shows Solid Bodies(1)")]
#[then("the circular sketch returns and the boss disappears")]
#[then("Sketch2 returns and the boss disappears")]
#[when("Extrude uses New Solid with Distance A 8 mm and zero taper")]
#[when("Body Name is replaced with b and OK is clicked")]
#[then("the browser shows Solid Bodies(2)")]
#[then("expanding it shows the original body and b")]
#[then("expanding it shows Solid1 and b")]
#[when("Extrude opens in Default direction and Cut is selected")]
#[then("Direction changes to Flipped and the preview shows an opening")]
#[when("OK is clicked with Distance A 8 mm and zero taper")]
#[then("Extrusion2 and the opening are retained in one solid body")]
#[then("the opening disappears then returns")]
#[when("Undo then Redo are invoked")]
#[when("Intersect is selected in Extrude")]
#[then("Direction changes to Flipped and a cylindrical region is previewed")]
#[then("the browser retains one solid body")]
#[then("the cylinder replaces the visible rectangular base result")]
fn features_d_e_step_8(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_d_e:8");
}
