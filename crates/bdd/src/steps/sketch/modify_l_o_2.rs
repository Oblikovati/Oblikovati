// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`modify_l_o_2`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Measure reports Selection 1 as Curve")]
#[then("Measure reports the line length as 13.854 millimeters")]
#[given("the accepted source and reflected circles are visible")]
#[given("the separate source and reflected circles are retained after Mirror")]
#[when("the user drags the source right rim 20 screen pixels to the right")]
#[then("no visible size or position change is established")]
#[when(
    "the user clicks empty canvas to clear the highlights and drags the reflected center 40 pixels right and 20 pixels down"
)]
#[then("no visible position change appears")]
#[when("the user place a diameter dimension on the source circle")]
#[when("replace its value with 80 using separate key presses and accept")]
#[then("both source and reflected circles enlarge")]
#[given("the recorded source diameter edit to 80 mm is accepted")]
#[when("the user measure the source and reflected circles separately")]
#[then("each reports diameter 80.000, radius 40.000 and length 251.327 mm")]
#[then("the source center is (0.000, -129.560, -130.922) mm")]
#[then("the reflected center is (0.000, -129.560, -338.229) mm")]
#[when("the user measure the reference endpoints")]
#[then("each reports X 0.000 and Z -234.575 mm")]
#[then("their Y values are -174.642 and -103.626 mm")]
#[given("the user places a 67.133 mm driving diameter dimension on the source circle")]
#[given("the user places a 67.133 mm diameter dimension on the source circle")]
#[given("the user edits that dimension to 80 mm and accepts it")]
#[when("the user undoes the diameter edit without opening Measure")]
#[then("the dimension returns to 67.133 mm and both circles return to their smaller size")]
#[then("the 67.133 annotation and smaller circle pair return")]
#[when("the user redoes the edit")]
#[when("the user redo once")]
#[then("the dimension returns to 80 mm and both circles enlarge")]
#[then("the 80 annotation and larger circle pair return")]
#[given(
    "the user edits that dimension to 80 mm and measures the source and reflected circles in this session"
)]
#[given(
    "the user measures the mirror reference curve and then its lower and upper endpoints, clearing the measurement between selections"
)]
#[when("the user close Measure and undo once")]
#[then("the 80 annotation remains in the settled frame")]
#[when("the user undo again")]
#[given("a sketch with an ellipse and a separate mirror line")]
#[given("a sketch with asymmetric seed geometry and a separate mirror line")]
#[given("the user opens Mirror and selects the independent source segment")]
#[given("Mirror is open with only the independent source segment selected")]
#[given(
    "the user opens Mirror, selects the independent source segment and then the rectangle edge used as mirror line"
)]
#[given("the independent source segment and separate vertical mirror edge are selected")]
fn modify_l_o_step_9(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:9");
}

#[given("Apply is available but has not been clicked")]
#[given("the independent straight segment is selected as source")]
#[given(
    regex = r#"^the user mirrors the independent source segment across the rectangle edge and closes Mirror(?: in this session)?$"#
)]
#[given("the user have applied Mirror to the seed and closed the dialog")]
#[given("a segment reflected about the separate vertical edge")]
#[when("the user select the ellipse and mirror line, then click Apply")]
#[then("the mirrored geometry is reflected about the selected line and source geometry remains")]
#[then("the ellipse result remains")]
#[when("the user activate Mirror line and click a circle edge")]
#[then("Apply remains disabled and no error appears")]
#[when("the user select the separate vertical rectangle edge")]
#[then("Mirror closes without creating a reflected segment")]
#[when("the user reopen Mirror")]
#[then("source and reference selection are reset and Apply is unavailable")]
#[then("the reflected outlines disappear while the source remains")]
#[then("the reflected outlines return")]
#[then("a separate reflected segment is created and the source remains")]
#[then("Mirror remains open with reset selections and Apply unavailable")]
#[then("the applied reflected segment remains")]
#[when("the user measure the source and reflected midpoints")]
#[when("the user open Measure and select the reflected and source midpoints")]
#[then("their displayed global X and Y match and their separation is 82.656 mm for this fixture")]
#[then("the reflected midpoint is X 0.000, Y 13.005, Z 15.355 mm")]
#[then("the source midpoint is X 0.000, Y 13.005, Z -67.301 mm")]
#[then("Measure reports minimum distance 82.656 mm")]
#[when("the user choose that same segment as Mirror line")]
#[then("Apply is available and Self Symmetric remains disabled")]
#[then("Apply becomes enabled and Self Symmetric remains disabled")]
#[then("Mirror resets its selection without a visible error")]
#[then("no distinct new outline is visible")]
#[given("a diagonal line and a separate near-vertical line in the recorded fixture")]
#[when("the user open Mirror and click each source separately without modifier keys")]
#[when("choose a rounded rectangle vertical edge as Mirror line")]
#[then("two distinct blue reflected lines appear to the right of the reference")]
#[then("both original source lines remain")]
#[then("the dialog resets selections and disables Apply")]
#[then("Mirror resets selection and disables Apply")]
#[then("Mirror resets selection with Apply disabled")]
#[then("the reflected pair remains and Ready returns")]
#[when("the user undo once")]
fn modify_l_o_step_10(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:10");
}

#[then("both reflected lines disappear together while the sources remain")]
#[when("the user immediately redo")]
#[then("both reflected lines return")]
#[given("a three-point interpolation spline and crossing vertical reference exist")]
#[when("the user open Mirror and select the spline")]
#[then("Apply and Self Symmetric remain disabled")]
#[when("the user activate Mirror line and select the crossing vertical line")]
#[then("Apply and Self Symmetric become available")]
#[when("the user check Self Symmetric and click Apply")]
#[then("the diagonal is replaced visibly by an arch about the reference")]
#[then("the dialog closes and the arch remains")]
#[given(
    "the user selects the spline and crossing reference in Mirror, enables Self Symmetric, clicks Apply and closes Mirror in this session"
)]
#[given("a Self Symmetric arch has been applied and Mirror closed")]
#[then("the original diagonal spline is visible and Ready returns")]
#[then("the arch is visible again and Ready returns")]
#[given("the recorded sketch contains a separate lower circle and a vertical rectangle edge")]
#[when("the user open Mirror and select the circle")]
#[when("the user activate Mirror line and select the rectangle vertical edge")]
#[then("a separate circle appears opposite the reference")]
#[then("the source circle remains")]
#[when("the user click Done and undo then redo")]
#[then("the added circle disappears and returns")]
#[given("the user finishes the sketch and saves the working native document")]
#[given("the recorded reflected circle and source diameter edit have been saved")]
#[when("the user close and reopen the part in the same session")]
#[when("edit the saved sketch and inspect the source diameter dimension")]
#[then("its retained value is 80 mm")]
#[when("the user cancel parameter inspection and measure the reflected circle")]
#[then("it reports diameter 80.000 mm and center (0.000, -129.560, -338.229) mm")]
#[then("Measure closes and the reflected circle remains")]
#[given("Move reopens with Optimize for Single Selection checked")]
#[given("Copy and Precise Input are unchecked")]
#[when("the user selects the ellipse and clicks its center as base point")]
#[then("the status requests an endpoint for Move")]
#[when("the user presses Escape before accepting an endpoint")]
#[then("Move closes and the ellipse remains in its original position")]
#[given("Move has Copy and Precise Input off")]
#[when("the user enables Optimize for Single Selection and clicks the ellipse perimeter")]
#[then("Base Point activates without a separate button click")]
#[then("the status reads Select base point")]
fn modify_l_o_step_11(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:11");
}

#[when("the user presses Escape before choosing a base point")]
#[given("the precise toolbar is visible in Move Base Point mode")]
#[when("the user opens its right menu")]
#[then("Pin Mini-Toolbar Position, Auto Fade and closes are listed")]
#[then("the toolbar and triad disappear while Move remains open")]
#[then("Precise Input remains checked")]
#[then("Move closes without accepting placement")]
#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the user opens Move, enables Precise Input, disables Copy, and selects the ellipse")]
#[given(
    "the user moves the ellipse using Precise Input with X 10 mm and Y 0 mm, accepts the endpoint and closes Move in this session"
)]
#[given("the user opens Move, enables Precise Input, disables Copy, closes Move and reopens it")]
#[given(
    "the user opens Move, enables Copy, selects the ellipse and creates a displaced copy, then closes Move in this session"
)]
#[given("the user opens Move and disables Copy and Precise Input")]
#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, closes Move and reopens it"
)]
#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, and selects the ellipse"
)]
#[given("the ellipse is selected with optimization on and Copy and Precise Input off")]
#[when("the user chooses a canvas location as base point")]
#[when("the user chooses the same location again as endpoint")]
#[then("Move reports that the selected geometry could not be moved")]
#[then("the message refers to Constraint Settings for Sketch Edit Tools")]
#[when("the user expands options")]
#[then("both constraint policies show Prompt")]
#[then("the ellipse has no visible displacement")]
#[given("the user opens Move, enables Precise Input and selects the ellipse")]
#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects Distance and X axis angle, closes Move and reopens it"
)]
#[given("Move reopens with Precise Input and single-selection optimization on and Copy off")]
#[when("the user selects the ellipse")]
#[then("Distance and X axis angle mode is retained")]
#[when("the user clicks its center as base point")]
#[when("the user focuses Distance, selects its text and types 2 then 0")]
#[when("the user presses Tab to Angle, types 0 and presses Enter")]
#[then("the ellipse remains at the lower preview position")]
#[then("Move closes")]
#[then("the ellipse returns to its original position")]
#[given(
    "the user opens Move, enables Precise Input and selects the ellipse to show the Base Point toolbar"
)]
#[given(
    "the user opens Move, disables Copy, enables Precise Input and single-selection optimization, selects the ellipse and chooses X coordinate and X axis angle"
)]
#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects X coordinate and X axis angle, closes Move and reopens it"
)]
#[given(
    "the user opens Move, enables Precise Input, selects the ellipse, and unchecks Pin Mini-Toolbar Position"
)]
#[given(
    "the user opens Move, enables Precise Input, selects the ellipse, checks Pin Mini-Toolbar Position, and unchecks Auto Fade"
)]
#[given("the mini-toolbar is visible with Pin checked and Auto Fade unchecked")]
fn modify_l_o_step_12(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:12");
}

#[when("Auto Fade is enabled and the pointer remains away")]
#[then("the mode selector and lower toolbar row disappear while numeric fields remain")]
#[when("the pointer hovers over the Y input")]
#[then("the full toolbar reappears")]
#[then("reopened Settings shows Auto Fade checked")]
#[when("Auto Fade is disabled and Settings is reopened")]
#[then("Auto Fade is unchecked")]
#[given("the user opens Move and disables Copy, Precise Input and Optimize for Single Selection")]
#[given("Copy and Precise Input are off and optimization is off")]
#[when("the upper line and lower hourglass edge are selected by separate ordinary clicks")]
#[then("both are highlighted and selects remains active")]
#[when("Base Point and the canvas base and endpoint are supplied")]
#[then("both selected lines move up while connected hourglass diagonals deform")]
#[then("the displaced pair and deformed hourglass return")]
#[given(
    "the user opens Move with Copy, Precise Input and optimization off, selects the upper line and lower hourglass edge, moves them together upward, and clicks Done in this session"
)]
#[given("the two-source Move has been accepted and Done clicked")]
#[when("Undo is pressed once")]
#[then("both selected lines and the hourglass return to their original positions")]
#[then("the original fixture is restored")]
#[given(
    "the user opens Move, enables Precise Input, selects the upper line, chooses its base point and selects X and Y endpoint entry"
)]
#[given("the upper line is selected with precise X and Y endpoint entry active")]
#[when("q is typed into X and Return is pressed")]
#[then("the red invalid input remains at endpoint selection without an accepted placement")]
#[when("separate keys replace X with -5 and Y with 0")]
#[then("Move returns to geometry selection with the displaced line")]
#[then("the upper line returns to its original position")]
#[given("Move has Copy off and Precise Input and Optimize for Single Selection on")]
#[given("the ellipse is selected with X coordinate and X axis angle mode")]
#[when("its recorded center is chosen as the base point")]
#[when("the ellipse center is chosen as the base point")]
#[when("individual keys enter X=10 and Angle=45")]
#[when("individual keys replace Y with 5 and Angle with 45")]
#[when("Return is pressed")]
#[then("Move returns to geometry selection without an error or question")]
#[then("one ellipse remains at the up-left position")]
#[when("Done and undoes are used")]
#[then("the ellipse returns to its original visible position")]
#[then("the original visible ellipse position is restored")]
#[given("reopening Move retains the previously selected mixed X/angle mode")]
#[when("Y coordinate and X axis angle is selected")]
fn modify_l_o_step_13(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:13");
}

#[given("the precise-input mini-toolbar is visible at Move Base Point stage")]
#[given("Pin Mini-Toolbar Position is unchecked")]
#[when("Pin Mini-Toolbar Position is clicked and Settings is reopened")]
#[when("Pin is later clicked again and Settings is reopened")]
#[then("Pin Mini-Toolbar Position is checked")]
#[then("Pin Mini-Toolbar Position is unchecked")]
#[given(
    "a copy of `fixtures/cad/sketch-move/coupled-lines-25-tolerance.opd` is open with Sketch1 being edited in FRONT view"
)]
#[given(
    "the user opens Move, disables Copy and Precise Input, and enables Optimize for Single Selection"
)]
#[given("the recorded fixture has two horizontal lines and their 25 +/-1 separation annotation")]
#[given("Copy and Precise Input are off and Optimize for Single Selection is on")]
#[when("both constraint policies are Never")]
#[when("the upper line is moved from the base point to the endpoint")]
#[then("Move returns to geometry selection without an error or relaxation question")]
#[then("both horizontal lines visibly shift screen-up while the separation annotation remains")]
#[then("the two lines return to their recorded original screen positions")]
#[given(
    "a writable copy of `fixtures/cad/sketch-move/horizontal-fixed-spline-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("both Move constraint policies are Never and precise input is off")]
#[given("the user sets both Move constraint policies to Never and turns precise input off")]
#[when(
    "the user selects the reconstructed spline at screen (640, 479) and chooses screen (605, 502) as the base"
)]
#[when("the user supplies screen (605, 650) as the endpoint")]
#[then("the Move constraint-settings failure is displayed")]
#[then("the original white outline remains")]
#[given(
    "the user selects screen (640, 479), chooses screen (605, 502) as the base, and supplies screen (605, 650) as the endpoint"
)]
#[given(
    "the user cancels the resulting constraint-settings failure and returns to geometry selection"
)]
#[when("only Break Geometric Constraints is changed to Always")]
#[when("the user repeats the same selection, base and endpoint screen clicks")]
#[then("a displaced purple point appears while the broad curve remains in its original location")]
#[then("the displaced point disappears and the white outline is restored")]
#[given("an editable sketch with eligible geometry")]
#[given("the ellipse is selected in Move with Copy off and Precise Input on")]
#[given("the selected ellipse is at the precise Base Point stage")]
#[when("the user opens the coordinate-mode dropdown")]
#[then("four coordinate and angle combinations are listed")]
#[when("the user choose Distance and X axis angle")]
#[when("the user chooses Distance and X axis angle")]
#[then("the toolbar exposes Distance in mm and Angle in degrees")]
#[given("the selected ellipse is in precise Base Point mode")]
#[when("the user open the left toolbar dropdown")]
#[when("the user opens the left toolbar dropdown")]
#[then("Relative and Absolute choices are visible")]
fn modify_l_o_step_14(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:14");
}

#[when("the user choose Absolute")]
#[when("the user chooses Absolute")]
#[then("the visible triad is at the sketch axes intersection")]
#[then("the triad remains at the axes intersection")]
#[then("the selected ellipse retains its recorded position")]
#[when("the user reopen the dropdown and choose Relative")]
#[when("the user reopens the dropdown and chooses Relative")]
#[then("the toolbar icon changes")]
#[when("the user choose Base Point and click its center")]
#[when("the user chooses Base Point and clicks its center")]
#[then("the coordinate toolbar appears and the status requests an endpoint")]
#[when("the user type 1 then 0 into X and Tab to Y")]
#[when("the user types 1 then 0 into X and presses Tab to Y")]
#[when("the user type 0 and press Enter")]
#[when("the user types 0 and presses Enter")]
#[then("Move returns to geometry selection without an error dialog")]
#[then("the ellipse appears above its original position")]
#[then("Move closes and the displaced ellipse remains")]
#[given("Move Copy is checked and the original ellipse is selected")]
#[when("the user enable Copy and select the original ellipse")]
#[when("the user enables Copy and selects the original ellipse")]
#[given("Move has reopened with Precise Input checked and Copy unchecked")]
#[when("the user choose its center as Base Point and click the displaced endpoint")]
#[when("the user chooses its center as Base Point and clicks the displaced endpoint")]
#[then("Move returns to geometry selection")]
#[then("a displaced ellipse and the original ellipse are both visible")]
#[then("both ellipse outlines remain")]
#[when("the base and displaced endpoint are clicked")]
#[then("a second ellipse appears while the original remains")]
#[then("both outlines remain visible")]
#[when("Done is clicked")]
#[given("Move Copy has created the displaced ellipse and Move is closed")]
#[then("only the original ellipse remains in the pair")]
#[then("the trial copy is removed again")]
#[then("the displaced ellipse returns")]
#[given("the precise ellipse Move has been accepted and Move closed")]
#[when("the user undoes")]
#[when("the user redoes")]
#[then("the ellipse returns to its original screen position")]
#[then("the original fixture position is restored again")]
fn modify_l_o_step_15(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:15");
}

#[then("the ellipse returns to its displaced screen position")]
#[given(
    "a writable copy of `fixtures/cad/sketch-move/dimensioned-rectangle-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "the user zooms and frames the rectangle so its two target markers are approximately 40 and then 20 screen pixels to the left of the starting endpoint"
)]
#[given(
    "the rectangle has a 30 mm driving width, a fixed opposite edge and a circle linked to the moving edge"
)]
#[given("a separate fixed point marks (0, -174.642, -202.352) mm")]
#[given("a fixed point marks the target (0, -174.642, -202.352) mm")]
#[given("fixed points mark the two measured targets at Z -202.352 mm and -186.644 mm")]
#[given("separate fixed points mark (0, -174.642, -202.352) mm and (0, -174.642, -186.644) mm")]
#[given("Move has Copy off, Precise Input off and optimization on")]
#[given("the user opens Move with Copy and Precise Input off and optimization on")]
#[when("the user opens Move with Copy and Precise Input off and optimization on")]
#[given("dimensional relaxation is Always and geometric breaking is Never")]
#[when("the user sets dimensional relaxation to Always and geometric breaking to Never")]
#[given("the user sets dimensional relaxation to If No Equation and geometric breaking to Never")]
#[when("the user selects the rectangle left edge and its lower endpoint as base")]
#[when("the user selects the rectangle edge at Z -234.575 mm and its lower endpoint as the base")]
#[when("the user clicks the endpoint 40 pixels left")]
#[when("the user clicks the marked target")]
#[then("Move returns to geometry selection without a question or error")]
#[then("the placement accepts without a question or error")]
#[then("Move returns to geometry selection without another warning")]
#[then("the rectangle widens with linked geometry shifting")]
#[then("the rectangle widens and the linked circle shifts")]
#[then("the same visible coupled deformation appears")]
#[when("the user clicks Done and measures the moved lower endpoint")]
#[when("the user opens Measure and selects the final lower-left rectangle endpoint")]
#[when("the user measures the moved lower endpoint")]
#[then("its position is (0.000, -174.642, -202.352) mm")]
#[then("its position is (0.000, -174.642, -186.644) mm")]
#[then("its position remains (0.000, -174.642, -186.644) mm")]
#[when("the user closes Measure and undoes")]
#[when("the user closes Measure and undoes the move")]
#[then("the earlier rectangle width and linked geometry return")]
#[then("the original rectangle and linked circle positions return")]
#[given(
    "the user performs the 40-pixel-left Move trial with dimensional relaxation Always and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge at Z -234.575 mm to the marked target with dimensional relaxation Always and geometric breaking Never"
)]
#[given("the user finishes Move and undoes that trial in this session")]
#[given("the user finishes Move and undoes that trial")]
#[when("the user reopens and expands Move")]
#[when("the user selects If No Equation for dimensional relaxation")]
fn modify_l_o_step_16(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "modify_l_o:16");
}
