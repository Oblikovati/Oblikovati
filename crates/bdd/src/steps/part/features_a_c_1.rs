// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_a_c_1`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Bend Part is selected from the expanded Modify panel")]
#[given("Bend Part is open")]
#[given("the user opens Bend Part without selecting a bend line")]
#[given("Bend Part is open with the Solid selector active")]
#[given("the user opens Bend Part and expands Advanced Properties")]
#[then("Bend Line and Solid selectors and bend settings are displayed")]
#[then("OK is disabled before the required selections.")]
#[then("OK remains disabled while Bend Line is empty.")]
#[then("the panel displays â1 Solidâ")]
#[when("Radius and Arc Length is selected")]
#[then("Radius and Arc Length fields are displayed")]
#[when("Arc Length and Angle is selected")]
#[then("Arc Length and Angle fields are displayed.")]
#[when("Bend Minimum is cleared")]
#[then("its checkbox is unchecked.")]
#[given("its sketch line crossing the top planar face of the solid is selectable")]
#[when("Bend Part is opened and that line is selected")]
#[then("the panel displays â1 Lineâ and â1 Solidâ and enables OK")]
#[when("OK is clicked with the 10 mm radius and 90 deg angle")]
#[then("the panel closes and Bend Part1 appears in the model browser with changed geometry.")]
#[given(
    "the user creates Bend Part1 from its crossing sketch line and solid with a 10 mm radius and 90 degree angle"
)]
#[when("it is double-clicked in the browser")]
#[then("the panel reopens with those selections and the radius and angle")]
#[when("the second Side and Direction options are chosen")]
#[then("the preview changes after each selection")]
#[then("the panel closes and the previously committed bend is displayed.")]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/revolve/revolve-profile.opd\" is open with its rectangular sketch visible"
)]
#[given("Boundary Patch is open with Automatic Edge Chain enabled")]
#[when("I select an edge of the rectangular boundary")]
#[then("Edges1 reports four selected edges and OK and Apply become available")]
#[given("the four-edge boundary is selected in Boundary Patch")]
#[when("I choose the second condition icon and enter a weight of 0.7")]
#[then("the condition icon and weight field reflect those choices")]
#[given(
    "a disposable copy of `fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd` is open with Sketch9 visible"
)]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd\" is open with Sketch9 visible"
)]
#[given(
    "the user creates four separate surface patches from the three upper rectangular loops and the lower-left loop of Sketch9"
)]
#[given("Sketch9 is made visible again, leaving the lower-right rectangular loop available")]
#[given("Boundary Patch has automatically chained all four edges of that lower-right loop")]
#[given("the second boundary condition is selected with weight 0.7")]
#[then(
    "the dialog closes and Srf5 appears under Surface Bodies, increasing the count from four to five"
)]
fn features_a_c_step_1(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:1");
}

#[given(
    "the user creates four separate zero-offset surfaces from four distinct planar block faces"
)]
#[given(
    "the user creates Boundary Patch1 from the lower-right four-edge loop of Sketch9 using the second condition and weight 0.7"
)]
#[given("Boundary Patch1 retains that condition and weight")]
#[when("I edit it, choose the first condition icon, and cancel")]
#[then("reopening it shows the second condition icon and weight 0.7")]
#[given("a visible diagonal crosses the area inside the boundary")]
#[given("a new Boundary Patch is open with Automatic Edge Chain cleared")]
#[when("I select the lower edge")]
#[then("Edges1 shows one selected edge and OK and Apply remain disabled")]
#[then("Edges1 still shows one selected edge and OK and Apply remain disabled")]
#[when("I click the visible diagonal")]
#[when("I select the right edge")]
#[then("Edges2 shows one selected edge, a preview appears, and OK and Apply become available")]
#[given("the user selects the lower and right edges and a Boundary Patch preview is visible")]
#[when("I activate Guide Rails and select the upper edge")]
#[then("a 1. Edge selection indicator appears")]
#[when("I cancel the trial")]
#[then("the trial is canceled")]
#[given("a cylinder 11.6 mm in diameter and 57 mm long")]
#[when(
    "a chamfer is added through the bridge on one end circle with `chamferType` two-distance, distance 7 mm and distance2 2.5 mm"
)]
#[then(
    "the feature is created with 7 mm along one face and 2.5 mm along the other, matching the SolidWorks Chamfer (distance-distance type)"
)]
#[then("swapping the two distances mirrors the bevel")]
#[then("the accepted chamfer types are listed by `list_feature_kinds`")]
#[given("a part with a 26 mm diameter, 5 mm thick disc and a 10 mm bore")]
#[when(
    "the chamfer feature is added through the bridge with a face selection of the planar end face and distance 0.4 mm"
)]
#[then(
    "every boundary edge of that face is chamfered, as when a face is selected in the SolidWorks Chamfer feature"
)]
#[then(
    "the chamfer arguments accept `faceRefs` or `facesGeom` in addition to `edgeRefs` and `edgesGeom`"
)]
#[then("a cylindrical face selection chamfers the circles at both ends of the face")]
#[given("a cylinder 10 mm in diameter and 12 mm long")]
#[when(
    "a chamfer of type distance-and-angle with distance 0.5 mm and angle 45 deg is added on its end circles"
)]
#[then("the volume removed equals the equal-distance 0.5 mm chamfer")]
#[given("I create Chamfer3 on another unmodified edge using two-distance mode at 2 mm and 1 mm")]
#[given("an equal-distance chamfer preview on a remaining vertical block edge")]
#[when("I open Partial and click the highlighted edge away from its distance manipulator")]
#[then("the table shows 1 Selected and values for To Start, Chamfer, and To End")]
#[then("the preview shows endpoints along the edge")]
#[then("Chamfer4 is added and the bevel stops short of one end")]
#[given(
    "I create three 1 mm equal-distance chamfers on three distinct vertical edges, leaving the fourth vertical edge unmodified"
)]
#[given(
    "I create Chamfer4 as a partial equal-distance chamfer on the remaining 8 mm vertical edge with To Start 0 mm"
)]
#[when("I reopen it and open Partial")]
fn features_a_c_step_2(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:2");
}

#[then("its saved start, chamfer, and end distances appear")]
#[when("I choose Chamfer as the driven dimension and set To End to 2 mm")]
#[then("the table recalculates Chamfer to 6 mm with To Start at 0 mm")]
#[then("accepting the dialog updates the feature")]
#[then("the Chamfer dialog opens anchored near the upper-left corner of the active viewport")]
#[then("the ViewCube and Navigation Bar remain completely unobstructed")]
#[then("the dialog height fits its active controls with no empty vertical void beneath the footer")]
#[then("resizing the main window keeps the Chamfer dialog clamped inside the viewport bounds")]
#[given(
    "a part built as a cylinder with a 0.3 mm 45 degree chamfer on one end and a smaller cylinder boss on the other"
)]
#[when("a 0.3 mm chamfer is added on the closed circular edge of the boss through the bridge")]
#[then("the chamfer is created and the body stays a valid B-rep")]
#[given("the part has two solid bodies with Extrude1, Extrusion2 and Fillet1 in its history")]
#[when("I click OK on the part")]
#[then("the MCAD Software reports that creating the chamfer feature failed")]
#[then("the Chamfer dialog returns with the selection and distance visible")]
#[given("I open Chamfer")]
#[when("I open Chamfer")]
#[when("I choose the second chamfer type")]
#[then("the dialog shows edge and face selectors, Distance, and Angle")]
#[when("I choose the third chamfer type")]
#[then("the dialog shows Distance1 and Distance2")]
#[when("I open the Partial tab")]
#[then("a table and a Set Driven Dimension control are shown")]
#[when("I open equal-distance Chamfer, select an upper edge and accept the 2 mm preview")]
#[then("a bevel appears and Chamfer1 is added to the browser")]
#[when("I reopen Chamfer1 and change Distance to 1 mm")]
#[then("the preview narrows and accepting it updates the bevel")]
#[given("a writable copy of `fixtures/cad/chamfer-first-candidate.opd` is open with Chamfer1")]
#[given("the block has an unmodified side face and edge")]
#[when("I choose distance-and-angle mode, select the face and its upper edge")]
#[then("the MCAD Software previews the chamfer with 2 mm and 45 degrees")]
#[when("I accept it")]
#[when("I accept the preview")]
#[when("I accept the dialog")]
#[then("a second bevel and Chamfer2 appear")]
#[given(
    "I create Chamfer2 on an unmodified edge using distance-and-angle mode at 2 mm and 45 degrees"
)]
#[given("I open Chamfer in two-distance mode and select another unmodified block edge")]
#[when("I set Distance1 to 1 mm while Distance2 is 2 mm and click the reverse control")]
#[then("the displayed values swap to 2 mm and 1 mm and the preview changes orientation")]
#[then("the MCAD Software creates Chamfer3 on the block")]
fn features_a_c_step_3(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:3");
}

#[given("I open Chamfer and select an unmodified edge")]
#[given(
    "a 1 mm edge chamfer preview is visible with the second Edge Chain and Setback options selected"
)]
#[then("Chamfer2 appears in the browser and the dialog remains open for another selection")]
#[then("the dialog closes and Chamfer2 remains in the browser")]
#[given("I open equal-distance Chamfer and select a circular end edge")]
#[when("the Distance value is replaced with zero")]
#[then("the value is displayed in red")]
#[when("the Distance value is replaced with 1")]
#[then("the Chamfer dialog closes without creating a feature")]
#[given(
    "the centered solid block has a saved 1 mm raised Emboss1 from the circular profile on the top face"
)]
#[when("I open Circular Pattern and select Emboss1")]
#[then("the panel shows 1 Feature")]
#[when("I select the origin Y axis")]
#[then("the panel shows that axis, a circular preview appears, and OK is enabled")]
#[given(
    "Circular Pattern is open with Emboss1 selected around the origin Y axis and a 360 degree distribution"
)]
#[when("I enter a count of 4 and press Enter")]
#[then("Circular Pattern1 appears in the browser")]
#[then("a new raised circular occurrence is visible on an adjacent face")]
#[given("I open Circular Pattern properties")]
#[when("I select the second Orientation option")]
#[then("a Base Point selector appears")]
#[when("I add an irregular angle")]
#[then("a row appears with Select Members and an angle field")]
#[given(
    "the user creates Circular Pattern1 from Emboss1 around the Y axis with four occurrences over 360 degrees"
)]
#[given("Circular Pattern1 is open for editing")]
#[given("Circular Pattern1 is open for editing with the first Orientation option selected")]
#[given("Circular Pattern1 is open for editing with no Extents boundary")]
#[when("I add an Irregular Angle row and select a preview occurrence")]
#[then("the row shows 1 Member and 90 degrees")]
#[when("I replace the angle with 60 degrees")]
#[then("the selected occurrence moves in the preview")]
#[when("I accept and reopen the pattern")]
#[then("the irregular row shows 1 Member and 60 degrees")]
#[given(
    "the user edits Circular Pattern1 to add an irregular member at 60 degrees and accepts the edit"
)]
#[given("the user edits the pattern to add one irregular member at 60 degrees and accepts")]
#[when("I choose the first Distribution option and enter 45 for Angle")]
#[then("the first Distribution option and 45 degrees are displayed")]
#[then("the irregular member is still displayed at 60 degrees")]
#[when("I expand Extents")]
#[then("Boundary, Offset and Inclusion controls are shown")]
fn features_a_c_step_4(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:4");
}

#[when("I enter 0 for Count")]
#[when("I replace 0 with 1")]
#[given(
    "the user edits the pattern to select the first Distribution option and a 45-degree angle and accepts"
)]
#[given("Circular Pattern1 has count 4 and Creation Method Identical and is open for editing")]
#[when("I open Creation Method")]
#[then("the menu shows Optimized, Identical and Adjust")]
#[when("I choose Optimized and click OK")]
#[then("the MCAD Software reports Edit circular pattern failed")]
#[when("I select Center Point under Origin")]
#[when("I select the origin Center Point")]
#[then("Base Point shows 1 Point")]
#[then("the second Orientation option and 1 Point are displayed")]
#[when("I activate Boundary and select the top planar face")]
#[then("Boundary shows 1 Boundary and Offset and Inclusion are available")]
#[when("I enter 2 for Offset and select the third Inclusion option")]
#[then("an Occurrence Base selector appears and OK is disabled")]
#[then(
    "the boundary, 2 mm offset, third Inclusion option and occurrence base point remain displayed"
)]
#[given("a part has no available coil profile")]
#[when("Coil is opened and a planar face is selected")]
#[then("the MCAD Software starts a sketch on that face")]
#[when("a circle is drawn and the sketch is finished")]
#[then("Coil opens with one profile selected and requests an axis")]
#[when("the origin Y axis is selected")]
#[then("a helical preview appears with Pitch and Revolution, 15 mm pitch and 2.5 revolutions")]
#[when("New Solid is chosen and accepted")]
#[then("Coil1 appears in the browser and the solid body count increases to two")]
#[given("Coil1 is open for editing")]
#[given("Coil1 is open with Pitch and Revolution selected")]
#[given("Coil1 uses Pitch and Revolution")]
#[given("Coil1 is open with a profile and axis selected")]
#[given("Coil1 uses Pitch and Revolution with 15 mm pitch and 2.5 revolutions")]
#[when("I open Method")]
#[then("Pitch and Revolution, Revolution and Height, Pitch and Height, and Spiral are offered")]
#[when("I select Revolution and Height")]
#[then("Revolution and Height fields are shown")]
#[when("I select Pitch and Height")]
#[then("Pitch and Height fields are shown")]
#[when("I select Spiral")]
#[then("Pitch and Revolution fields remain and the preview becomes an outward spiral")]
#[when("I accept and reopen Coil1")]
fn features_a_c_step_5(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:5");
}

#[then("Spiral remains selected")]
#[when("I select right-hand rotation")]
#[then("the helix preview changes direction")]
#[when("I enable Close Start and Close End")]
#[then("each end exposes Flat Angle and Transition Angle fields")]
#[then("right-hand rotation and both end options remain selected")]
#[when("I enter zero for Pitch")]
#[when("I replace Pitch with zero")]
#[then("the field shows an error indicator and OK is disabled")]
#[when("I cancel")]
#[then("the previous coil remains displayed")]
#[then("the previously accepted coil remains displayed")]
#[when("I set Taper to 5 degrees and accept")]
#[then("reopening Coil1 shows a 5 degree taper")]
#[when("I reverse the axis direction")]
#[then("the preview extends to the opposite side of the profile")]
#[then("the reversed preview and 5 degree taper remain")]
#[when("I clear the profile selection")]
#[then("the profile control requests a selection and OK is disabled")]
#[then("the preview disappears, Pitch shows an error, and OK is disabled")]
#[then("the preview disappears, Revolution shows an error, and OK is disabled")]
#[when("I cancel and reopen Coil1")]
#[then("Pitch shows 15 mm")]
#[when("I replace Revolution with zero")]
#[then("the Coil panel closes")]
#[given("the block and cylindrical tool body are available for selection")]
#[given("the user opens Combine")]
#[when("I open Combine")]
#[then("Basebody and Toolbodies require selections and OK is unavailable")]
#[when("I select the block as base and the cylindrical body as tool")]
#[then("each selector shows 1 Solid and OK becomes available")]
#[given("Combine is open with the block as base and the cylindrical body as tool")]
#[when("I select the first Boolean option and enable Keep Toolbodies")]
#[when("I accept Combine")]
#[then("Combine1 appears in the browser")]
#[then("the browser still shows two solid bodies")]
#[given(
    "the user creates Combine1 using the first Boolean option, the block as base, the cylindrical body as tool and Keep Toolbodies enabled"
)]
#[when("I double-click Combine1 in the browser")]
#[then(
    "the Combine1 properties open with one base body, one tool body, and Keep Toolbodies checked"
)]
#[given("Combine1 is open for editing")]
fn features_a_c_step_6(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:6");
}

#[when("I select the second Boolean option and accept")]
#[then("the MCAD Software reports problems executing the Edit Combine Feature command")]
#[then("the MCAD Software reports a problem executing Edit Combine Feature")]
#[when("I cancel the error")]
#[then("the model and Combine1 return to view")]
#[then("the previous Combine1 result returns to view")]
#[given(
    "the two cylindrical tool profiles have 5 mm radii and XY centers at (10, 15) mm and (30, 15) mm"
)]
#[when("I choose the block as the base and both cylinders as tools")]
#[then("Combine shows one base solid and two tool solids")]
#[then("OK is available")]
#[given("Combine is open with the block as base and both cylinders as tools")]
#[given("Keep Toolbodies is unchecked")]
#[when("I select the second Boolean option and click OK")]
#[then("Combine1 appears and the Solid Bodies folder shows one solid")]
#[when("I reopen Combine1")]
#[then("the dialog shows one base, two tools, the second option, and Keep Toolbodies unchecked")]
#[given(
    "the user creates Combine1 using the second Boolean option with the block as base, both cylinders as tools, and Keep Toolbodies unchecked"
)]
#[when("I select the third Boolean option and click OK")]
#[when("I clear the base selection")]
#[then("Basebody requests a solid and OK is disabled")]
#[when("I clear the tool selection")]
#[then("Toolbodies requests solids")]
#[when("I cancel and reopen Combine1")]
#[then("the base and tool each show one solid")]
#[then("the Combine panel closes")]
#[given("its Content Center library catalog is empty")]
#[when("Feature is clicked on the Manage Insert panel")]
#[given(
    "the user opens Place feature from Content Center using Feature on the Manage Insert panel"
)]
#[then("Place feature from Content Center opens")]
#[then("the item count is zero and OK is disabled.")]
#[when("Quick search, Advanced and Categories are opened")]
#[then("the category list is empty and reports zero categories")]
#[when("each dialog is canceled")]
#[then("The MCAD Software returns to the model.")]
#[when("Copy Object is selected from the expanded Modify panel")]
#[then("the body selector, output method and object options are displayed")]
#[then("OK is disabled before selection.")]
#[given("Copy Object is open with Delete Original cleared and Bodies active")]
#[when("the cylindrical solid is selected")]
#[then("the panel shows â1 Bodyâ and OK becomes available for Create Object.")]
fn features_a_c_step_7(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:7");
}

#[given("Copy Object is open with its cylindrical solid selected")]
#[when("Join Existing is selected")]
#[then("an Existing selector appears")]
#[then("OK is disabled until an existing target is selected.")]
#[given("the user hides the cylindrical solid")]
#[given(
    "the user creates six separate zero-offset surface bodies, one from each face of the block"
)]
#[given("the user makes the cylindrical solid visible again")]
#[given("the part has six existing surface bodies and the cylindrical solid remains selectable")]
#[given("Copy Object is open with the cylindrical solid selected")]
#[given("Create Object and its first Object option are selected")]
#[given("Delete Original is cleared")]
#[then("the panel closes and the displayed Surface Bodies count increases from 6 to 7")]
#[then("Srf7 appears in the browser")]
#[given("the block and cylindrical solid are selectable")]
#[given("the user opens Copy Object")]
#[when("both bodies are selected in Copy Object")]
#[then("the selector displays â2 Bodiesâ")]
#[when("the second Object option is selected and OK is clicked with Delete Original cleared")]
#[then(
    "Composite1 appears in the browser and the browser shows two solid bodies and one surface body."
)]
#[given(
    "the user creates Composite1 by copying both bodies using the second Object option with Delete Original cleared"
)]
#[when("Redefine is selected from its context menu")]
#[then("a Composite1 panel displays an empty Bodies selector and checked Delete Original")]
#[when("Create iPart is opened and Extrusion1 d0 is added with >>")]
#[then("the member table contains a d0 column with the 8 mm value.")]
#[when("Create iPart is opened and the width parameter is added with >>")]
#[then("the member table contains a width column with the 40 mm value")]
#[given("the user opens Create iPart and adds Fillet1 from Suppression to the table")]
#[when("Insert Row is selected from the row menu")]
#[then("a second member appears with copied parameter and Compute values")]
#[when("its Fillet1 cell is set to Suppress")]
#[then("the second row displays Suppress.")]
#[given(
    "the user opens Create iPart, adds Fillet1 from Suppression, inserts a second member row and sets its Fillet1 cell to Suppress"
)]
#[given("the user accepts the two-row table")]
#[when("the second member is activated from the expanded browser Table")]
#[then("it is checked and Fillet1 is shown suppressed")]
#[when("the first member is activated")]
#[then("the rounded model appearance returns.")]
#[given("the iPart Table is open")]
#[when("Options is opened")]
#[then("part-number and member-name generation controls and previews are displayed")]
fn features_a_c_step_8(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_a_c:8");
}
