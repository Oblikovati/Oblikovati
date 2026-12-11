// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`spline_s_6`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the context list does not offer Convert to CV Spline or Spline Tension")]
#[then("the spline remains in place")]
#[then("the spline and rectangle remain in place")]
#[then("the handle and spline remain in place")]
#[when("the user clicks the middle fit point and expands the nearby pick chooser")]
#[then("the chooser lists a Point followed by a Curve in the active sketch")]
#[when("the user chooses the Curve candidate and right-clicks empty viewport space")]
#[when("the user right-clicks the middle fit point")]
#[then(
    "the curve returns to its ordinary color and the point-specific marking menu offers Center Point"
)]
#[then("the context list offers Select Other and Activate Handle")]
#[when("the user dismisses the menu and right-clicks empty viewport space")]
#[then("the middle fit point is blue and its point-specific actions remain available")]
#[when("the user right-clicks the spline curve away from its fit points")]
#[when("the user clicks the spline endpoint and expands the nearby pick chooser")]
#[when("the user dismisses the menu, clicks the same endpoint, and expands its pick chooser")]
#[then("the chooser lists Point, Curve, and Spline in that order")]
#[when("the user chooses the Spline candidate and right-clicks empty viewport space")]
#[then("a short line through the endpoint and its end markers are highlighted blue")]
#[then("the rest of the spline curve remains in its ordinary color")]
#[then("the entire spline is blue and the marking menu offers Construction and Display Curvature")]
#[given("the user creates a separate rectangle with geometric constraints")]
#[given("the user selects the interpolation curve and dismisses its context menu")]
#[given("the selected curve shows its fit points and short handle graphics")]
#[then("the spline curve returns to its ordinary color")]
#[then("the selection is empty")]
#[then(
    "its fit-point markers remain visible while the selection-dependent handle graphics disappear"
)]
#[when("the user opens Spline Tension")]
#[when("the user reopens Spline Tension")]
#[given("the user selects the closed spline and opens Spline Tension")]
#[given("the user selects the open spline and opens Spline Tension")]
#[given(
    "the user opens Spline Tension, drags its thumb to midtrack and accepts with the green check"
)]
#[given(
    "the user accepts midtrack tension, reopens Spline Tension and drags the thumb to the right end without accepting"
)]
#[given(
    "the user accepts midtrack tension, reopens Spline Tension, previews the right-end setting and cancels that preview"
)]
#[given("the thumb is at the left end")]
#[given("the open spline has its tension thumb at the left end")]
#[then("the thumb is at the left end in this fixture")]
#[then("its initial thumb is at the left end rather than midtrack")]
#[given("the midrange tension was accepted with the green check")]
#[given("the accepted tension is at midrange")]
#[given("the midrange tension was accepted")]
fn spline_s_step_41(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:41");
}

#[given("the open dialog previews right-end tension")]
#[given("the later right-end preview was canceled")]
#[then("a separate dialog shows a slider labeled 0 through 100")]
#[then("green check, Default and close controls are visible")]
#[when("the user clicks the slider track near its left end")]
#[then("the thumb advances a short distance and a green changed-curve preview appears")]
#[when("the user presses Escape and reopen Spline Tension")]
#[then("the original curve shape and left-end thumb position return")]
#[then("the earlier curve shape and left-end thumb return")]
#[when("the user drags the thumb approximately to midtrack")]
#[when("the user drags its tension thumb to midtrack")]
#[then("a changed green curve preview appears")]
#[then("a green changed preview appears beside the blue original")]
#[then("the dialog closes and the changed shape remains selected")]
#[then("its thumb remains at midtrack")]
#[then("its thumb is at midtrack again")]
#[then("the accepted curve shape and midtrack thumb return")]
#[when("the user clicks Default")]
#[then("the thumb does not visibly move")]
#[then("the thumb remains at midtrack and the preview remains visible")]
#[when("the user drags the thumb to the right end and click Default again")]
#[then("the thumb remains at the right end")]
#[when("the user clicks the dialog X")]
#[then("the dialog closes and the accepted curve shape returns")]
#[then("the dialog closes and Ready returns")]
#[then("the unchanged tension dialog closes")]
#[when("the user presses Ctrl+Z and reopen Spline Tension")]
#[when("the user presses Escape and Ctrl+Y")]
#[when("the user accepts with the green check")]
#[when("the user creates and accepts a separate spline through (60, 0), (80, 10) and (100, 0) mm")]
#[when("the user opens Spline Tension for that new spline")]
#[given(
    "the user opens `fixtures/cad/split/long-line-right-candidate.opd` and edits Sketch1 in RIGHT view"
)]
#[given("a fixed point marks the line interior 2.623 mm from its left endpoint")]
#[given("the circle has radius 2.553 mm and center X 14.568 Y -4.085 Z 0.000 mm")]
#[given("the horizontal line passes through its center")]
#[given(
    "the user invokes Split, selects the upper circular portion and exits Split in this session"
)]
#[given("the circle is divided into two semicircular curves")]
#[when("the user invokes Split and selects the line portion between the arc intersections")]
#[when("the user invokes Split and opens the sketch context menu")]
#[when("the user chooses Cancel [ESC] before selecting a curve")]
fn spline_s_step_42(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:42");
}

#[when("the user invokes Split and selects the line interior at the marked point")]
#[when("the user presses Escape and measures the two selectable portions")]
#[when("the user closes Measure, undoes Split and measures the line again")]
#[when("the user closes Measure, redoes Split and measures both portions again")]
#[when("the user invokes Split and selects the circle's upper edge")]
#[when("the user invokes Split and selects the upper circular portion")]
#[when("the user presses Escape and measures the upper and lower curved portions separately")]
#[when("the user undoes Split and measures the circle")]
#[when("the user closes Measure, redoes Split and measures the upper semicircle")]
#[when("the user invokes Split and selects near the curve's midpoint")]
#[when("the user presses Escape and measures the upper-left curved edge")]
#[when("the user invokes Split and targets its right endpoint")]
#[when("the user exits Split and measures the left curve portion")]
#[then("intersection markers appear and the overall line outline remains visible")]
#[then("the command continues to request a curve to split")]
#[then("the Split selection prompt remains active")]
#[then("Split is checked and Cancel [ESC] is available")]
#[then("Split continues to request a curve and no error dialog appears")]
#[then("their lengths are 2.623 mm and 3.344 mm")]
#[then("their minimum distance is 0.000 mm and their angle is 0.00 degrees")]
#[then("one curve spans the former portions and measures 5.967 mm")]
#[then("no visible shape change or error dialog appears")]
#[then("the circle outline remains visible")]
#[then("two intersection markers appear")]
#[then("the full circular outline remains visible")]
#[then("each curve has radius 2.553 mm, length 8.021 mm and sweep 180 degrees")]
#[then("both centers are X 14.568 Y -4.085 Z 0.000 mm")]
#[then("one full-circle curve measures 16.043 mm and 360 degrees")]
#[then("the upper semicircle highlights separately and measures 8.021 mm and 180 degrees")]
#[then("its displayed radius and center match the full circle")]
#[then("the entire semicircle highlights as one curve")]
#[then("Measure reports length 8.021 mm and sweep 180 degrees")]
#[then("an interior marker appears while the line outline remains visible")]
#[then("only that portion highlights and measures 103.602 mm")]
#[then("the entire line highlights and measures 206.514 mm")]
#[given("constraint-removal policy is set to Prompt")]
#[given("the rectangle has a vertical right edge joined to horizontal edges")]
#[when("Stretch selects the right edge and its lower-right junction as base")]
#[when("No is chosen for removing geometric constraints")]
#[when("a point 5 mm to the right of the base is clicked")]
fn spline_s_step_43(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:43");
}

#[then("geometry selection returns with the vertical boundary farther right")]
#[then("the connected horizontal segment is visibly longer")]
#[then("the accepted geometry remains")]
#[given("Stretch is selecting geometry with Precise Input enabled")]
#[then("coordinate fields are not yet displayed")]
#[when("the standalone diagonal and its lower-left endpoint as base are selected")]
#[then("the endpoint prompt, triad, X and Y toolbar and reset controls appear")]
#[when("X=5 and Y=0 are entered and Escape is pressed")]
#[then("the preview is discarded")]
#[given(
    "the user opens Stretch, enables Precise Input, disables optimization and cancels the command"
)]
#[given("the standalone line starts at its lower location")]
#[when("Stretch reopens")]
#[then("Precise Input is retained checked and optimization unchecked")]
#[when(
    "the same line and its lower-left endpoint at the sketch origin are selected as geometry and base"
)]
#[when("X=5 and Y=0 are entered and Return pressed")]
#[then("Stretch returns to geometry selection with the line displaced upward")]
#[then("the accepted displacement remains")]
#[when("Undo and immediate Redo are invoked")]
#[then("the lower and upper positions respectively return")]
#[given("Stretch is open with Precise Input and Optimize for Single Selection unchecked")]
#[when(
    "the user drags a right-to-left crossing box around only the isolated line's right endpoint"
)]
#[when("the settled state is observed")]
#[then("no selected highlight appears")]
#[then("no selection highlight appears")]
#[when(
    "the user clicks empty canvas above and right of that endpoint, then clicks the opposite empty-canvas corner"
)]
#[given("geometric constraint removal is set to Prompt and Always show this message is enabled")]
#[given("a fresh Stretch command with Precise Input off")]
#[when("the linked rectangle upper edge is selected")]
#[when("Base Point is activated and its upper-left corner chosen")]
#[then("Always show this message is displayed")]
#[then("Yes and No are available with No highlighted")]
#[then("the response is still pending at this checkpoint")]
#[given("the user opens Stretch with geometric constraint policy Prompt")]
#[given("the temporary rectangle upper edge is selected with geometric Prompt")]
#[given("its upper-left base has opened the constraint-removal question")]
#[when("Yes is clicked")]
#[then("the question closes and endpoint entry displays a detached-edge preview")]
#[then(
    "Stretch returns to geometry selection with the upper edge detached above the side endpoints"
)]
#[then("the accepted detached edge remains")]
#[given(
    "the user opens Stretch with geometric policy Prompt, selects the rectangle upper edge and its upper-left base, chooses Yes and accepts a 5 mm upward target"
)]
fn spline_s_step_44(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:44");
}

#[given("the detached-edge Prompt Yes result has been accepted")]
#[then("the rectangle top edge returns")]
#[when("a fresh Stretch selects the same edge and original base")]
#[then("the geometric constraint-removal question returns")]
#[when("No is clicked and Escape cancels the preview")]
#[then("Stretch closes with the original rectangle visually restored")]
#[then("the isolated pair still displays fx:80")]
#[given(
    "Base Point is active, Pin Mini-Toolbar Position is unchecked, and the toolbar's settings-button position lies over the viewport"
)]
#[when(
    "the user remembers the settings-button position and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
#[then("the toolbar remains at its earlier position initially")]
#[then("the toolbar later appears at the new position")]
#[when("the user clicks the remembered settings-button position")]
#[when("the user clicks the remembered settings-button location")]
#[then("the click sets a canvas base rather than opening settings")]
#[when("the user opens settings at the relocated position")]
#[then("Pin Mini-Toolbar Position is visibly unchecked")]
#[given("the user zooms out to show the upper-right diagonal and the separate fx:80 pair")]
#[given("the user opens Stretch with Precise Input enabled and selects the diagonal")]
#[given(
    "the toolbar settings-button position lies over the viewport and Pin Mini-Toolbar Position is unchecked"
)]
#[given(
    "the user enters Base Point and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
#[given(
    "the user clicks the original settings-button location to set a canvas base, opens settings at the relocated toolbar and clicks Pin Mini-Toolbar Position"
)]
#[given(
    "the user remembers the relocated settings-button location and drags the toolbar handle another 200 pixels right and 100 pixels down"
)]
#[given("the remembered location lies over the viewport after the toolbar moves")]
#[then("Stretch returns to geometry selection with the diagonal displaced")]
#[then("the command closes and the accepted displacement remains")]
#[then("the diagonal returns to its earlier upper-right position")]
#[then("the fx:80 isolated pair remains visible")]
#[when(
    "the user reopens Stretch with Precise Input, enters Base Point and clears Pin Mini-Toolbar Position in toolbar settings if it is checked"
)]
#[when("the user closes Stretch")]
#[given("the user closes Stretch")]
#[given(
    "the user opens Stretch with Precise Input enabled, selects the diagonal and enters Base Point"
)]
#[given("the user drags the toolbar handle 200 pixels right and 100 pixels down")]
#[given(
    "the user enables Pin Mini-Toolbar Position at the relocated toolbar and drags its handle another 200 pixels right and 100 pixels down"
)]
#[when("Stretch is reopened and Base Point is entered")]
#[then("the toolbar is visible at the second dragged location")]
#[when("Pin is clicked and settings reopened")]
#[then("the settings toggle dismisses the menu without canceling Stretch")]
#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its lower-left endpoint as base"
)]
#[given("the diagonal has reached precise endpoint entry")]
#[when("toolbar settings are opened")]
fn spline_s_step_45(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:45");
}

#[then("Precise Input is unchecked and the toolbar disappears")]
#[then("Stretch remains at endpoint entry with an unaccepted preview")]
#[when("Precise Input is checked again")]
#[then("the toolbar returns")]
#[given(
    "the user opens Stretch, enables Precise Input, selects the diagonal and chooses its upper-right endpoint as base"
)]
#[given("the precise endpoint toolbar and endpoint triad are visible")]
#[then("the triad appears at the sketch origin and X and Y display zero")]
#[then("Stretch and its toolbar close and the original visible diagonal remains")]
#[given("the first dimension attempt produced no annotation and was canceled")]
#[when("a fresh Dimension command selects only the diagonal away from its midpoint")]
#[when("the annotation placement is clicked")]
#[then("Edit Dimension identifies d150 with 164.5210814 mm")]
#[then("its extension lines show a vertical-component dimension")]
#[when("Return and Escape are pressed")]
#[then("the annotation remains")]
#[then("the spacing dimension remains")]
#[given("d150 remains on the diagonal")]
#[given("the viewport is zoomed to show the diagonal and its upper endpoint")]
#[given("the user opens Stretch and turns off Precise Input and Optimize for Single Selection")]
#[when("the user clicks near the upper endpoint")]
#[then("a Point candidate is shown")]
#[when("the user clicks the candidate header, activates Base Point and clicks the endpoint")]
#[when(
    "the user clicks the upper endpoint candidate row, activates Base Point and clicks the endpoint again"
)]
#[then(
    "Stretch returns to geometry selection without establishing an accepted endpoint selection or showing a dimensional question"
)]
#[given("the user opens Stretch")]
#[when("the complete diagonal is selected away from its midpoint")]
#[when("Base Point and its upper endpoint are clicked")]
#[then("Stretch reaches endpoint entry without a dimensional question")]
#[then("Stretch closes and the original visible diagonal and d150 remain")]
#[given(
    "the user zooms out and frames the diagonal, rectangle and both neighboring horizontal lines"
)]
#[given(
    "a separate horizontal line lies well above a rectangle and another line lies close to its top edge"
)]
#[given(
    "the user creates vertical dimension d150 on the diagonal at 164.5210814 mm during this edit session and exits General Dimension"
)]
#[when(
    "the user invokes General Dimension, selects the upper horizontal line, the rectangle-top midpoint candidate and then the top edge away from its midpoint, and places the annotation"
)]
#[then("Edit Dimension instead shows d151 as 4.9348926 mm near the rectangle")]
#[when("its existing value is accepted and the command exited")]
#[when("four individual Undo chords are supplied")]
#[then("d151 and d150 annotations disappear on the second and fourth Undo respectively")]
#[then(
    "the original visible fixture returns to its pre-dimension state with 122 dimensions needed"
)]
#[given("two separate horizontal fixture lines are visible")]
#[given("Dimension selects each line away from its midpoint and places a vertical annotation")]
fn spline_s_step_46(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:46");
}

#[then("the extension lines span the two fixture rows")]
#[then("Edit Dimension shows reused d150 as 98.7655386 mm")]
#[given("the temporary pair has d150 spacing 98.7655386 mm")]
#[when("d150 is edited character by character to 2*50")]
#[when("Return accepts the expression")]
#[then("the displayed spacing is 100")]
#[when("the dimension editor is reopened")]
#[when("d150 is reopened")]
#[then("it displays 2 mm * 50 ul")]
#[given("the isolated pair spacing has the verified expression 2 mm * 50 ul")]
#[given("a fixed point marks the model-space target 31.034 mm above the upper line")]
#[given("a fixed point marks the model-space target 31.032 mm above the upper line")]
#[given(
    "the user scrolls down over the viewport until that target is approximately 30 screen pixels above the upper lineâs left endpoint"
)]
#[when("Stretch is opened with Precise Input off")]
#[when("If No Equation is selected before the upper line is selected")]
#[when("its left endpoint is chosen as base")]
#[when("the marked target is clicked")]
#[then("only the upper line moves and the lower line remains at its row")]
#[then("the spacing displays 131.034")]
#[when("Done closes Stretch and d150 is opened")]
#[then("the editor displays the numeric value 131.034 mm")]
#[when("Escape closes the editor and Ctrl+Z is pressed")]
#[then("the displayed spacing returns to 100 and the original pair rows return")]
#[given("d150 has its restored constant arithmetic expression")]
#[when("its selected expression is replaced by clicking the visible 80 dimension")]
#[then("the editor inserts d129")]
#[when("Return accepts it and d150 is reopened")]
#[then("the spacing displays fx:80 and the editor retains d129")]
#[given("the isolated pair spacing references d129 and displays fx:80")]
#[given("the dependency fixture is at its baseline rows with fx:80 spacing")]
#[given("Stretch has Precise Input off and If No Equation selected")]
#[when("only the upper line is selected")]
#[when("its left endpoint is the base and the target is 30 screen pixels upward")]
#[then("both lines move upward while spacing remains fx:80")]
#[then("no dimensional question appears")]
#[when("Done and Ctrl+Z are invoked")]
#[then("the baseline dependency fixture rows return")]
#[when(
    "the user opens Stretch and sets the dimensional constraint policy to Always before selecting the upper line"
)]
#[when("the upper line left endpoint is chosen as base and the marked upward target is chosen")]
#[then("only the upper line moves and spacing displays 111.032 without fx")]
fn spline_s_step_47(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:47");
}

#[when("Prompt is restored and Done closes Stretch")]
#[then("the editor displays numeric 111.032 mm")]
#[when("Escape then Ctrl+Z are invoked and d150 reopened")]
#[then("the baseline rows and fx:80 return and the editor retains d129")]
#[when("X and Y coordinate mode and Absolute reference are selected")]
#[then("the triad appears at the displayed sketch origin")]
#[when("Tab selects Y and 0 is entered")]
#[then("a diagonal preview begins at the origin")]
#[then("Stretch returns to geometry selection with the relocated diagonal")]
#[then("the accepted placement remains")]
#[then("the isolated dependency pair remains at fx:80")]
#[given("the user opens Stretch, enables Precise Input and selects Cartesian Absolute reference")]
#[given("Stretch retains Cartesian Absolute reference and Precise Input on")]
#[when("the diagonal is selected and Base Point activated")]
#[when("the reference menu selects Relative")]
#[when("Precise Input is disabled and Escape pressed")]
#[then("Stretch closes with the diagonal at its baseline")]
#[then("no base or endpoint was accepted in this sequence")]
#[given(
    "the user scrolls down over the viewport until the full rectangle and fixed target are visible"
)]
#[given("the user scrolls down over the viewport until the full rectangle is visible")]
#[given("the horizontal line previously measured 116.334 mm")]
#[given("a separate fixed point marks the rightward target 167.610 mm from its left endpoint")]
#[when("the user opens Stretch and chooses the lineâs right endpoint Point candidate")]
#[when("the same point is chosen as Base Point")]
#[when("the marked rightward canvas target is clicked")]
#[then("Stretch returns to selection with a longer horizontal line")]
#[then("its left endpoint stays at the same visible location")]
#[then("linked rectangle geometry widens")]
#[when("Done closes Stretch and Measure selects the line as Curve")]
#[then("its displayed length is 167.610 mm")]
#[then("the displayed length is 167.610 mm")]
#[when("Measure closes and Undo then Redo are invoked")]
#[then("the shorter and longer visible results return respectively")]
#[then("Finish and Save retain the longer result")]
#[given(
    "the user opens Stretch and moves the lower horizontal line right endpoint from its original position to the fixed marked target"
)]
#[given("the user finishes the sketch and saves the disposable part")]
#[when("Ctrl+F4 closes the part")]
#[when("Ctrl+O and Open reload the saved part in the same session")]
#[when("the saved sketch is edited and Measure selects the horizontal curve")]
#[then("the longer line and widened rectangle remain visible")]
fn spline_s_step_48(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:48");
}
