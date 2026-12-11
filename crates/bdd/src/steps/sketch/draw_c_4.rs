// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`draw_c_4`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the edge dimension text without a modifier")]
#[then("the linear dimension is the only selected object")]
#[given("the regular circle is selected")]
#[when("the user choose Construction from its context menu and clear selection")]
#[then("the circle uses a broken construction outline")]
#[then("the circle uses a broken outline")]
#[given("no geometry is selected and Construction is off")]
#[when("the user enable Construction and create a line")]
#[then("the new line uses construction geometry")]
#[then("pre-existing regular curves remain regular")]
#[given("the circle has been converted to Construction and is selected")]
#[when("the user toggle Construction and clear selection")]
#[then("the curve returns to regular sketch geometry")]
#[then("the circle returns to a continuous regular outline")]
#[given("the user converts the circle to Construction in this session as the last committed edit")]
#[when("the user undo and redo the conversion")]
#[then("regular and construction appearances are restored respectively")]
#[given("the circle is regular sketch geometry")]
#[when("the user finish the sketch, return to Ready and start Extrude")]
#[when("finish the sketch, return to Ready and start Extrude again")]
#[when("click the circle interior")]
#[when("click the same interior location")]
#[when("the user sets the extrusion distance to 10 mm")]
#[then("1 Profile from 1 Sketch Plane is selected with a 10 mm cylindrical preview and OK enabled")]
#[when("the user cancel Extrude, edit the sketch and convert that circle to Construction")]
#[then("Select Profiles remains unchanged with no solid preview and OK disabled")]
#[when("the user cancel Extrude and edit the sketch")]
#[then("the circle context menu shows Construction checked")]
#[when("the user toggle Construction off")]
#[given("Copy is open with the source circle selected and the recorded options unchecked")]
#[when("its center is chosen as base point and the first endpoint is clicked")]
#[then("a displaced circle appears while the original remains")]
#[then("Copy continues to request another endpoint")]
#[then("Copy offers another endpoint")]
#[then("Copy continues requesting another endpoint")]
#[then("Copy continues requesting another endpoint without an error or question")]
#[then("Copy remains active for another endpoint without an error or question")]
#[then("Copy remains at endpoint selection without a question or error")]
#[given("the user makes two canvas Copy placements of the circle and clicks Done in this session")]
#[then("only the second copied circle disappears")]
fn draw_c_step_25(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_c:25");
}

#[then("the second copied circle returns while the first and source remain")]
#[given("Copy has been opened without selecting source geometry")]
#[then("the dialog closes without a displaced copy")]
#[given("the user copies the source circle to a separate location in this session")]
#[when("they are measured as separate Curves")]
#[then("both show diameter 8.375 mm and radius 4.187 mm")]
#[then("both have diameter 8.375 mm and radius 4.187 mm")]
#[then("both show circumference 26.310 mm and angle 360.00 degrees")]
#[then("both have circumference 26.310 mm and angle 360.00 degrees")]
#[given("Copy is open with the circle selected at Base Point and Precise Input checked")]
#[when("the coordinate mode dropdown is opened")]
#[then("X/Y, X/angle, Y/angle and Distance/angle choices are visible")]
#[then("the coordinate-mode menu offers the four coordinate modes")]
#[when("X/Y is chosen")]
#[when("the user select X and Y coordinate")]
#[then("separate X and Y fields appear")]
#[then("separate X and Y fields are shown")]
#[when("the user open Copy and press Escape before selecting geometry")]
#[then("the Copy dialog closes")]
#[when("the user reopen Copy and select the source circle")]
#[when("the user activate Base Point and choose its center")]
#[then("the prompt requests an end point for copy")]
#[when("the user press Escape without accepting an endpoint")]
#[then("the dialog closes and the original circle remains")]
#[then("no displaced circle appears")]
#[given("Copy is open with its options unchecked")]
#[when("the user select the source and its center base point")]
#[when("the user accept a displaced endpoint")]
#[when("the user press Escape and dismiss the transient point selector")]
#[then("the accepted copy and the original circle remain")]
#[then("the displaced circle returns")]
#[then("the displaced circle disappears and the source remains")]
#[given(
    "the user copies the circle by 59.338 mm, finishes Copy, then invokes Undo and Redo in this session"
)]
#[when("the user measure its circumference and the source circumference as Curves")]
#[then("their center distance is 59.338 mm")]
#[then("minimum and maximum distances are 50.963 mm and 67.713 mm")]
#[given(
    "the user copies the circle to a separate location, clicks Done and reopens Copy in this session"
)]
#[when("the user enable Precise Input and select the source circle")]
#[when("the user activate Base Point and expose the input bar")]
#[when("the user press Escape without accepting a base point or endpoint")]
fn draw_c_step_26(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_c:26");
}

#[then("Copy and its input bar close with no additional circle placed")]
#[then("no numeric coordinate is accepted during this inspection sequence")]
#[given("Copy has Clipboard and Precise Input unchecked")]
#[when("Optimize for Single Selection is enabled")]
#[when("the ellipse perimeter is selected")]
#[when("the source ellipse is selected")]
#[then("Base Point becomes active without clicking its button")]
#[then("the status requests a base point")]
#[then("Copy requests a base point")]
#[given(
    "the user opens Copy, enables single-selection optimization and Precise Input, and selects the ellipse"
)]
#[given(
    "the user opens Copy, enables Precise Input and single-selection optimization, and selects the ellipse"
)]
#[given("X/Y mode and Relative reference are selected")]
#[given("Relative reference is selected")]
#[when("the ellipse center is chosen as base point")]
#[when("the ellipse center is accepted as base point")]
#[when("individual keys enter X=20 and Y=0")]
#[then("both the source and the upper ellipse remain visible")]
#[then("the upper ellipse returns while the source remains")]
#[then("only the upper ellipse disappears")]
#[then("only the original ellipse remains")]
#[then("only the source ellipse remains")]
#[then("the added ellipse disappears")]
#[then("the copy disappears")]
#[given("Copy has Clipboard checked and the ellipse selected")]
#[when("the center base and displaced endpoint are clicked")]
#[then("the source and first displaced ellipse remain")]
#[then("only the pasted ellipse disappears")]
#[when("Ctrl+V is pressed at the pointer position")]
#[then("a third ellipse appears without a paste dialog or additional placement click")]
#[then("the pasted ellipse returns")]
#[then("the pasted ellipse and first displaced copy are removed and the source remains")]
#[given(
    "the user enables Clipboard, Precise Input and Optimize for Single Selection, copies the ellipse and pastes it in the same sketch"
)]
#[given("the user undoes the pasted ellipse and the copied ellipse in this session")]
#[when("Copy is reopened")]
#[then("Clipboard is unchecked and Precise Input and optimization are checked")]
#[then("Copy and its toolbar close without an added ellipse")]
#[given("Copy has the ellipse selected with X/Y precise input")]
#[given("Copy is at Base Point with the ellipse selected and X/Y input visible")]
#[when("Absolute is selected before the base point")]
#[when("Absolute is selected again")]
fn draw_c_step_27(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_c:27");
}

#[then("the triad moves to the visible sketch origin")]
#[then("the triad moves back to the visible origin")]
#[then("Copy requests an endpoint and the triad returns to the source center")]
#[then("the reference icon returns to the Relative appearance")]
#[given(
    "the user opens Copy, selects the ellipse, enables X/Y precise input, accepts its center as base and selects Absolute at endpoint entry"
)]
#[when("individual keys enter X=0 and Y=0")]
#[then("a copied ellipse appears centered at the visible axes intersection")]
#[then("the original ellipse and the origin-positioned copy remain")]
#[then("only the trial origin-positioned copy disappears")]
#[when("Reposition Triad is activated")]
#[when("the triad center and recorded remote canvas point are clicked")]
#[then("the settled reference still shows the triad near the ellipse center")]
#[then("no copied ellipse appears")]
#[given(
    "the user opens Copy, selects the ellipse, enables precise X/Y input and attempts to reposition the triad at a remote canvas point"
)]
#[when("Reset to Origin is clicked")]
#[then("the triad moves to the visible sketch origin and X/Y fields clear")]
#[then("the source ellipse remains selected in its original location")]
#[given("a copy of `fixtures/cad/sketch-copy/circle-source.opd` is open with Sketch1 being edited")]
#[given(
    "a copy of `fixtures/cad/sketch-copy/ellipse-source.opd` is open with Sketch1 being edited"
)]
#[given(
    "a copy of `fixtures/cad/sketch-copy/hourglass-source.opd` is open with Sketch1 being edited"
)]
#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse-offset.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[when("Undo is pressed again")]
#[when("Undo is pressed twice")]
#[when("Redo is pressed")]
#[when("Escape is pressed before accepting the base")]
#[when("Escape is pressed before a base point is accepted")]
#[given("Copy is open with Clipboard, Precise Input and optimization off")]
#[when("the upper line and lower hourglass edge are selected with ordinary clicks")]
#[when("a base point and an endpoint 10 mm in the positive sketch Y direction are supplied")]
#[then("copies of both lines appear and Copy continues requesting endpoints")]
#[then("both copied lines remain beside the originals")]
#[then("both added lines return together")]
#[then("both isolated upper lines remain visible")]
#[then("the original connected hourglass retains its shape")]
#[then("the copied lower edge remains across the original hourglass")]
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done in this session"
)]
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done"
)]
#[then("both added lines disappear while the original sources remain")]
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, clicks Done, then undoes and redoes the placement"
)]
#[when("the sketch is finished and its part is saved and closed")]
fn draw_c_step_28(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_c:28");
}

#[when("the saved part is reopened and its sketch edited in the same session")]
#[given(
    "the user starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
#[when("q is pressed without focusing a coordinate field")]
#[then("Command alias input shows Q instead of changing X")]
#[when("Backspace clears the alias and X is clicked and selected with Ctrl+A")]
#[when("q is pressed")]
#[then("X contains red q")]
#[then("Copy remains at endpoint entry without accepting another line")]
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, finishes the sketch and saves the part"
)]
#[given(
    "the user edits the sketch, starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
#[given("the user focuses X, enters q and selects the red q")]
#[when("individual keys replace X with -5 and Y with 0")]
#[then("the source remains and a new nearby line appears")]
#[when("precise input is disabled and optimization enabled and Done clicked")]
#[then("the temporary new line disappears and the saved source-pair fixture remains")]
#[when("Distance and X axis angle is selected with the source center as base")]
#[when("distance 20 and angle 90 are entered and accepted with Return")]
#[then("the source and copy to its left remain visible")]
#[when("X coordinate and X axis angle is selected")]
#[when("X 5 and angle 45 are accepted from the source-center base")]
#[then("Return leaves Copy active for another endpoint")]
#[then("Return accepts without a question or error and keeps endpoint selection active")]
#[then("a copy remains above and left of the source")]
#[then("the source and a nearby copy above and left remain")]
#[when("Y 5 and angle 45 are entered from the source-center base")]
#[given("the selected ellipse at Copy base-point selection with the precise toolbar visible")]
#[when("Pin is enabled and Settings is reopened")]
#[then("Pin has a checkmark")]
#[when("Auto Fade is enabled")]
#[then("the mode selector and lower row hide while numeric fields remain visible")]
#[when("the numeric Y field is hovered")]
#[then("the full toolbar returns")]
#[then("Settings shows Pin and Auto Fade checked")]
#[given("the user opens Copy at base-point selection, enables precise input, Pin and Auto Fade")]
#[when("Auto Fade and Pin are disabled with intervening menu inspections")]
#[when("Close is selected in Settings")]
#[then("the toolbar and triad disappear while the Copy dialog remains open")]
#[then("Precise Input is unchecked")]
#[then("Copy closes without adding an ellipse")]
#[given("the user opens Create Block on the rectangle and separate circle")]
fn draw_c_step_29(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_c:29");
}

#[when("the user select the four rectangle edges individually")]
#[then("the blue selection accumulates and the separate circle is excluded")]
#[when("the user select the rectangle corner at the sketch origin as the insertion point")]
#[when("the user check insertion-point Visibility and accept Block1")]
#[then("Blocks and Block1:1 appear in the browser")]
#[then("the four selected rectangle edges remain in their original visible positions")]
#[then("the separate circle is excluded")]
#[given("the sketch contains a rectangle and a separate circle")]
#[when("the user select the four rectangle edges in Create Block and accept")]
#[then("a block instance appears and the separate circle remains outside its selection")]
#[when("the user open Create Block and cancel")]
#[then("no block is added and existing geometry is retained")]
#[given("the user creates and accepts a block from the four rectangle edges in this session")]
#[then("block browser entries disappear and return respectively")]
#[then("undo retains the original rectangle as ungrouped curves")]
#[given("the sketch contains an isolated 206.514 mm horizontal line")]
#[when("the user open Create Block and select the line")]
#[when("the user activate Insert Point and click its left endpoint")]
#[then("Geometry selection becomes active again")]
#[when("the user enable Visibility and repeat Insert Point selection at the right endpoint")]
#[when("the user accepts Block1")]
#[then("the line remains at its original visible position")]
#[then("its length is 206.514 mm")]
#[given("no block geometry is selected")]
#[when("the user open Create Block")]
#[then("the dialog displays Geometry and Insert Point selectors")]
#[then("it displays insertion-point Visibility, Block Name and Description controls")]
#[then(
    "Geometry Select is active, Visibility is unchecked, Block Name is Block1 and Description is empty"
)]
#[then("the dialog closes without a visible new block entry")]
#[given("the sketch has a created block and a separate circle")]
#[when("the user enter Edit Block, add an inner Center Point circle and finish")]
#[then("selecting Block1:1 highlights its rectangle and new circle together")]
#[then("the separate upper circle remains unselected")]
#[given("the Block1 definition and retained red Block1:2 instance are present")]
#[when("the user expand Blocks and open Properties on the Block1 definition")]
#[then("Geometry Properties shows Varies... color and disabled Varies... scale")]
#[then("Line Type and Line Weight are Default and Apply is disabled")]
#[when("the user select Cyan and click Apply")]
#[then("the dialog stays open with Apply disabled")]
#[when("the user click Cancel and reopen Properties on the definition")]
fn draw_c_step_30(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_c:30");
}

#[then("Line Color is Cyan")]
#[then("Scale is checked with enabled 1,00")]
#[then("the placed block is still visibly red in the parent sketch view")]
#[when("the user click Cancel, press Ctrl+Z and reopen definition Properties")]
#[then("color and disabled scale show Varies... again")]
#[then("the restored mixed properties dialog closes")]
#[given("the user selects Tangent Circle, exits the command and opens Block1 in Edit Block")]
#[when("the user invoke the current Circle command and attempt a center click")]
#[then("the command requests a first line and no circle is created by that click")]
#[when("the user press Escape and choose Circle then Center Point")]
#[when("the user click a center and circumference point inside the block")]
#[when("the user press Escape and Finish")]
#[then("the added circle remains in the block editing result")]
#[given("Create Block is open and proposes Block2 with an empty Description")]
#[when("the user select the separate circle")]
#[when("the user replace Block Name with a and enter Description x")]
#[when("the user clicks Cancel and reopen Create Block")]
#[then("Block Name is Block2 and Description is empty")]
#[then("no geometry is selected and OK and Apply are disabled")]
#[then("no a definition or a:1 instance was created")]
#[given("Create Block is open with the separate circle selected")]
#[then("definition a appears under Blocks and a:1 appears under Sketch1")]
#[then("both a browser entries disappear and the parent circle remains visible")]
#[then("definition a and instance a:1 return")]
#[then("the accepted circle appearance returns")]
#[given("definitions Block1 and a and their instances already exist")]
#[when("the user open Create Block and select the lower-right circle")]
#[when("the user replaces the Block3 proposal with a and click Apply")]
#[then("an owned failure window says Failed to create a block from sketch entities")]
#[when("the user expand the failure tree")]
#[then("the detail says The new name is already used")]
#[when("the user click Cancel in the failure window")]
#[then("Create Block resets to Block3 with empty Description and no selection")]
#[then("OK and Apply are disabled and existing a and a:1 remain")]
#[given("the user sets the separate lower-right circle color to red")]
#[given("the user opens Create Block and selects that circle")]
#[when("the user select all Block Name text and press BackSpace")]
#[then("Block Name is empty and OK and Apply remain enabled")]
#[then("a blank-labeled definition and an instance labeled :1 appear")]
#[then("the dialog stays open proposing Block4 with cleared selection and Description")]
fn draw_c_step_31(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_c:31");
}

#[then("the status shows 262 dimensions needed")]
#[then("the dialog closes and the blank definition and :1 instance remain")]
#[then("those entries disappear and the parent red circle and 259 count return")]
#[then("those entries and the blue interrupted circle and 262 count return")]
#[then("the empty-name trial is removed")]
fn draw_c_step_32(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_c:32");
}

#[given(regex = r#"^the user creates a single-distance ([0-9]+) mm chamfer and undoes it$"#)]
#[then(regex = r#"^the chooser closes and the complete (left|right) circle is blue$"#)]
#[then(regex = r#"^the complete (left|right) circle is purple and unselected$"#)]
#[given(
    regex = r#"^`fixtures/cad/coincident/(overlap|overlap-related|points|oblique-separate|oblique-joined|circle-point)\.opd` is open with Sketch1 being edited$"#
)]
#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/sketch-block/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"#
)]
fn draw_c_step_33(world: &mut BddWorld, _a0: String) {
    driver::verify_sketch_live(world, "draw_c:33");
}

#[given(
    regex = r#"^a copy of `fixtures/cad/(centerline|sketch-chamfer)/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"#
)]
#[given(
    regex = r#"^a copy of `fixtures/cad/circle-tangent/(square-supports|ellipse-dimensioned|measured-rectangle-candidate|bounded-supports-candidate|three-tangent-aligned|three-tangent-aligned-diameter10)\.opd` is open with Sketch1 being edited( and Ready)?$"#
)]
fn draw_c_step_34(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_sketch_live(world, "draw_c:34");
}
