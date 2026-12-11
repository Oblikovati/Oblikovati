// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`modify_l_o_3`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user changes dimensional relaxation to If No Equation")]
#[when("repeat the same edge base and endpoint clicks")]
#[when(
    "the user selects the same edge and lower endpoint as base and clicks the same marked target"
)]
#[given(
    "the user performs the 40-pixel-left Move trial with dimensional relaxation If No Equation and geometric breaking Never"
)]
#[given(
    "the user performs the 40-pixel-left trial with dimensional relaxation If No Equation and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge to the first target with dimensional relaxation If No Equation and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge at Z -234.575 mm using its lower endpoint as base to the first marked target"
)]
#[given("the user changes both Move constraint policies to Prompt")]
#[given("the user sets both Move constraint policies to Prompt")]
#[given("the user sets both constraint policies to Prompt")]
#[when("the user selects the moved rectangle left edge and its lower endpoint as base")]
#[when("the user selects the moved edge and its lower endpoint as base")]
#[then("the MCAD Software asks whether existing dimensions should be relaxed if necessary")]
#[when("the user clicks Yes and supplies the endpoint 20 pixels further left")]
#[when("the user clicks Yes and selects the second marked target")]
#[then("the loop widens further with linked geometry shifted")]
#[then("the rectangle widens further and the linked circle shifts")]
#[then("the rectangle and linked circle remain visibly displaced")]
#[then("Move closes and the accepted placement remains")]
#[given(
    "the user changes both policies to Prompt and accepts the additional 20-pixel-left placement"
)]
#[given(
    "the user selects the moved edge and its lower endpoint, answers Yes to dimensional relaxation and moves it to the second marked target"
)]
#[given("the user finishes Move with both placements retained in this session")]
#[given("the user finishes Move")]
#[given(
    "a writable copy of `fixtures/cad/sketch-move/measured-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[when("the user closes and reopens the part in the same session")]
#[when("edit the saved sketch and measures the lower-left rectangle endpoint")]
#[then("Measure closes and the saved geometry remains")]
#[given("the ellipse is selected in precise Base Point mode")]
#[given("the triad remains at its prior visible position")]
#[when("the user uses Reposition Triad to place the triad away from the sketch origin")]
#[then("the triad is visible away from the sketch origin")]
#[when("the user clicks Reset to Origin")]
#[then("the visible triad moves to the sketch axes intersection")]
#[then("the selected ellipse remains at its original position")]
#[then("the Distance and Angle fields appear blank")]
#[then("Move and its toolbar close without an accepted endpoint")]
#[given("a part with a sketch that no feature uses")]
#[when("the user right-clicks the sketch in the browser and chooses Delete")]
#[then("the sketch is removed from the browser and the viewport")]
#[then("Undo restores it")]
fn modify_l_o_step_17(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:17");
}

#[given("a part whose first extrusion consumes a sketch")]
#[when("the user deletes that sketch")]
#[then(
    "the application states that the dependent feature will be affected and asks for confirmation"
)]
#[then("cancelling leaves the sketch and the feature unchanged")]
#[given("isolated Part3 contains a 10 mm rectangular extrusion")]
#[when("the user invoke Start 2D Sketch and select its broad planar face")]
#[then("FRONT view and empty Fully Constrained status are displayed")]
#[when("the user choose Finish Sketch")]
#[then("Sketch2 is retained beside Extrusion1")]
#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 and the Origin browser expanded"
)]
#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with only Sketch1")]
#[given("the user starts a 2D sketch and selects XZ Plane to create empty Sketch2")]
#[given("the user creates empty Sketch2 on XZ Plane and chooses Finish Sketch")]
#[given("`fixtures/cad/new-sketch/two-empty.opd` is open with Sketch1 and Sketch2")]
#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with its 10 mm rectangular extrusion")]
#[given("`fixtures/cad/new-sketch/solid-offset-two-sketches.opd` is open with Sketch1 and Sketch2")]
#[given("Work Plane1 is 5 mm offset from the top planar face")]
#[given("the user starts an isolated session with No new sketch as the starting preference")]
#[given("three earlier part documents have been created and closed in this session")]
#[given("`fixtures/cad/new-sketch/solid-10.opd` is open in an oblique Home View")]
#[given(
    "a writable copy of `fixtures/cad/new-sketch/pattern-candidate.opd` is open with Sketch3 in edit mode"
)]
#[given(
    "the user creates a circular sketch pattern with three instances spanning 120 degrees around the origin from the independent oblique line in Sketch3"
)]
#[given("Sketch3 contains both rectangular and circular sketch patterns")]
#[when("the user finish Sketch3 and save the document")]
#[when("the user close the document using its document Close button")]
#[then("the MCAD Software Home is shown without a save prompt")]
#[when("the user open the saved native working copy from its folder using the file picker")]
#[then("the saved model browser and geometry load")]
#[when("the user choose Edit Sketch on Sketch3")]
#[then("the Sketch ribbon and editable geometry are available")]
#[then("the rectangular and circular sketch pattern entries remain in Sketch3")]
#[given("No new sketch is the starting preference")]
#[when("the user accept each automatic startup plane in turn")]
#[when("the user create a fresh metric part document after each change")]
#[then("x-y creates Part4 Sketch1 in FRONT view")]
#[then("y-z creates Part5 Sketch1 in RIGHT view")]
#[then("x-z creates Part6 Sketch1 in TOP orientation")]
#[then("no separate Start 2D Sketch action is needed in those routes")]
#[then("No new sketch is restored accepted and verified")]
#[given("Part2 has Sketch1 and the Origin browser is expanded")]
fn modify_l_o_step_18(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:18");
}

#[given("Part2 has only Sketch1")]
#[when("the user invoke Start 2D Sketch and choose XZ Plane")]
#[then("Sketch2 is added in the Sketch editing environment")]
#[then("the ViewCube reads TOP")]
#[then("the empty sketch status reads Fully Constrained")]
#[when("the user invoke Start 2D Sketch and press Escape before choosing a plane")]
#[then("the reference-plane previews disappear")]
#[then("the browser still contains only Sketch1")]
#[given("selecting XZ Plane has created empty Sketch2")]
#[then("Sketch2 remains active in the Sketch editing environment")]
#[then("creation is not rolled back")]
#[given("the user have created empty Sketch2 and chosen Finish Sketch")]
#[when("the user press Ctrl+Z once")]
#[when("the user press Ctrl+Z again")]
#[then("Sketch2 remains and its editing environment returns")]
#[then("Sketch2 disappears from the model browser")]
#[when("the user press Ctrl+Y twice in sequence")]
#[then("creation and Finish Sketch are restored in order")]
#[given("the model browser exposes YZ Plane")]
#[when("the user select YZ Plane before invoking Start 2D Sketch")]
#[then("Sketch3 is created without another support-selection click")]
#[then("the ViewCube reads RIGHT")]
#[given("Part6 is in an oblique Home View")]
#[when("the user disable Part Look at sketch plane and create a sketch on YZ Plane")]
#[then("Sketch2 is created and the oblique view remains")]
#[when("the user finish Sketch2 and restore Part Look at sketch plane")]
#[when("the user choose Edit Sketch on that same Sketch2")]
#[then("its editing environment opens in RIGHT view")]
#[given("Work Plane1 was created 5 mm offset from the planar face")]
#[when("the user preselect Work Plane1 and invoke Start 2D Sketch")]
#[then("empty Sketch3 is created without another support click")]
#[then("Finish Sketch retains Sketch3 and Work Plane1")]
#[given("the circle has a displayed radius of 6.000 mm")]
#[given("an editable sketch contains the observed circle of displayed radius 6.000 mm")]
#[when("the user selects the circle and enters 0 as the offset distance")]
#[then("the input remains red and Offset still requests an offset position")]
#[then("no modal warning appears")]
#[when("the user replace the input with 2 mm and press Enter")]
#[then("an inner circle and a 2 mm annotation appear")]
#[then("Offset requests another source curve")]
fn modify_l_o_step_19(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:19");
}

#[when("the user press Escape and measure the inner circle")]
#[then("its displayed radius is 4.000 mm and its diameter is 8.000 mm")]
#[given("the user starts Offset on the 6 mm circle and selects its inward side")]
#[given("Offset is active on the observed circle of displayed radius 6.000 mm")]
#[given("the inward offset position is being selected")]
#[when("the user enter 6 mm and press Enter")]
#[then("Offset continues to request an offset position")]
#[then("Offset still requests an offset position")]
#[then("Offset requests an offset position")]
#[then("no modal warning or visibly separated circle appears")]
#[then("no modal warning or visibly separated result appears")]
#[then("Offset ends and the source circle remains")]
#[given("the inward side of the circle is used for offset placement")]
#[when("the user invoke Offset, select the circle and enter -2")]
#[then("-2 is displayed in red")]
#[then("the value remains red and Offset continues to request an offset position")]
#[when("the user replace the value with 7 mm and press Enter")]
#[when("the user starts Offset and clicks the ellipse perimeter")]
#[then("the status requests an offset position")]
#[then("an offset distance input appears near the pointer")]
#[when("the user types 1 into that input without accepting it")]
#[then("the typed input is canceled and the pointer-derived distance is shown again")]
#[then("the sketch returns to Ready without placing an offset")]
#[when("the user enters 1 mm and accepts the outward offset")]
#[then("a new outer curve appears and Offset requests another source curve")]
#[when("the user presses Escape and selects the new outer curve")]
#[then("the new curve is the only selected object and is ordinary geometry")]
#[when("the user clicks the original inner ellipse perimeter")]
#[then("the original ellipse is the only selected object and remains construction geometry")]
#[then("both curves remain visible")]
#[given("the user converts the ellipse to Construction and creates an outward 1 mm offset")]
#[given("the user exits Offset and restores the original ellipse to ordinary format")]
#[when("the user clicks the original ellipse center and opens the nearby pick chooser")]
#[then("the chooser lists \"1. Point (Sketch1)\" followed by \"2. Constraint\"")]
#[then("the original ellipse and its major-axis indicator are highlighted")]
#[then("the offset curve remains visible")]
#[given("the connected profile has an 11 mm right vertical edge")]
#[given("the reconstructed connected profile is visible")]
#[given(
    "a disposable copy of `fixtures/cad/sketch-offset/tapered-profile.opd` is open with Sketch1 being edited"
)]
#[when("the user selects its right vertical edge")]
fn modify_l_o_step_20(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:20");
}

#[then("the connected profile previews and Offset requests an offset position")]
#[when("the user open and dismiss the context menu and type 1")]
#[then("the command-alias input displays 1")]
#[then("the preview disappears and the sketch returns to Ready")]
#[when("the user disables Loop Select in the context menu")]
#[when("the user disables Loop Select")]
#[when("the user select the profile's right vertical edge")]
#[then("the prompt requests Continue")]
#[when("the user choose Continue from the marking menu")]
#[when("the user choose Continue")]
#[then("a single vertical offset line previews")]
#[when("the user place the line with the pointer and exit Offset")]
#[then("the line remains")]
#[when("the user open Measure and select the new line")]
#[then("its displayed length is 11.000 mm")]
#[then("the line disappears")]
#[then("the line returns")]
#[when("the user undo and reopen Offset's context menu")]
#[then("Loop Select is unchecked and Constrain Offset is checked")]
#[when("the user enable Loop Select and reopen the menu")]
#[when("the user enter 1 mm in the focused distance field and press Enter")]
#[then("an inner profile is committed and Offset requests another source curve")]
#[when("the user exit Offset and measure the inner and source right curves")]
#[then("their displayed lengths are 10.000 mm and 11.000 mm respectively")]
#[then("their minimum distance is 1.000 mm and their angle is 0.00 degrees")]
#[then("the inner profile and its annotation disappear")]
#[then("the trial profile and annotation disappear")]
#[then("the inner profile and annotation return")]
#[when("the user selects its right vertical edge and enters 4 mm")]
#[then("no modal warning or separated inner result is visible")]
#[when("the user replace the selected value with 1 mm and press Enter")]
#[when("the user exit Offset and undo")]
#[given("the sketch contains a horizontal curve and a disconnected diagonal")]
#[when("the user select the horizontal curve and then the disconnected diagonal")]
#[then("only the horizontal curve is visibly selected")]
#[then("a parallel horizontal preview and live distance field appear")]
#[then("the preview disappears without a committed offset")]
#[given(
    "a disposable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited"
)]
#[given(
    "the user draws a 10 mm radius circle in Sketch1 and extrudes it symmetrically 20 mm to create a cylindrical solid"
)]
#[given("the user creates and finishes an empty Sketch2")]
fn modify_l_o_step_21(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:21");
}

#[given("the user creates and edits Sketch3 on the original XY plane through the cylinder")]
#[given("the user invokes Project Cut Edges to create the circular section in Sketch3")]
#[given(
    "the sketch is being edited with the solid body visible and obscuring the interior of the projected circle"
)]
#[when("the user invoke Offset and select the circle's right edge")]
#[when("the user enter an offset distance of 2 mm and confirm")]
#[then("a 2 mm annotation appears and Offset requests another source curve")]
#[when("the user press Escape and hide the solid body")]
#[then("the inner circle is visible and remains in the sketch")]
#[given("the user opens Offset and enables Loop Select and Constrain Offset")]
#[when("the user selects the circle and opens the context menu outside it")]
#[then("an outward circle preview and the context menu are visible")]
#[then("Loop Select and Constrain Offset are checked")]
#[then("Constrain Offset and Loop Select are checked")]
#[then("the menu closes and the preview remains")]
#[then("Offset ends, the preview disappears and the source circle remains")]
#[given("the source circle has center (-20, 0) mm and radius 6 mm")]
#[given("a separate outward placement target is at (-10.0433, 0) mm in sketch coordinates")]
#[when("the user invoke Offset, select the circle and place an offset at the target point")]
#[then("a larger circle appears and Offset requests another source curve")]
#[then("a circle is committed and Offset requests another source curve")]
#[when("the user press Escape and measure the new circle")]
#[when("the user exit Offset and measure the new circle")]
#[then("its displayed radius is 9.957 mm and its diameter is 19.913 mm")]
#[then("its length is 62.560 mm and its sweep is 360.00 degrees")]
#[then("the outer circle disappears")]
#[then("the outer circle returns")]
#[when("the user undo and measure the source circle")]
#[then("its displayed radius is 6.000 mm and its diameter is 12.000 mm")]
#[then("its displayed center matches the outer circle's center")]
#[when("the user selects the circle and turns Constrain Offset off in the context menu")]
#[when("the user reopen the context menu")]
#[then("Constrain Offset is unchecked and Loop Select is checked")]
#[when("the user dismisses the menu and places an outward offset at the target point")]
#[when("the user close Measure, undo the new circle and reopen Offset's context menu")]
#[then("Constrain Offset remains unchecked")]
#[when("the user enable Constrain Offset and reopen the context menu")]
fn modify_l_o_step_22(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:22");
}

#[given(
    regex = r#"^`fixtures/cad/(empty-planar-sketch-right|ellipse/empty-yz|line-midpoint/endpoint-target)\.opd` is open with Sketch1 active in Right view and Ready with Snap to Grid disabled$"#
)]
#[given(
    regex = r#"^a (?:writable )?copy of `(fixtures/cad/sketch-mirror/[^`]+)` is open with Sketch1 being edited in (?:RIGHT|TOP) view$"#
)]
#[given(
    regex = r#"^a copy of `(fixtures/cad/sketch-offset/[^`]+\.opd)` is open with Sketch1 being edited in FRONT view$"#
)]
fn modify_l_o_step_23(world: &mut BddWorld, _a0: String) {
    driver::verify_sketch_live(world, "modify_l_o:23");
}
