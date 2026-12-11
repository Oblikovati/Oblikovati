// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`spline_s_3`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("both displayed centers are (0, 5.079, 9.113) mm")]
#[then("both displayed centers are (0,5.079,9.113) mm")]
#[then("Maximum Distance is 5.831 mm")]
#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm"
)]
#[when("the user opens the slot width dimension and types 3")]
#[when("the user presses Escape and reopens the width dimension")]
#[then("Edit Dimension shows retained 2 mm")]
#[given("its width dimension is open with retained 2 mm")]
#[then("the curved band and caps visibly widen")]
#[then("Ready reports 51 dimensions needed")]
#[then("width 3 and radius 4 and sweep 90 annotations remain")]
#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm, then changed its width to 3 mm"
)]
#[given("the earlier displayed common center was (0, 5.079, 9.113) mm and sweep was 90.00 degrees")]
#[then("Center Distance is 0.000 mm and Minimum Distance is 3.000 mm")]
#[then("both retain the earlier displayed common center and sweep 90.00 degrees")]
#[then("Maximum Distance is 6.042 mm")]
#[given(
    "the user creates a Center Point Arc Slot using radius 4 mm, start direction 0 degrees, sweep 90 degrees and width 2 mm"
)]
#[given(
    "the user exits the command, edits the width dimension to 3 mm and accepts it in this session"
)]
#[when("the user opens its sweep dimension")]
#[when("type 1, 2, and 0 separately and press Enter")]
#[then("the editor closes and the annotation reads 120.00")]
#[then("the curved band extends")]
#[then("the status is Ready with 51 dimensions needed")]
#[given(
    "the user has created a center-point arc slot at sketch coordinates (5.079, 9.113) mm with radius 4 mm, sweep 90 degrees and width 2 mm, changed its width to 3 mm and its sweep to 120 degrees"
)]
#[then("both displayed angles are 120.00 degrees")]
#[then("their lengths are 11.519 mm and 5.236 mm")]
#[then("Maximum Distance is 7.089 mm")]
#[given(
    "the user edits width to 3 mm, then edits sweep from 90 to 120 degrees and accepts the edit in this session"
)]
#[then("the 90.00 annotation and shorter band return")]
#[then("the 120.00 annotation and longer band return")]
#[when(
    "the user chooses Center Point Arc Slot and select its center, start point, end direction and width point"
)]
#[then("the arc slot and construction center arc remain after Escape")]
#[given("Center Point Arc Slot is active")]
#[when("the user selects the center at (10, 10) mm")]
#[then("the prompt requests the start point of the center arc")]
#[then("Ready returns without a new slot or construction center arc")]
#[then("the baseline dimensions-needed count is retained")]
#[when("the user selects center (10, 10) mm and start (20, 10) mm")]
#[then("the prompt requests the end point of the center arc")]
#[then("no pending slot or center arc is retained")]
fn spline_s_step_17(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:17");
}

#[then("Ready returns with the baseline dimensions-needed count")]
#[when("the user selects center (1530,350), start (1600,350), and end direction (10, 20) mm")]
#[then("the prompt requests a point on the slot and previews curved boundaries")]
#[when("the user presses Escape before accepting the width")]
#[then("the pending slot and center arc disappear")]
#[when("the user types 3 at Select point on slot and press Enter")]
#[then("a closed curved slot with a 3 width annotation appears")]
#[then("the command requests the center of another center arc")]
#[when("the user presses Escape then Ctrl+Z")]
#[then("the new slot and annotation disappear and the baseline state returns")]
#[then("the same slot and annotation reappear")]
#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 3 mm"
)]
#[when("the user opens Measure and select either semicircular cap curve")]
#[then("radius is 1.500 mm and diameter is 3.000 mm")]
#[then("length is 4.712 mm and angle is 180.00 degrees at displayed precision")]
#[then("the measured diameter matches the entered width")]
#[when("the user closes Measure")]
#[then("the slot remains unchanged in the sketch")]
#[given("the user starts Center Point Arc Slot and selects the center of the center arc")]
#[when("the user types radius 0 and press Return")]
#[then("the radius expression remains red")]
#[then("Select start point of center arc remains active")]
#[then("no profile has been committed")]
#[then("no modal error is shown")]
#[given("the 1700 by 1012 pixel application window has empty sketch canvas at (1100, 300)")]
#[given(
    "the user starts Center Point Arc Slot, clicks the center at (1100, 300) and enters zero radius"
)]
#[given(
    "the pointer remains at that center while the user enters the following values with the keyboard"
)]
#[given("radius zero is rejected after selecting the center")]
#[when("the user presses Ctrl+A, replace it with 4 and press Tab")]
#[then("the radius is locked at 4.000 mm and the start-direction field is focused")]
#[when("the user types start direction 0 and press Return")]
#[then("Select end point of center arc is active with angular input")]
#[when("the user types 90 with separate keys and press Return")]
#[then("its pointer-derived width preview displays 8.000 mm")]
#[then("no completed profile has yet been accepted")]
#[given(
    "the user starts Center Point Arc Slot at sketch coordinates (5.079, 9.113) mm and enters radius 4 mm, start direction 0 and end angle 90 degrees"
)]
#[given("the command has reached width selection")]
#[then("the red width remains and Select point on slot stays active")]
#[then("the curved profile appears with numeric annotations")]
#[then("Select center of center arc returns")]
fn spline_s_step_18(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:18");
}

#[then("the profile remains and Ready reports 51 dimensions needed")]
#[given("the sketch contains a fully constrained straight-slot contour")]
#[when("the user chooses Center Point Arc Slot")]
#[when("the user clicks center (10, 10) mm, start (20, 10) mm, and end direction (10, 20) mm")]
#[when("the user types 2 then 0 and press Return at the width prompt")]
#[then("an enlarged contour is committed without an error dialog")]
#[then("the prompt returns to Select center of center arc")]
#[then("the contour remains and the status reports 5 dimensions needed")]
#[when("the user measures its cap, construction center arc and outer side curve")]
#[then("the cap radius is 10 mm and diameter is 20 mm with 180 degree sweep")]
#[then("the center arc radius is 10 mm with 90 degree sweep")]
#[then("the outer side radius is 20 mm with 90 degree sweep")]
#[then("the selected center and outer arcs have Center Distance 0 mm")]
#[given(
    "the user created an arc slot with center (10, 10) mm, start (20, 10) mm, end direction (10, 20) mm and width 20 mm"
)]
#[given("the user measured the resulting contour and closed Measure")]
#[then("the wide contour disappears and the earlier straight slot remains")]
#[then("the wide contour returns and the status reports 5 dimensions needed")]
#[given("Sketch1 is empty")]
#[when("the user chooses Center to Center Slot and click the origin")]
#[when("the user enters length 10, press Tab, enter angle 0, and press Return")]
#[when("the user enters width 4 and press Return, then Escape")]
#[then("the committed profile is visible and the status reads Fully Constrained")]
#[then("the slot is vertical in the recorded Right view")]
#[when("the user measures both cap curves away from their midpoint snaps")]
#[then("both curves report radius 2 mm, diameter 4 mm, length 6.283 mm, and angle 180 degrees")]
#[then("their centers are (0, 0, 0) mm and (0, 10, 0) mm")]
#[then("Center Distance and Minimum Distance are 10 mm and Maximum Distance is 14 mm")]
#[given(
    "the user creates a Center to Center Slot at the origin with center spacing 10 mm, angle 0 degrees and width 4 mm"
)]
#[given("the user exits the command and opens Measure on the isolated slot")]
#[when("the user clicks the lower cap at its middle point")]
#[then("Selection 1 is Middle Point with position (0, -2, 0) mm")]
#[when("the user clicks empty canvas and then select the cap away from its middle point")]
#[then("Selection 1 is Curve and its radius and diameter are displayed")]
#[when("the user enters 0 and press Return")]
#[then("the zero expression appears red and Select end center point remains active")]
#[then("no completed slot or modal warning appears")]
#[then("the pointer preview returns while end-center selection remains active")]
#[given(
    "the user starts Center to Center Slot, selects a start center and clicks the same requested screen position again"
)]
#[given("the repeated-screen-position click has advanced to Select point on slot")]
#[then("the width expression remains red and Select point on slot remains active")]
fn spline_s_step_19(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:19");
}

#[then("the numeric entry clears while the width stage remains active")]
#[then("Ready returns with 34 dimensions needed and no new visible slot")]
#[when("the user selects Center to Center Slot and supply two centers and a width point")]
#[then(
    "a closed-looking slot with straight sides, rounded caps and construction centerline remains"
)]
#[then("tangent and parallel glyphs are visible at commitment")]
#[given("the user starts Center to Center Slot and selects two distinct centers")]
#[when("the user accepts the width")]
#[then("the command returns to Select start center point")]
#[then("the accepted profile remains and Ready is shown")]
#[when("the user starts Center to Center Slot and select its start center")]
#[then("the prompt changes to Select end center point")]
#[then("Ready returns without a retained slot or centerline")]
#[then("the solver readout remains 186 dimensions needed")]
#[given("the user starts Center to Center Slot and selects its start center")]
#[given("the user starts Center to Center Slot and selects a start center")]
#[when("the user selects a distinct end center")]
#[then("the prompt changes to Select point on slot with one size field")]
#[then("the partial profile and centerline are discarded")]
#[then("the baseline solver readout returns")]
#[given("the user starts Center to Center Slot")]
#[when("the user selects the start and end centers")]
#[when("the user presses 3 and Enter in the point-on-slot field separately")]
#[then("the slot and construction centerline are committed")]
#[when("the user presses Escape and Ctrl+Z")]
#[then("the new slot disappears and the readout returns from 190 to 186")]
#[then("the slot and centerline return with readout 190")]
#[given(
    "the user creates a Center to Center Slot with width 3 mm and exits the command in this session"
)]
#[given("the user undoes and redoes the creation")]
#[when("the user opens Measure and select the cap as a Curve away from point snaps")]
#[then("its Radius is 1.500 mm and Diameter is 3.000 mm")]
#[then("its arc Length is 4.712 mm and Angle is 180.00 degrees")]
#[then("Measure closes and the slot remains")]
#[given(
    "the user creates an oblique Center to Center Slot using numeric width 3 mm and exits the command"
)]
#[given("the oblique slot has numeric width 3")]
#[when("the user activates Dimension and click its width annotation")]
#[then("Edit Dimension d18 displays 3 mm")]
#[then("d18 still displays 3 mm")]
#[when("the user enters 4 and press Escape")]
#[when("the user reopens the same annotation")]
#[given("the user opens the width annotation editor")]
fn spline_s_step_20(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:20");
}

#[when("the user enters 4 and press Return")]
#[then("the editor closes and the slot visibly widens with annotation 4")]
#[then("the centerline also moves on screen")]
#[then("Ready reports 38 dimensions needed and the wider slot remains")]
#[given(
    "the reconstructed oblique slot has fixed cap centers and a 3 mm width dimension named d18"
)]
#[given("the user edits the width annotation d18 to 4 mm and accepts it in this session")]
#[given("the user edits the width annotation from 3 mm to 4 mm and accepts it in this session")]
#[given("the reconstructed slot outline is visible")]
#[when("the user opens Measure and select both cap Curves")]
#[when("the user opens Measure and selects both cap Curves")]
#[then("both report radius 2.000 mm, diameter 4.000 mm and arc length 6.283 mm")]
#[then("both sweeps are 180.00 degrees")]
#[then("their center distance is 8.847 mm and maximum distance is 12.847 mm")]
#[then("their displayed centers are (0.000, -1.248, 9.383) and (0.000, -3.723, 0.889) mm")]
#[given("the user opens and closes Measure and presses Escape")]
#[then("the narrower profile and width annotation 3 return")]
#[then("the wider profile and width annotation 4 return")]
#[then("the readout remains 38 dimensions needed")]
#[given(
    "the user creates an Overall Slot with length 6 mm, direction 90 degrees and width 3 mm and exits the command"
)]
#[given("the slot has a driving width dimension of 3 mm")]
#[when("the user opens the width dimension, enter 4 and press Escape")]
#[when("the user reopens the width annotation")]
#[then("the width editor still displays 3 mm")]
#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 3 mm")]
#[given("the user opens the width editor displaying 3 mm")]
#[when("the user enters 4 and press Return then Escape")]
#[then("the wider slot remains with overall length annotation 6")]
#[then(
    "the leftmost and rightmost outline positions appear unchanged while the straight portions shorten"
)]
#[then("both have radius 2.000 mm and diameter 4.000 mm with sweep 180.00 degrees")]
#[then("center distance is 2.000 mm and maximum distance is 6.000 mm")]
#[then("the displayed cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm")]
#[then("the Measure panel disappears")]
#[given("the user edits the width dimension from 3 mm to 4 mm and accepts it in this session")]
#[then("overall length annotation 6 remains")]
#[then("length 6 and direction 90.00 annotations remain")]
#[given("the reconstructed slot has a fixed outer endpoint, overall length 6 mm and width 4 mm")]
#[given(
    "the earlier measured cap centers are (0.000, 7.079, 24.342) and (0.000, 7.079, 22.342) mm"
)]
#[when("the user opens the overall-length dimension, enter 8 and press Return then Escape")]
#[then("the profile lengthens with overall-length annotation 8 and width annotation 4")]
#[when("the user measures both cap Curves")]
fn spline_s_step_21(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:21");
}

#[then("both cap diameters remain 4.000 mm with sweeps 180.00 degrees")]
#[then("center distance is 4.000 mm and maximum extent is 8.000 mm")]
#[then("the displayed cap centers are (0.000, 7.079, 26.342) and (0.000, 7.079, 22.342) mm")]
#[then("the right cap center remains unchanged while the left center Z increases by 2.000 mm")]
#[given(
    "the user edits the width dimension from 3 mm to 4 mm and the overall length from 6 mm to 8 mm in this session"
)]
#[then("the shorter profile and length annotation 6 return")]
#[then("the longer profile and length annotation 8 return")]
#[then("width 4 and direction 90.00 remain visible")]
#[given("the user creates an Overall Slot with width 4 mm and exits the command in this session")]
#[when("the user opens Measure and select the left cap as a Curve")]
#[then("its Radius is 2.000 mm and Diameter is 4.000 mm")]
#[then("its arc Length is 6.283 mm and Angle is 180.00 degrees")]
#[given(
    "the user creates an Overall Slot with length 10 mm, angle 0 degrees and width 4 mm and exits the command"
)]
#[then("each cap has radius 2.000 mm and diameter 4.000 mm")]
#[then("each cap has length 6.283 mm and angle 180.00 degrees")]
#[then("Center Distance is 6.000 mm and Maximum Distance is 10.000 mm")]
#[then("Minimum Distance is 6.000 mm")]
#[given(
    "the user starts Overall Slot, selects a start point and enters length 10 mm and angle 0 degrees"
)]
#[when("the user enters width 20 and press Return")]
#[then("Create Slot by Overall Length reports the corner points were coincident")]
#[then("no slot profile is retained")]
#[when("the user clicks Cancel in the failure window")]
#[then("the failure closes and the command requests a new start point")]
#[given(
    "the user starts Overall Slot, selects a start point, enters length 10 mm, angle 0 degrees and width 20 mm"
)]
#[given("the user cancels the resulting failure dialog and Select start point is active")]
#[when("the user selects a new start point")]
#[when("the user enters length 10 and angle 0 using separate key presses")]
#[when("the user enters width 4 and press Return")]
#[then("a rounded slot and construction centerline appear with annotations 10 and 4")]
#[then("the command requests a new start point")]
#[then("the command returns to Select start point")]
#[then("the prompt returns to Select start point")]
#[then("the slot remains and Ready returns")]
#[when("the user selects Overall Slot and supply two endpoints and a width point")]
#[then("a rounded slot outline and construction centerline appear with constraint glyphs")]
#[given(
    "the user starts Overall Slot, selects a start point and enters length 6 mm and direction 90 degrees"
)]
#[when("the user accepts the recovered width 3")]
#[then("the accepted profile remains with annotations 6, 3 and 90.00")]
#[then("the profile remains with annotations 6, 3 and 90.00")]
#[given("the sketch is Ready")]
fn spline_s_step_22(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:22");
}

#[when("the user starts Overall Slot and select a start point")]
#[then("the prompt changes to Select end point with length and angle fields")]
#[then("Ready returns without a retained slot or construction centerline")]
#[then("the partial profile is discarded and Ready returns")]
#[given("the user starts Overall Slot and selects a start point")]
#[when("the user selects a distinct end point")]
#[when("the user chooses a distinct end point")]
#[when("the user clicks the same requested screen position as the end point")]
#[then("Select end point remains with zero length and no error dialog")]
#[when("the user presses 4 and Enter in the point-on-slot field separately")]
#[then("the slot and construction centerline are committed with annotation 4")]
#[given(
    "the user starts Overall Slot, selects a start point, repeats the same point as its end, then selects a distinct end and enters width 4 mm in this session"
)]
#[then("the new slot and annotation disappear")]
#[then("the slot, construction centerline, and annotation return")]
#[given("the slot preview is horizontal in the recorded Right view")]
#[when("the user enters width 0 and press Return")]
#[then("the expression remains red and Select point on slot remains active")]
#[then("no completed slot or failure dialog appears")]
#[when("the user presses Ctrl+A, enter 3 and press Return")]
#[then("the rounded profile and centerline appear and Select start point returns")]
#[given("the line and adjoining spline are present")]
#[given("their initial visible directions differ at the shared junction")]
#[when("Smooth selects the line then spline interiors")]
#[then("the spline visibly reshapes and a junction relation glyph appears")]
#[then("the spline visibly reshapes and a junction glyph appears")]
#[then("the line stays visibly in place and first-curve selection resumes")]
#[when("the user press Escape and undo the relation")]
#[then("the original spline form returns and its relation glyph disappears")]
#[then("the earlier spline shape returns")]
#[then("the reshaped spline and glyph return")]
#[then("the accepted spline shape and glyph return")]
#[given("the user applies Smooth to the line followed by the spline in this session")]
#[given("the accepted line-spline Smooth result is retained")]
#[when("Display Curvature is chosen from the spline menu")]
#[then("a green curvature diagram appears alongside the spline")]
#[when("its menu is reopened")]
#[when("Setup Curvature Display opens")]
#[then("Curvature Settings shows two graphical sliders near Minimum")]
#[then("no numeric slider readouts are visible and OK and Apply appear disabled")]
#[when("Cancel is used")]
fn spline_s_step_23(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:23");
}

#[then("the window closes and the curvature diagram remains displayed")]
#[then("the spline is selected blue")]
#[given("the separate arc and interpolation spline meet at a shared junction")]
#[when("Smooth selects the arc")]
#[then("the arc is highlighted blue and the command requests the second curve")]
#[when("the adjacent spline is selected")]
#[then("the arc remains visibly in place")]
#[given("the sketch contains two independent straight lines")]
#[when("the user inspect the idle tooltip for the icon at the Smooth control")]
#[then("its label is \"Smooth (G2)\"")]
#[when("the user invoke that icon and select the lower straight line")]
#[when("the user press Escape before selecting a second curve")]
#[then("the sketch returns to Ready without visible geometry movement")]
#[given("two adjacent three-point interpolation splines exist")]
#[given("their junction has visibly different initial curve directions")]
#[when("the user invoke the identified Smooth icon in the current ribbon layout")]
#[when("the user select the first spline near the junction then the adjacent spline")]
#[then("the first spline reshapes and the command requests the first curve again")]
#[then("the original first-spline shape returns")]
#[then("the reshaped result returns")]
#[given("the user applies Smooth to the first spline followed by the second in this session")]
#[given("the user applies Smooth to spline A followed by spline B in this session")]
#[given("the spline pair retains its accepted Smooth relation")]
#[given("the pair retains its accepted Smooth glyph")]
#[when("the user invoke Smooth and select the same first and second spline")]
#[then("Create Constraint reports \"Failed to create constraint\"")]
#[then("Cancel is available and no Prompts control is visible")]
#[then("Smooth requests the first curve again")]
#[when("Escape is used")]
#[then("the sketch returns to Ready with the previous reshaped geometry")]
#[given("adjacent interpolation splines A and B exist")]
#[when("the user hover over the Smooth control")]
#[then("it identifies Smooth (G2) with its curvature-continuity description")]
#[when("the user invoke Smooth and select A then B")]
#[when("Smooth selects A then B")]
#[then("B visibly reshapes and a junction-adjacent relation glyph appears")]
#[then("A's general arch and the shared junction remain visibly in place")]
#[then("the command requests the first curve again")]
#[then("Ready retains the visible result")]
#[when("that glyph is right-clicked and the menu opens")]
fn spline_s_step_24(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:24");
}
