// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`spline_s_4`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("both splines highlight blue and the selected glyph red")]
#[when("Delete is used")]
#[then("the glyph disappears while the current shapes remain visibly in place")]
#[then("the glyph returns and disappears again")]
#[given(
    "the user applies Smooth to the adjacent splines and deletes the identified relation glyph"
)]
#[given(
    "the user invokes Fix, selects the middle fit point of spline A, then selects spline A and spline B away from their fit points"
)]
#[given("the user exits Fix with locks displayed at the splines' fit points")]
#[then("first-curve selection resumes without a warning and a junction glyph appears")]
#[then("Ready retains the locks while the Smooth glyph disappears and returns through history")]
#[given("Application Options Sketch shows Grid lines off and Minor grid lines on")]
#[given("Snap to grid is unchecked")]
#[then("Snap to grid is unchecked")]
#[then("Snap to grid remains unchecked")]
#[then("the snap setting remains unchecked")]
#[when("Grid lines is checked and Apply clicked")]
#[then("a dense rectangular grid is visible behind the dialog")]
#[when("Minor grid lines is cleared and Apply clicked")]
#[then("fine lines disappear and a coarse rectangular grid remains")]
#[given("Grid lines on and Minor grid lines off have been applied")]
#[when("Grid lines is cleared without Apply and Cancel clicked")]
#[then("the applied coarse grid remains visible")]
#[when("Application Options is reopened")]
#[then("Grid lines is checked and Minor grid lines is unchecked")]
#[when("Minor grid lines is checked and Grid lines cleared and Apply clicked")]
#[then("the grid disappears while axes and geometry remain visible")]
#[then("the sketch returns with 71 dimensions needed and snapping off")]
#[given("an active sketch with 1.000 mm X and Y snap spacing")]
#[given(
    "the user creates a 1 mm thick sheet-metal base from Sketch1 extending toward negative global Y"
)]
#[given(
    "the user adds a 30 mm flange at 90 degrees with a 1 mm bend radius along the 120 mm edge from local (-120, 0) to (0, 0) mm"
)]
#[given("the user creates a Flat Pattern and returns to the folded model")]
#[given(
    "the user creates and edits Sketch2 on the base face at global Y 0.5 mm with local X along global X and local Y along negative global Z"
)]
#[given(
    "the user uses Project Flat Pattern to project the base face and the reverse face of the long flange into Sketch2"
)]
#[given(
    "the user draws a separate axis-aligned rectangle from local (-50, -50) to (-20, -30) mm with horizontal and vertical edge constraints and no links to the projections"
)]
#[given("the user sets document X and Y snap spacing to 1.000 mm")]
#[given(
    "the viewport is calibrated so one pointer location maps to global (-85.590, 0.500, 18.673) mm with snapping disabled at the displayed measurement precision"
)]
#[when("the user creates a point at the fixture pointer location with snapping off")]
#[when("the user creates a point at that calibrated pointer location with snapping off")]
#[when("the user exits Point, open Measure and select the point")]
#[then("Measure reports global position -85.590,0.500,18.673 millimetres")]
#[when("the user closes Measure and undo that point")]
fn spline_s_step_25(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:25");
}

#[when("Measure is closed and the point undone")]
#[when("Measure is closed and this point undone")]
#[when("the user enables snapping and create a point at the same requested screen location")]
#[when("the user enables snapping and creates a point at the same calibrated pointer location")]
#[then("Measure reports global position -86.000,0.500,19.000 millimetres")]
#[when("the user closes Measure and undo that point and disable snapping")]
#[then("the original rectangle and projections remain with 4 dimensions needed")]
#[given("document X spacing 5 mm and Y spacing 3 mm in RIGHT view")]
#[given(
    "a writable copy of `fixtures/cad/snap-to-grid/unequal-grid-yz-71-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("document X spacing is 5 mm and Y spacing is 3 mm")]
#[given(
    "the viewport is calibrated so one pointer location maps to global (0.000, -150.511, 182.986) mm with snapping disabled at the displayed measurement precision"
)]
#[when("Snap to Grid is enabled and Point clicked at screen 503,803")]
#[when("Snap to Grid is enabled and Point is clicked at that calibrated pointer location")]
#[when("Point is ended and its committed point selected in Measure")]
#[when("Point is ended and the comparison point selected in Measure")]
#[then("Measure reports global position 0.000,-150.000,183.000 mm")]
#[when("snapping is disabled and Point clicked at the same requested screen location")]
#[when("snapping is disabled and Point is clicked at the same calibrated pointer location")]
#[then("Measure reports global position 0.000,-150.511,182.986 mm")]
#[then("Ready reports 71 dimensions needed with snapping off")]
#[given("Snap to Grid is unchecked in the fixture sketch")]
#[given("Snap to Grid is unchecked")]
#[given("Snap to Grid is off")]
#[given("Snap to Grid is checked")]
#[when("the user chooses it from the context menu")]
#[then("the corresponding bottom status control is highlighted")]
#[then("Snap to Grid is checked")]
#[when("the user chooses it again and reopen the context menu")]
#[then("Snap to Grid is unchecked")]
#[then("the menu closes and the sketch is Ready with 4 dimensions needed")]
#[given("an active sheet-metal sketch")]
#[given(
    "the MCAD Software uses a disposable copy of `fixtures/preferences/snap-to-grid-scenario03` as its application configuration"
)]
#[given(
    "the user opens Application Options Sketch, enables Grid lines and Minor grid lines, disables Grid lines again, applies the settings and closes the options"
)]
#[when("the user opens Tools Application Options Sketch")]
#[then("Snap to grid and Grid lines are unchecked")]
#[then("Minor grid lines and Axes are checked")]
#[when("the user closes Application Options and open Document Settings Sketch")]
#[then("Snap Spacing X and Y each display 1.000 mm")]
#[then("Grid Display shows 2 snaps per minor and 10 minor lines per major")]
#[when("the user clicks Cancel without typing into a field")]
fn spline_s_step_26(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:26");
}

#[then("Document Settings closes")]
#[given("the fixture sketch has document X and Y snap spacing 1 mm")]
#[given("document X and Y snap spacing are each set to 1 mm")]
#[when("the user opens Document Settings Sketch")]
#[when("Document Settings Sketch is reopened")]
#[when("X is replaced by 5 and Y by 3 using separate inputs")]
#[when("Apply is clicked and Document Settings closed")]
#[then("X displays 5.000 mm and Y displays 3.000 mm")]
#[then("grid intervals remain 2 snaps per minor and 10 minor lines per major")]
#[when("Cancel is clicked without changing those fields")]
#[then("the applied unequal spacing remains available for the placement observation")]
#[given("the reopened Sketch settings retain X spacing 5 mm and Y spacing 3 mm")]
#[given("document Sketch settings have been applied with X spacing 5 mm and Y spacing 3 mm")]
#[given("the Sketch settings are reopened")]
#[when("selected X spacing is replaced by 0 and Tab pressed")]
#[then("a modal says Invalid expression for X snap spacing")]
#[then("X displays 0.000 mm and Y is selected")]
#[when("Y is replaced by 1 and X is selected and replaced by 1")]
#[then("Apply becomes disabled without another warning")]
#[then("Document Settings closes and snapping remains off")]
#[given("the user starts Spline Control Vertex and places the first vertex at (0, 0) mm")]
#[given("the user selects Spline Control Vertex from the ribbon flyout and presses Escape")]
#[given(
    "the user creates a control spline through vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm and accepts it with the green check"
)]
#[given(
    "the user starts Control Vertex Spline, places vertices (0, 0) and (20, 10) mm and cancels the preview"
)]
#[given(
    "the user creates a control spline with vertices (0, 0) and (20, 10) mm, presses Enter and exits creation"
)]
#[given(
    "the user creates a control spline with vertices (60, 0), (80, 20), (40, 20) and (60, 0) mm, presses Enter and exits creation"
)]
#[given("the two-vertex result is retained after exiting creation")]
#[given("the accepted return-to-start curve is present")]
#[when(
    "the user choose Spline Control Vertex and place vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
#[when(
    "the user chooses Spline Control Vertex and places vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
#[when(
    "the user restarts Control Vertex Spline and places vertices (0, 0), (10, 20), (30, 20) and (40, 0) mm"
)]
#[when("the user starts Control Vertex Spline and places vertices (0, 0) and (20, 10) mm")]
#[when("the user selects Spline Control Vertex and supplies vertices (0, 0) and (20, 10) mm")]
#[when(
    "the user starts Control Vertex Spline and places vertices (60, 0), (80, 20) and (40, 20) mm"
)]
#[when("the user click the visible first vertex again")]
#[when(
    "the user creates a control spline with vertices (0, 0), (20, 20), (-20, 20) mm and clicks the initial vertex location (0, 0) mm"
)]
#[when("the user click the remembered spline ribbon command")]
#[when("the user start the remembered Control Vertex Spline command")]
#[when("the user places control vertices (0, 0) and (20, 10) mm")]
#[when("the user open and dismiss the creation menu")]
fn spline_s_step_27(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:27");
}

#[when("the user right-click before placing a vertex")]
#[when("the user starts Control Vertex Spline and places the first point at (1400, 900)")]
#[when(
    "the user clicks positions 50 pixels right and 60 pixels down, then 150 pixels right and 60 pixels down, relative to the first point"
)]
#[when(
    "the user clicks positions 50 pixels right and 20 pixels down, 150 pixels right and 20 pixels down, and 200 pixels right at the first point's screen height"
)]
#[then("the two lower-edge clicks show no additional preview")]
#[then("a curve and control polygon appear with interior vertices off the curve")]
#[then("a curve and its control polygon are visible")]
#[then("the interior control vertices visibly lie away from the curve")]
#[then("a curved preview and dotted control polygon appear")]
#[then("the interior polygon vertices visibly sit below the curve")]
#[then("the preview is a small loop-shaped curve")]
#[then("the next-point prompt and mini-toolbar are visible")]
#[then("Ready returns with the curve retained")]
#[then("the bowed open spline and its off-curve control polygon remain")]
#[then("a pointed loop-shaped spline remains with its control polygon visible")]
#[then("the first-point prompt returns and the pending input is cleared")]
#[then("no accepted spline remains at the preview location")]
#[then("the preview disappears and Ready is restored")]
#[then("Ready returns without placing a new spline")]
#[then("the curve disappears")]
#[then("the new curve and control polygon disappear")]
#[then("the curve and polygon return")]
#[then("they return")]
#[then("Select first point is displayed")]
#[then("Select first point remains")]
#[then("the menu closes while Select first point remains")]
#[then("the result is accepted and Select first point returns")]
#[then("Select first point returns with the curve accepted")]
#[then("the curve is accepted and Select first point returns")]
#[then("the creation menu includes Point Snaps and checked Autoproject")]
#[then("no degree selector is visible in that menu")]
#[then("Ready returns with 92 dimensions needed and no new spline is placed")]
#[given(
    "a writable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited and Ready"
)]
#[given("the user creates and enters a 2D sketch on an origin plane")]
#[given("the open control-vertex spline exists")]
#[given("the control-vertex spline and its control polygon are visible")]
#[given("the open curved control spline is present")]
#[given("the control spline and its polygon are visible")]
#[given("the shallow spline and separate return-to-start curve are visible")]
#[given("the shallow spline is visible")]
fn spline_s_step_28(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:28");
}

#[given("the return-to-start loop-shaped spline and its control polygon are visible")]
#[given("the accepted two-vertex control spline is present")]
#[given("the open control-vertex spline and separate rectangle are visible")]
#[given("the window and viewport match the recorded 1700 by 1012 pixel layout")]
#[given(
    "the 1700 by 1012 pixel window is framed so the recorded insertion location lies over the shallow spline selection region"
)]
#[given(
    "the 1700 by 1012 pixel window is framed so the recorded insertion locations lie over the shallow spline selection region"
)]
#[given(
    "the apparent interior vertex appears at (1450, 920) in the recorded 1700 by 1012 pixel window layout"
)]
#[given(
    "the off-curve vertex appears at (309, 243) in the recorded 1700 by 1012 pixel window layout"
)]
#[given("the left endpoint appears at (758, 371) in the recorded 1700 by 1012 pixel window layout")]
#[given(
    "the user inserts a vertex approximately 40 percent along the shallow spline and exits Insert Vertex in this session"
)]
#[given(
    "the user inserts a vertex at (1480, 916) and exits the insertion command in the current session"
)]
#[given("the user inserts a vertex at (1480, 916) and exits Insert Vertex")]
#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate Insert Vertex sessions"
)]
#[given(
    "the user inserts vertices at (1480, 916) and (1540, 914) in separate sessions to reach 105 dimensions needed"
)]
#[given(
    "the user inserts vertices approximately 30 percent and 70 percent from the shallow spline's left end in one Insert Vertex command and exits it in this session"
)]
#[given(
    "the user inserts vertices at (1430, 907) and (1570, 906) within one Insert Vertex command and exits it"
)]
#[given("the insertion remains after exiting its command")]
#[given("both placements remain with 109 dimensions needed")]
#[given(
    "the user opens Insert Vertex on the return-to-start control spline with 109 dimensions needed"
)]
#[when("the user select Insert Vertex from its curve context menu")]
#[when("the user chooses Insert Vertex on the shallow spline")]
#[when("the user clicks a visible left-side portion of the spline")]
#[when("the user clicks the shallow curve approximately 40 percent of the way from its left end")]
#[when("the user chooses Insert Vertex and clicks (1480, 916)")]
#[when(
    "the user opens Insert Vertex again and inserts a vertex approximately 60 percent along the shallow spline"
)]
#[when("the user opens Insert Vertex and clicks (1540, 914)")]
#[when(
    "the user starts Insert Vertex on the shallow spline and inserts a vertex approximately 30 percent from its left end"
)]
#[when("the user starts Insert Vertex and clicks (1430, 907)")]
#[when(
    "the user inserts another vertex approximately 70 percent from the spline's left end without leaving the command"
)]
#[when("the user clicks (1570, 906) without leaving the command")]
#[when(
    "the user choose Insert Vertex and click the recorded left endpoint screen location (758, 371)"
)]
#[when("the user clicks empty canvas at (-50, -50) mm, away from the curve")]
#[when("the user press Escape with the selection chooser visible")]
#[when("the user open the marking menu and click OK")]
#[when("the user right-clicks empty canvas")]
#[when("the user right-click empty canvas")]
#[when("the user clicks Cancel Esc")]
#[when("the user click Cancel Esc")]
#[when("the user exits Insert Vertex")]
#[when("the user presses Ctrl+Y again")]
fn spline_s_step_29(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:29");
}

#[then("the prompt requests a position on the spline for more control")]
#[then("the insertion command remains active")]
#[then("the control polygon changes and 135 dimensions are needed")]
#[then("the control polygon changes and 137 dimensions are needed")]
#[then("the chooser disappears while the insertion prompt remains")]
#[then("the chooser closes while the insertion prompt remains")]
#[then("Ready is restored and the insertion remains")]
#[then("Ready returns and the insertion remains")]
#[then("Ready returns retaining the modified control polygon")]
#[then("Ready returns with the insertion retained and 103 dimensions needed")]
#[then("Ready returns and the insertion remains with 105 dimensions needed")]
#[then("Ready returns and both inserted vertices remain")]
#[then("Ready returns and both insertions remain")]
#[then("Ready returns with both placements retained")]
#[then("the sketch still shows 135 dimensions needed")]
#[then("the sketch again shows 135 dimensions needed")]
#[then("the control polygon changes and 103 dimensions are needed")]
#[then("the control polygon changes and 105 dimensions are needed")]
#[then("the polygon changes and 107 dimensions are needed")]
#[then("the polygon changes again and 109 dimensions are needed")]
#[then("the control polygon changes and the insertion command remains active")]
#[then("the control polygon changes and the insertion prompt remains active")]
#[then("the control polygon changes again")]
#[then("the command remains active with a Curve chooser visible")]
#[then("a Curve chooser is visible")]
#[then("a Curve Sketch1 chooser is visible")]
#[then("the active marking menu offers Cancel Esc and OK")]
#[then("Cancel Esc and OK are visible in the active marking menu")]
#[then("the previous control polygon returns")]
#[then("the previous polygon returns and 100 dimensions are needed")]
#[then("the polygon state before both insertions returns")]
#[then("the inserted control polygon returns")]
#[then("the inserted polygon returns and 103 dimensions are needed")]
#[then("the polygon state after the first insertion returns")]
#[then("the polygon state after both insertions returns")]
#[then("the one-placement state returns with 107 dimensions needed")]
#[then("the first placement returns with 107 dimensions needed")]
#[then("the initial state returns with 105 dimensions needed")]
#[then("both placements return with 109 dimensions needed")]
#[then("the insertion prompt remains and 109 dimensions are still needed")]
fn spline_s_step_30(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:30");
}

#[then("no visible polygon change or error dialog appears")]
#[then("the earlier control polygon returns and 135 dimensions are needed")]
#[then("the modified control polygon returns and 137 dimensions are needed")]
#[given("Polygon Visibility is checked for the two-vertex spline")]
#[given("the curved fixture has Polygon Visibility checked")]
#[when("the user open its recorded context menu")]
#[when("the user reopen the curve menu")]
#[when("the user select Close Loop from its context menu")]
#[when("the user choose Close Loop from its menu")]
#[when("the user choose Close Loop and acknowledge its instructions")]
#[when("the user clicks an edge of the separate rectangle")]
#[when("the user expand the message preference list")]
#[when("the user choose Convert to Interpolation from the curve context menu")]
#[when("the user choose Properties")]
#[when("the user click Polygon Visibility and reopen the curve menu")]
#[when("the user click it again and reopen the curve menu")]
#[when("the user toggle Polygon Visibility off")]
#[when("the user toggle it on again")]
#[when("the user dismiss the menu and undo")]
#[then("Insert Vertex and Convert to Interpolation are available")]
#[then("Close Loop is available and Polygon Visibility is checked")]
#[then("Close Loop and checked Polygon Visibility are visible")]
#[then("no Close Spline toggle is visible in that menu")]
#[then("Polygon Visibility is checked")]
#[then("the dotted off-curve polygon disappears while the curve remains visible")]
#[then("the dotted polygon and interior vertex markers return")]
#[then("Geometry Properties opens with Default line color, type and weight")]
#[then("Scale is unchecked with its 1.00 field disabled")]
#[then("Apply is disabled while OK and Cancel are enabled")]
#[then("no spline degree field is shown in this dialog")]
#[then("instructions request connected curves until the loop is closed")]
#[then("an instruction dialog describes selecting connected curves until closure")]
#[then("it describes Ctrl-click to clear selections")]
#[then("the message preference reads Always show this message")]
#[then("Always show this message is the current preference")]
#[then("the list closes with Always show this message retained")]
#[then(
    "always, once per operation, suppress this session and suppress forever choices are visible"
)]
#[then("the dialog closes and the open spline remains unchanged")]
#[then("the instruction dialog closes before curve selection")]
#[then("the status requests sketch geometry to close the loop")]
fn spline_s_step_31(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:31");
}

#[then("no visible connection is added and the selection prompt remains")]
#[then("Ready returns with the open spline retained")]
#[then("points are shown on the curve in place of the off-curve control polygon")]
#[then("interpolation points return")]
#[then("the control polygon returns")]
#[when("the user clicks that apparent interior vertex region")]
#[then("a Point Sketch1 chooser appears")]
#[when("the user drags from (1450, 920) to (1450, 880) and releases")]
#[when("the user drags from (309, 243) to (320, 180) and releases")]
#[then("the post-release view does not establish visible vertex displacement or curve reshaping")]
#[then("no visible vertex displacement or loop reshaping is established after release")]
#[when("the user right-click the recorded off-curve vertex region")]
#[then("a point-style menu shows Center Point and checked Polygon Visibility")]
#[then("Properties and Measure are available")]
#[then("no degree selector or numeric coordinate field is visible in that menu")]
#[then("the menu closes and a Point Sketch1 chooser is visible")]
#[given(
    "the user selects the first interior vertex in Move, chooses a free-canvas base 41 pixels right and 99 pixels down from that vertex, and accepts a destination 80 pixels below the base in the current session"
)]
#[given("the coupled Move deformation is retained")]
#[when("the user opens Move and clicks the first interior vertex")]
#[when("the user explicitly chooses its Point Sketch1 candidate")]
#[when(
    "the user chooses a free-canvas Base Point 41 screen pixels right and 99 pixels down from that vertex"
)]
#[when("the user chooses a destination 80 screen pixels below that base")]
#[then("the interior vertex and the left endpoint visibly move down")]
#[then("the spline changes shape while the right-side points remain at their initial locations")]
#[then("the coupled deformation returns")]
#[then("the deformation remains and Ready returns")]
#[then("the initial control polygon and curve return")]
#[given("the return-to-start spline has both endpoints at (60, 0) mm")]
#[given("the user opens Region Properties from that spline menu")]
#[given("Region Properties has no selections")]
#[when("the user clicks inside and on the boundary of the return-to-start spline")]
#[then("no loop is added and Calculate remains disabled")]
#[when("the user selects an edge of the separate rectangle")]
#[then("Sketch Loop1 is listed and that polygon fills blue")]
#[then("Sketch Loop1 is listed and its region fills blue")]
#[then("Calculate becomes enabled")]
#[then("only the polygon comparison remains listed and filled")]
#[when("the user click the spline at the location used to open its curve menu")]
#[when("the user click Done without calculating")]
#[then("Region Properties closes and Ready returns")]
fn spline_s_step_32(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:32");
}
