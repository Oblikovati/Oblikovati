// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`modify_l_o_1`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/sketch-line/empty-xy.opd` is open with its empty XY sketch being edited")]
#[given(
    "`fixtures/cad/sketch-line/empty-xy.opd` is open with its empty XY sketch being edited and Ready"
)]
#[given("the user starts Line and selects a start point")]
#[given(
    "the user starts Line, accepts a 4 mm horizontal segment, then accepts a perpendicular 4.0565 mm segment using dynamic input, leaving Line active"
)]
#[given("the two connected straight segments form the open sides of a right triangle")]
#[given(
    "the user creates a line using dynamic length 10 mm and angle 30 degrees, accepts it, and exits Line in this session"
)]
#[given("the user starts Line and accepts one segment, leaving the next segment pending")]
#[given(
    "the user starts Line and accepts two connected segments, leaving the dynamic length field active"
)]
#[given("the user starts Line, accepts two connected segments and leaves a third preview pending")]
#[given(
    "the user starts Line, chooses a start point, enters zero in the length field and presses Enter"
)]
#[given("the user creates and accepts a 4 mm line with a 30 degree dynamic angle, then exits Line")]
#[given(
    "the user creates and accepts a 4 mm line with a 30 degree dynamic angle, exits Line, and reopens its length dimension"
)]
#[given(
    "the user creates a 4 mm line with a 30 degree dynamic angle, exits Line, edits its length to 5 mm and closes Measure in this session"
)]
#[given(
    "a copy of `fixtures/cad/sketch-line/viewport-source-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the horizontal source segment is visible")]
#[given(
    "the window and viewport match the recorded 1700 by 1012 pixel layout with the source endpoint at (900, 400)"
)]
#[given("the user opens Precise Input, starts Line and acquires the source endpoint")]
#[when("the user drags from (900, 400) to (1000, 500) and releases")]
#[when(
    "the user acquires the source endpoint and drags from (900, 400) to (1000, 500), then releases"
)]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/numeric-reference-target-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the 13.544 mm reference curve is visible")]
#[when(
    "the user start Line and choose the fixed target point at Y 8.270 mm, Z 18.544 mm as the start point"
)]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/numeric-lines.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the sketch contains the reconstructed numeric line and reference curve")]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/line-chain-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the reconstructed Line groups show 20 dimensions needed")]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/measured-arc-28.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/arc-history-compact-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the initial sketch shows 24 dimensions needed")]
#[given(
    "the source line, tangent arc and following line have been retained in the current session with their creation history"
)]
#[given(
    "Measure identifies the arc with radius 2.580 mm, diameter 5.160 mm, length 4.200 mm and sweep 93.27 degrees"
)]
#[given("its center is X 0.000, Y 1.203, Z 38.923 mm")]
#[then("its center is X 0.000, Y 1.203, Z 38.923 mm")]
#[given("the user closes Measure and shows the constraints on the chain")]
#[when("the arc creation and then the following line creation are redone")]
#[then("the count returns to 28")]
#[when("the user opens Measure and selects the restored arc")]
#[when("the user selects the arc in Measure")]
#[then("radius is 2.580 mm, diameter is 5.160 mm, length is 4.200 mm and sweep is 93.27 degrees")]
#[when("the user closes Measure and opens Undo history")]
fn modify_l_o_step_1(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:1");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/measured-arc-chain-28.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the user measures the arc and closes Measure")]
#[when("the user closes and reopens the part, then edits its sketch in the same session")]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/hud-separated-arc-chain-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "the upper horizontal source is separate from the retained arc and following line, with 28 dimensions needed"
)]
#[then("a straight pending preview remains")]
#[then("the status bar displays length 10.271 mm and angle 229.88 degrees")]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/viewport-source-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the user starts Line and acquires the horizontal source endpoint")]
#[given("the source endpoint is at (1550,190) in the recorded window layout")]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/two-segment-right-58-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "the retained two-segment source visibly ends near (1590,295) in the recorded window layout"
)]
#[when("I select Line and choose a start point")]
#[when("the user select Line and choose a start point")]
#[when("press Escape before an endpoint")]
#[then("no new segment is visible at the canceled location")]
#[given("an editable sketch is Ready")]
#[then("the dynamic input closes and Ready returns")]
#[given("Line is active and a start point has been selected")]
#[when("I select a distinct endpoint")]
#[when("the user select a distinct endpoint")]
#[then("Line offers the next connected segment from that endpoint")]
#[then("Ready returns and the accepted segment remains")]
#[given("Line has a newly chosen start point")]
#[when("I double-click the intended endpoint as one uninterrupted gesture")]
#[when("the user double-click the intended endpoint as one uninterrupted gesture")]
#[then("the straight segment is accepted and Line requests a new start")]
#[when("I exit Line then undo once")]
#[when("the user exit Line then undo once")]
#[then("only that last segment disappears")]
#[then("the segment returns")]
#[when("the user redo")]
#[given("two connected segments have been accepted")]
#[given("Line is active with two accepted connected segments and a pending third preview")]
#[given("Line is active with its dynamic length field selected")]
#[then("both accepted segments remain visible and Line remains active")]
#[when("the user move the pointer to display a nonzero pending segment and press Ctrl+Z again")]
#[then("the accepted segments and pending preview remain visible")]
#[when("the user terminate Line through marking-menu OK and press Ctrl+Z at Ready")]
#[then("the second accepted segment disappears")]
fn modify_l_o_step_2(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:2");
}

#[then("the second segment returns")]
#[when("I press Ctrl+Y")]
#[when("the user press Ctrl+Y")]
#[when("the user choose OK in the marking menu")]
#[then("Line ends and Ready returns")]
#[then("the two accepted segments remain")]
#[then("the pending third preview is discarded")]
#[given("the separate one-segment chain is accepted and the next segment is pending")]
#[when("I open the active menu")]
#[when("the user open the active menu")]
#[then("Restart is enabled and Close is disabled")]
#[when("I choose Restart")]
#[when("the user choose Restart")]
#[then("the pending preview disappears and the accepted segment remains")]
#[then("Line requests a new start point")]
#[given(
    "two connected straight segments in the recorded triangle fixture have been accepted with Line still active"
)]
#[when("I open the active context menu and choose enabled Close")]
#[when("the user open the active context menu and choose enabled Close")]
#[then("a third edge connects the current end to the first point")]
#[then("Line returns to start-point selection")]
#[given("the recorded source line ends at (1550,190) with Line active")]
#[when("the user drag from (1550,190) to (1590,260) and release")]
#[when("the user click (1590,300)")]
#[then("a connected straight descending segment appears")]
#[when("the user drag from (1590,300) to (1530,350) and release")]
#[then("the pending preview is straight with a length and angle HUD")]
#[then("Ready appears with the two earlier straight segments retained")]
#[then("the pending preview disappears")]
#[given("the retained source visibly ends near (1590,295)")]
#[when("the user restart Line and drag from that endpoint to (1510,370) and release")]
#[then("a straight pending preview and length-angle HUD appear")]
#[when("the user right-click at (1510,370)")]
#[then("the active Line menu offers Cancel (ESC) and OK")]
#[then("Line and AutoProject are checked and Close is disabled")]
#[when("the user click Cancel (ESC)")]
#[then("Ready returns with 58 dimensions needed")]
#[then("the pending preview is removed with the two earlier segments retained")]
#[when("I open Measure and select the segment")]
#[when("the user open Measure and select the segment")]
#[when("the user measure the visible upper segment")]
fn modify_l_o_step_3(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:3");
}

#[then("Measure reports its length as 10.000 mm")]
#[then("Measure identifies a Curve of length 10.000 mm")]
#[given("a length-four segment remains after exiting Line")]
#[when("the user press M and select the segment")]
#[then("Measure identifies Curve with Length 4.000 mm")]
#[when("I click Done")]
#[when("the user click Done")]
#[then("the panel closes and the segment remains")]
#[given("a line has a driving length dimension storing 4 mm")]
#[when("the user open the length dimension and type 5 then press Escape")]
#[then("the editor closes and the shorter segment remains")]
#[when("I reopen the annotation")]
#[when("the user reopen the annotation")]
#[then("the stored expression is 4 mm")]
#[given("the driving length dimension is reopened with 4 mm selected")]
#[when("the user type 5 and press Enter then Escape")]
#[then("the segment lengthens with annotation 5 and retained annotation 30.00")]
#[then("Selection 1 is Curve with Length 5.000 mm")]
#[then("the measurement panel closes")]
#[given("the length dimension was changed to 5 mm and Measure is closed")]
#[when("I press Ctrl+Z")]
#[when("the user press Ctrl+Z")]
#[then("annotation 4 and the shorter segment return")]
#[then("annotation 5 and the longer segment return")]
#[when("I leave Line and select the triangle interior in Region Properties")]
#[when("the user leave Line and select the triangle interior in Region Properties")]
#[then("Sketch Loop1 is accepted and Calculate reports area 8.113 square millimetres")]
#[given(
    "\"fixtures/cad/sketch-line/viewport-source.opd\" is open with its isolated 13.854 mm source line visible"
)]
#[then("the new segment appears in the sketch")]
#[then("Line continues from the accepted endpoint")]
#[given("the existing branch starts at an interior point of the rectangle edge")]
#[then("the pending line starts at the junction and dynamic length and angle inputs are visible")]
#[when("the user clicks a distinct second point and presses Escape")]
#[then("a second accepted branch line extends from the junction")]
#[then("both branch lines share the same junction sketch point")]
#[then("the existing geometry remains in place")]
#[when("type 0 in its length HUD and press Enter")]
#[then("the length expression remains red")]
#[then("the endpoint-selection prompt remains without a modal dialog")]
#[then("no accepted new segment is visible")]
fn modify_l_o_step_4(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:4");
}

#[given("Line is active and its length input contains a rejected zero")]
#[when("the user press Ctrl+A and type 4")]
#[then("length 4.000 mm is locked and the angle field is selected")]
#[when("the user type 3 and 0 separately and press Enter")]
#[when("press Tab then type 3 and 0 separately and press Enter")]
#[then("the segment is accepted and Line continues endpoint selection")]
#[then("Ready appears with annotations 4 and 30.00")]
#[given("the recorded numeric-input sketch fixture is Ready")]
#[given("the recorded length-10 and angle-30 segment has been accepted and Line exited")]
#[then("its numeric annotations disappear")]
#[then("the numeric annotations return")]
#[then("the sketch is Ready")]
#[when("I undo its creation")]
#[when("the user undo its creation")]
#[when("I redo creation")]
#[when("the user redo creation")]
#[when("the user enter 10 in the length field")]
#[when("the user press Tab to lock length and select angle")]
#[when("the user enter 30 in the angle field")]
#[when("the user press Return and then Escape")]
#[then("the retained annotations show 10 and 30.00 degrees")]
#[when("the user dismiss the transient selector and undo then redo the creation")]
#[then("the numeric annotations disappear and return")]
#[given("a horizontal source segment in an editable YZ sketch")]
#[given("Line is active at its endpoint with Precise Input open")]
#[when("the user drag from the endpoint and release")]
#[then("the pending preview remains straight")]
#[when("the user open the Line context menu and press Escape to dismiss it")]
#[when("the user open the Line context menu and press Escape")]
#[then("the menu closes while Line and the pending straight preview remain active")]
#[when("the user press Escape again to end Line")]
#[when("the user press Escape again")]
#[then("Line ends and the horizontal source remains")]
#[when("the user restart Line and close Precise Input through its toolbar options")]
#[when("the user acquire the source endpoint and drag from it, then release")]
#[then("only the accepted horizontal source remains")]
#[given("the recorded YZ sketch fixture contains an isolated horizontal reference curve")]
#[when("the user start Line and choose a start point")]
#[when("the user enter length 10 and angle 30 in separate dynamic fields and accept")]
#[when("the user exit Line and open Measure")]
fn modify_l_o_step_5(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:5");
}

#[when("the user select the new curve and the horizontal reference")]
#[then("Measure reports the new curve length as 10.000 mm")]
#[then("the reference length is 13.544 mm")]
#[then("the angle between them is 60.00 degrees")]
#[then("the minimum and maximum distances are 9.664 mm and 21.681 mm")]
#[when("the user close Measure, undo and redo creation")]
#[when("the user open Measure and select both curves again")]
#[then("the lengths, angle and distances have the same displayed values")]
#[given("the recorded YZ sketch fixture contains the numeric line and horizontal reference")]
#[when("the saved sketch is edited and the two curves are selected in Measure")]
#[when("Finish Sketch settles and the part document is saved, closed, and reopened")]
#[then("the numeric curve measures 10.000 mm and the reference measures 13.544 mm")]
#[then("their angle is 60.00 degrees and minimum distance is 9.664 mm")]
#[then("the maximum distance is 21.681 mm with minimum delta X 0.000 Y 8.270 Z 5.000 mm")]
#[given("the retained Line groups after Ready-state Redo show 20 dimensions needed")]
#[when("the user finish the sketch and save the part document")]
#[when("close its document tab then reopen the part document and edit the saved sketch")]
#[then("the upper-left two-edge chain and original source are visible")]
#[then(
    "the 10 and 30.00 annotations, triangle, separate horizontal segment and oblique segment remain"
)]
#[then("Ready shows 20 dimensions needed in RIGHT view")]
#[given("an editable sketch with the captured geometry is active")]
#[given(
    "the recorded sketch fixture is active after the Line start point was clicked twice at the same screen coordinate"
)]
#[given("an editable sketch contains a retained arc and shows 28 dimensions needed")]
#[when("its Curve is selected in Measure")]
#[then("radius is 2.580 mm and diameter is 5.160 mm")]
#[then("length is 4.200 mm and sweep is 93.27 degrees")]
#[then("its center is X 0.000 Y 1.203 Z 38.923 mm")]
#[given("the retained source line, arc and following line")]
#[when("Undo first hides constraint glyphs")]
#[when("the user press Undo once")]
#[then("geometry and the 28-dimension count remain")]
#[then("constraint glyphs disappear while geometry and the 28-dimension count remain")]
#[when("the user press Undo again")]
#[when("the user press Undo once more")]
#[then("the following line disappears and the count becomes 26")]
#[then("the arc disappears and the count becomes 24")]
#[when("further Undo removes the following line then the arc")]
#[then("the counts become 26 then 24")]
#[when("both creations are redone")]
#[then("the count returns to 28 and all displayed arc measurements match")]
fn modify_l_o_step_6(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:6");
}

#[then("the history lists Create Line, Create Tangent Arc, Create Line latest first")]
#[given("the measured arc fixture is finished and saved")]
#[when("the part is closed, reopened and its sketch edited in the same session")]
#[then("the chain remains with 28 dimensions needed")]
#[then("arc radius, diameter, length, sweep and center match the baseline")]
#[given("Sketch HUD is enabled")]
#[when("HUD is temporarily disabled and Line acquires the original source endpoint")]
#[when("a drag from 1232,355 to 1400,500 is released")]
#[then("a straight pending preview remains with length 10.271 mm and angle 229.88 degrees")]
#[when("Escape cancels the preview")]
#[then("the retained fixture remains at 28 dimensions needed")]
#[when("HUD is restored and Application Options reopened")]
#[then("HUD is checked again")]
#[given("an empty editable planar sketch is active")]
#[when("I select Line and click two distinct points")]
#[when("the user select Line and click two distinct points")]
#[then("one segment joins the points and the command offers a connected next segment")]
#[then("the command ends and the visible segment remains")]
#[when("the user change the length dimension to 12 mm and accept")]
#[when("the user measure both endpoints")]
#[then("their distance is 12.000 mm")]
#[then("their global coordinates are (0.000, 5.196, 3.000) and (0.000, -5.196, -3.000) mm")]
#[then("their displayed coordinate differences are (0.000, 10.392, 6.000) mm")]
#[when("the user close Measure and undo the accepted edit")]
#[then("the visible length and extent return to 10 mm")]
#[then("the recorded 10 mm baseline is restored")]
#[then("the visible length and extent return to 12 mm")]
#[then("the 30.00-degree annotation remains")]
#[when("the user open Measure and select the segment away from its midpoint")]
#[then("the curve length is 10.000 mm")]
#[when("the user click empty canvas to clear the selection")]
#[when("the user click empty canvas to clear the endpoint pair")]
#[when("the user select both endpoints")]
#[then("their distance is 10.000 mm")]
#[then("their coordinates are (0.000, 4.330, 2.500) and (0.000, -4.330, -2.500) mm")]
#[then("their displayed coordinate differences are (0.000, 8.660, 5.000) mm")]
#[then("their average equals the chosen origin within displayed precision")]
#[then("their average remains the origin within displayed precision")]
#[when("the user select the origin")]
#[then("Measure reports Point (0.000, 0.000, 0.000) mm")]
fn modify_l_o_step_7(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:7");
}

#[when("the user invoke Midpoint Line")]
#[given("an empty sketch in RIGHT view in a metric part document")]
#[when("the user invoke Midpoint Line and choose the sketch origin as midpoint")]
#[when("the user press 1 and then 0 in the length field")]
#[then("length 10.000 mm is locked and the angle field is selected")]
#[when("the user press 3 and then 0 in the angle field")]
#[then("the command requests another midpoint")]
#[then("the segment remains with 10 mm and 30.00-degree annotations")]
#[then("the sketch reports Fully Constrained in this fixture")]
#[given("the origin-centered midpoint line has a driving length dimension of 10 mm")]
#[given("the same midpoint line has length 10 mm and angle 30 degrees")]
#[given(
    "an origin-centered midpoint line with a 10 mm driving length and 30-degree driving angle has been created"
)]
#[given(
    "the user creates a midpoint line at the origin using a 10 mm driving length and 30-degree driving angle"
)]
#[when("the user open the length dimension and enter 12 using separate key presses")]
#[when("the user press Escape and reopen the length dimension")]
#[then("its stored expression remains 10 mm")]
#[when("the user select the sketch origin as the midpoint")]
#[when("the user select the sketch origin as its midpoint")]
#[when("the user select the sketch origin again for the endpoint")]
#[then("the prompt requests the end of the line")]
#[then("Select end of line remains active")]
#[then("no segment is added")]
#[then("the displayed length is 0.000 mm")]
#[then("no error dialog or new segment appears")]
#[given("a separate target point lies 7.673 mm along positive sketch X from the origin")]
#[when("the user select the sketch origin as the midpoint and the target point as the endpoint")]
#[when(
    "the user select the sketch origin as the midpoint and a point 7.673 mm along positive sketch X as the endpoint"
)]
#[then("a segment extends to both sides of the chosen midpoint")]
#[then("the segment is retained")]
#[then("the segment is removed")]
#[when("the user measure the restored segment")]
#[then("Measure displays Curve length 15.346 mm")]
#[given("`fixtures/cad/viewport/planar-kit.opd` is open with Sketch1 being edited")]
#[given("Measure is open and the arc midpoint is selectable")]
#[when("the user selects the arc midpoint")]
#[then("the selection is identified as a Middle Point")]
#[when("the user clears the selection and selects the arc near its start")]
#[then("the selection is identified as a Curve")]
#[given("Measure is open and the isolated measured line is visible")]
#[when("the user selects the line in the viewport")]
fn modify_l_o_step_8(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:8");
}
