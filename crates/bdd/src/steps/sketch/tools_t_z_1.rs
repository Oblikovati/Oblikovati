// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`tools_t_z_1`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/tangent/measured-circles-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the user applies Tangent to the smaller then larger circle and exits the command")]
#[when("the user selects both circles in Measure")]
#[then("their diameters are 4.095 mm and 4.413 mm")]
#[then("their diameters remain 4.095 mm and 4.413 mm")]
#[then("both states retain diameters 4.095 mm and 4.413 mm")]
#[then("Center Distance is 4.254 mm and Minimum Distance is 0.000 mm")]
#[then("the center distance is 4.254 mm and minimum distance is 0.000 mm")]
#[then("Maximum Distance is 8.508 mm")]
#[then("the maximum distance is 8.508 mm")]
#[then("the smaller center is (0.000, -36.678, -14.513) mm")]
#[given(
    "a writable copy of `fixtures/cad/tangent/unequal-circles.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the unequal circles have diameters 4.095 mm and 4.413 mm")]
#[given("their measured baseline center distance is 15.198 mm")]
#[when("the user invokes Tangent and select only the small circle")]
#[then("the prompt requests the second curve")]
#[then("both circles retain their separated geometry")]
#[when("the user invokes Tangent again and select the small circle then the large circle")]
#[when("the user invokes Tangent and select the small circle then the large circle")]
#[then("a tangent glyph appears and the prompt requests the first curve")]
#[when("the user presses Escape and measure both circles")]
#[then("the center distance is 4.254 mm at displayed precision")]
#[then("the minimum distance is 0.000 mm")]
#[given(
    "the user applies Tangent to the smaller circle followed by the larger circle in this session"
)]
#[given("the user applies Tangent to the smaller circle followed by the larger circle")]
#[when("the user exits the command and press Ctrl+Z")]
#[when("the user measures the two circles")]
#[when("the user measures the two circles again")]
#[then("the center distance is 15.198 mm and minimum distance is 10.944 mm")]
#[then("the maximum distance is 19.452 mm")]
#[when("the user closes Measure and press Ctrl+Y")]
#[given("the unequal circles already have a Tangent constraint")]
#[then("Create Constraint reports \"Sketch constraint already exists.\"")]
#[then("the sketch returns to Ready with the previous contact retained")]
#[given(
    "a writable copy of `fixtures/cad/tangent/internal-circles-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "the free small circle is wholly inside an outer circle whose center and radius are constrained"
)]
#[given("the circles have radii 0.582 mm and 3.600 mm respectively")]
#[when("the user invokes Tangent and select the small circle then outer circle")]
#[then("the small circle moves toward the outer boundary while remaining inside")]
#[then("the fixed outer circle stays visibly in place")]
fn tools_t_z_step_1(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:1");
}

#[then("a Tangent glyph appears and the command requests its first curve again")]
#[when("the user exits and measure both distinct circle edges")]
#[then("the radii are 0.582 mm and 3.600 mm")]
#[then("Center Distance is 3.018 mm and Minimum Distance is 0.000 mm")]
#[then("Maximum Distance is 7.200 mm")]
#[then("the displayed centers are (0.000, 17.762, 15.518) and (0.000, 16.749, 18.360) mm")]
#[then("the radius difference matches center distance at displayed precision")]
#[given(
    "the independent oblique line is fixed and the rotated ellipse has no Perpendicular relation"
)]
#[when("the user invokes Tangent and select the fixed lower line then ellipse boundary")]
#[then("the ellipse moves and a Tangent glyph appears near the visible contact")]
#[then("the fixed line stays visibly in place")]
#[then("the preceding and accepted ellipse placements return in turn")]
#[given("the user applies Tangent to the fixed line followed by the ellipse in this session")]
#[given("the accepted line-ellipse Tangent relation has an isolated contact glyph")]
#[when("the user rights-click its contact glyph")]
#[then("the line and ellipse highlight blue and the contact glyph highlights red")]
#[when("the user chooses Delete")]
#[then("the glyph disappears without visible geometry movement")]
#[then("the fixed-line lock remains visible")]
#[when("the user undoes and redo removal")]
#[then("the glyph returns and disappears in turn")]
#[given(
    "a writable copy of `fixtures/cad/tangent/midpoint-line-oblique.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "the line has a fixed midpoint and driving 10 mm length, and the circle center and radius are constrained"
)]
#[when("the user invokes Tangent and select the line then circle")]
#[then("the line moves and a Tangent glyph appears")]
#[then("the command requests its first curve again")]
#[then("Tangent requests its first curve again")]
#[then("Tangent requests the first curve again")]
#[then("the finite segment does not visibly meet the circle")]
#[when("the user presses Escape and undo the relation")]
#[then("the earlier line position returns")]
#[then("the constrained line position returns")]
#[given(
    "a writable copy of `fixtures/cad/tangent/grounded-circle-incompatible.opd` is open with Sketch1 being edited"
)]
#[given(
    "the lower line endpoints and circle center are fixed and the circle radius is driven at 3.6 mm"
)]
#[given("the line and circle are in incompatible positions")]
#[when("the user displays constraints for the circle")]
#[then("a lock glyph is visible on the circle")]
#[then("both selected objects are highlighted blue")]
#[then("Ready returns with both fixed objects in their preceding placement")]
#[given(
    "a writable copy of `fixtures/cad/tangent/concentric-arc-line-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn tools_t_z_step_2(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:2");
}

#[given(
    "the upper arc retains Concentric to the outer circle whose center and radius are constrained"
)]
#[given("the lower line is fixed at both endpoints")]
#[when("the user invokes Tangent and select that arc then the fixed lower line")]
#[then("the arc expands around its visible center and Tangent glyphs appear")]
#[then("the line stays in place and the command requests its first curve again")]
#[then("the displayed finite arc and line do not visibly meet")]
#[when("the user presses Escape then undo and redo")]
#[then("the smaller and accepted larger arc states return in turn")]
#[given("the YZ sketch is viewed normal to its plane")]
#[given("the upper circular portion has been trimmed during scenario setup in the current session")]
#[given(
    "the portion between the vertical boundaries has been trimmed during scenario setup in the current session"
)]
#[given("the user opens Measure and selects the retained line")]
#[when("the user invokes Trim and click the upper circular portion")]
#[when("the user undoes then redo")]
#[when("the user measures the source before trimming")]
#[when("the user invokes Trim and click the portion between those boundaries")]
#[when("the user presses Escape and measure the retained Curve")]
#[when("the user closes Measure and undo then measure the source")]
#[when("the user closes Measure and redo then measure the source")]
#[when("the user invokes Trim and open its context menu")]
#[when("the user chooses Cancel before selecting a curve")]
#[when("the user invokes Trim and click its upper-right portion")]
#[when("the user presses Escape and measure the remaining Curve")]
#[when("the user closes Measure and undo")]
#[when("the user undoes again")]
#[when("the user selects its isolated curve in Measure")]
#[when("the user closes Measure and start Trim")]
#[when("the user presses Escape before selecting the line")]
#[then("the upper portion disappears immediately")]
#[then("the lower arc and crossing line remain")]
#[then("the full-circle outline returns followed by the lower arc")]
#[then("Measure reports the selected curve length as 17.022 mm")]
#[then("that portion disappears while both vertical boundary curves remain visible")]
#[then("its length is 12.767 mm and its endpoint is at the nearer boundary")]
#[then("the far endpoint and 17.022 mm length return")]
#[then("the near endpoint and 12.767 mm length return")]
#[then("the menu offers Extend, Trim and Split with Trim checked")]
#[then("the curve-portion selection prompt is visible")]
#[then("the prompt returns to Ready without a visible geometry change")]
#[then("a lower arc with endpoint markers appears")]
fn tools_t_z_step_3(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:3");
}

#[then("its radius is 4.187 mm and diameter is 8.375 mm")]
#[then("its length is 7.867 mm and angle is 107.64 degrees")]
#[then("its center is X 0.000 Y 27.574 Z -85.283 mm")]
#[then("the full circle outline returns")]
#[then("the original circle outline remains")]
#[then("the lower arc outline returns")]
#[then("Measure reports a length of 206.514 mm")]
#[then("Trim closes and the isolated line remains intact")]
#[given(
    "a writable copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the rectangle is oblique and has no Horizontal relation on the edge to be selected")]
#[when("the user invokes Vertical and select an edge")]
#[then("the rectangle visibly reorients")]
#[then("the result remains")]
#[given("the independent oblique line is fixed")]
#[given("the independent oblique line has been fixed")]
#[when("Vertical selects its interior")]
#[when("Vertical selects its interior away from midpoint")]
#[then("Create Constraint reports Cannot constrain or dimension reference or fixed geometry")]
#[then("the first-selection prompt precedes Ready and the fixed line remains visibly in place")]
#[then("the first-selection prompt returns")]
#[then("Ready returns with the oblique line and lock glyph visibly retained")]
#[then("no Vertical glyph is added to that line")]
#[given("the user invokes Vertical and selects one endpoint of its unconstrained line")]
#[when("the user presses Escape before selecting a second point")]
#[given(
    "a writable copy of `fixtures/cad/vertical/right-lines.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the sketch contains two independent oblique segments")]
#[when("Vertical selects the upper line then lower line")]
#[then("each becomes screen-horizontal with its own Vertical glyph")]
#[then("the command resets its selection prompt after each acceptance")]
#[then("Ready retains the aligned lines without their glyphs shown")]
#[then("the two Vertical glyphs and the origin glyph are shown")]
#[when("Undo is used twice with a settled frame")]
#[then("glyph display disappears first and the lower oblique form returns next")]
#[when("Redo is used twice")]
#[then("lower alignment returns first and glyph display returns next")]
#[given("the user applies Vertical separately to each of the two lines")]
#[given("the lower line is aligned")]
#[when("Vertical selects the lower aligned line")]
#[then("Create Constraint reports Sketch constraint already exists")]
#[then("four frequency choices are shown with Always show this message selected")]
fn tools_t_z_step_4(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:4");
}

#[then("the first-selection prompt precedes Ready and the two relations remain")]
#[then("no preference is changed")]
#[given("the user applies Vertical separately to both lines and shows constraints")]
#[given("both aligned lines show their Vertical glyphs")]
#[when("the lower-line glyph is right-clicked")]
#[then("its related line highlights blue and its glyph red")]
#[then("the lower glyph disappears while both lines remain visibly aligned")]
#[then("the upper relation remains shown")]
#[then("the lower glyph returns and then disappears again")]
#[given(
    "a writable copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "separate points P and Q have the recorded baseline positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
#[given(
    "separate points P and Q are at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
#[given("the user applies Vertical to P followed by Q in this session")]
#[when("the user applies Vertical to P followed by Q and leave the command")]
#[when("the user undoes and measure the pair")]
#[when("the user closes Measure and redo the constraint and measure again")]
#[then("their displayed distance is 9.507 millimeters")]
#[then("the displayed distance is 9.507 millimeters")]
#[then("their displayed distance is 9.507 mm")]
#[then("both displayed global Y coordinates are -34.701 millimeters")]
#[when("the user measures the pair")]
#[when("the user measures both points again")]
#[then("P is X 0.000, Y -34.701, Z -38.544 millimeters")]
#[when("the user invokes Vertical and select only the first point")]
#[then("the command prompts for the second point")]
#[then("no point-pair constraint is committed")]
#[when("the user invokes Vertical and select the first and second points")]
#[then("the command resets to the first-selection prompt")]
#[when("the user exits the command and measure both points")]
#[then("P is (0.000, -34.701, -38.544) mm and Q is (0.000, -34.701, -48.052) mm")]
#[when("the user closes Measure and undo the relation")]
#[then("the baseline positions are restored and their displayed distance is 12.366 mm")]
#[when("the user closes Measure, redo the relation and measure both points")]
#[then("the committed positions are restored and their displayed distance is 9.507 mm")]
#[given("the independent ellipse is oblique")]
#[when("Vertical hovers near its first axis endpoint")]
#[when("that preview is selected and Escape exits")]
#[then("the major axis appears screen-horizontal with a Vertical glyph")]
#[then("Ready returns with the result retained")]
#[then("the oblique form returns followed by the aligned form and glyph")]
fn tools_t_z_step_5(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:5");
}

#[given("it contains two Horizontal-constrained lines")]
#[when("an independent oblique line is created")]
#[then("that line becomes screen-vertical with a Vertical glyph")]
#[then("the line returns oblique and then becomes vertical again")]
#[then("the existing Horizontal lines remain in place")]
#[given("the upper line already has Horizontal")]
#[then("Adding this constraint will over-constrain the sketch is displayed")]
#[then("Ready returns with the prior geometry retained")]
#[given("the user creates an independent oblique line and applies Vertical to it")]
#[given(
    "the sketch contains two Horizontal-constrained lines and the new line with a Vertical relation"
)]
#[when("the sketch is finished and the document is saved")]
#[when("the document is closed and reopened in the same session")]
#[then("the new line remains vertical in FRONT view")]
#[when("Vertical selects that line")]
#[then("the sketch returns Ready with all three lines retained")]
#[given("the user creates an arc and applies a radius dimension with a visible leader")]
#[given("the user creates an arc and applies a radius dimension with a visible value")]
#[given(
    "the user creates an arc and applies a radius dimension with a visible leader ending on the arc"
)]
#[given("no sketch command is active and the radius dimension is selected")]
#[when("the user clicks the radius dimension leader away from the arc and value text")]
#[when("the user presses Escape and clicks the radius leader away from the arc and value text")]
#[then(
    "the radius value and leader are selected in blue while the arc remains in its unselected color"
)]
#[then(
    "the radius value and leader are selected in blue and the arc returns to its unselected color"
)]
#[when("the user clicks the arc away from its endpoints and dimension leader")]
#[then("the arc is selected in blue and the radius annotation returns to its unselected color")]
#[then("the arc and radius dimension remain in place")]
#[when("the user presses Escape without changing the value")]
#[then("the editor closes and the arc and radius annotation remain visible in place")]
#[when("the user clicks where the radius leader meets the arc")]
#[then(
    "a compact pick cue identifies a Dimension in Sketch1 and the radius annotation is selected"
)]
#[when("the user opens the pick chooser")]
#[then("it lists a Dimension in Sketch1 followed by a Curve in Sketch1")]
#[when("the user chooses the Dimension candidate")]
#[then("the chooser closes and the radius annotation is selected in blue")]
#[then("the chooser closes and the arc is selected in blue")]
#[given("the user creates a rectangle with a parallel constraint between its top and bottom edges")]
#[given(
    "the user creates a rectangle with a parallel constraint between its top and bottom edges and other geometric constraints"
)]
#[given(
    "the user creates a rectangle with a parallel constraint between its top and bottom edges and another constraint on its top edge"
)]
#[given(
    "the user creates a rectangle with a visible parallel relation between its top and bottom edges"
)]
#[given("the user creates a rectangle with a Parallel relation between its two vertical sides")]
fn tools_t_z_step_6(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:6");
}

#[given(
    "the user creates a rectangle with separate Parallel relations between each pair of opposite sides"
)]
#[given("geometric constraint glyphs are visible and no sketch command is active")]
#[given("geometric constraints are shown and no sketch command is active")]
#[given("the user clicks the parallel constraint glyph beside the top edge")]
#[when("the user clicks the same glyph again without a modifier")]
#[then("the relation marking menu offers Hide and Hide All Constraints")]
#[then("the marking menu closes and the relation remains selected")]
#[then("both edges return to their unselected color")]
#[when("the user right-clicks the top edge's parallel constraint glyph")]
#[when("the user right-clicks the restored top parallel glyph")]
#[when("the user presses Escape to dismiss the relation menu")]
#[then(
    "the rectangle edges return to their unselected color and the relation glyphs lose their red highlight"
)]
#[when("the user right-clicks the top edge's parallel constraint glyph and chooses Hide")]
#[when("the user right-clicks the top parallel glyph and chooses Hide")]
#[when("the user hides the parallel relation from its marking menu")]
#[then("both glyphs for that parallel relation disappear")]
#[then("the other visible geometric constraint glyphs and the length dimension remain visible")]
#[then("the parallel relation glyphs reappear along with the other constraint glyphs")]
#[then("both parallel glyphs disappear and the other top-edge constraint glyph remains visible")]
#[when("the user clicks the remaining top-edge glyph and right-clicks empty viewport space")]
#[then("the top edge is highlighted blue and that glyph is highlighted red")]
#[then("the bottom edge remains in its unselected color")]
#[then("the context list offers Show All Constraints")]
#[given("the lower parallel glyph is separated from other visible glyphs")]
#[when("the user clicks the former location of its lower glyph")]
#[then("the rectangle edges are in their unselected color")]
#[then("no relation glyph is highlighted")]
#[given("the user clicks a visible glyph for that Parallel relation")]
#[given("the Parallel relation between the vertical sides is selected")]
#[given("the pointer remains over that glyph and the relation is selected")]
#[when("the user presses Escape without moving the pointer")]
#[then("the hovered glyph and associated rectangle sides retain their hover highlighting")]
#[then("the Parallel relation and rectangle geometry remain in place")]
#[then("the rectangle and both Parallel relations remain in place")]
#[when("the user clicks the Parallel glyph beside the bottom horizontal side without a modifier")]
#[when("the user right-clicks the Parallel glyph beside a horizontal side")]
#[then("the current selection contains only the Parallel relation between the horizontal sides")]
#[then("the same horizontal-side relation remains selected")]
#[then("the menu closes and the horizontal-side relation remains selected")]
#[then("the horizontal sides are blue and their relation glyphs are red")]
fn tools_t_z_step_7(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:7");
}

#[then("both of its glyphs remain red and both related sides remain blue")]
#[then("the vertical sides and their relation glyphs return to their unselected colors")]
#[then("the vertical sides and their glyphs return to their unselected colors")]
#[when("the user clicks the other glyph for the same horizontal-side relation")]
#[given("the user creates a rectangle and a horizontal line crossing both of its vertical edges")]
#[given("the user creates a rectangle and a horizontal line crossing its left edge")]
#[when("the user clicks the crossing of the horizontal line and the rectangle's left edge")]
#[when("the user clicks the crossing and opens the nearby selection chooser")]
#[given("the user clicks the crossing and opens its two-curve selection chooser")]
#[then("the chooser lists two curve candidates belonging to the active sketch")]
#[then("the expanded chooser lists two curve candidates")]
#[when("the user chooses the first curve candidate")]
#[when("the user chooses the second curve candidate")]
#[then("the chooser closes and the left rectangle edge is selected in blue along its full length")]
#[then("the left edge remains selected in blue")]
#[then("the chooser closes and the horizontal line is selected in blue along its full length")]
#[then("the horizontal line is in its unselected color")]
#[then("the horizontal line remains in its unselected color")]
#[then("the crossing horizontal line remains in its unselected color")]
#[then("the left rectangle edge is in its unselected color")]
#[given("no sketch command is active and the left rectangle edge is selected")]
#[when("the user clicks that edge away from its endpoints and the crossing without a modifier")]
#[then("the candidate list closes and the compact curve cue remains visible")]
#[then("the compact cue closes and the rectangle's left edge appears selected in blue")]
#[when("the user clicks empty viewport space outside the chooser")]
#[then("the expanded list and compact cue close")]
#[then("both crossing curves appear in their unselected color")]
#[given("the user creates a two-point rectangle and a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a length dimension on its top edge")]
#[given(
    "the user creates a rectangle with geometric constraints and adds a length dimension to one edge"
)]
#[given("the user creates a rectangle and adds a length dimension to its top edge")]
#[given("the user adds a length dimension to the top edge and exits the Dimension command")]
#[given("the user accepts the measured value and exits Dimension")]
#[given("the user exits Dimension")]
#[given("the user exits Dimension and hides geometric constraint glyphs with F9")]
#[given("the user exits Dimension and shows geometric constraint glyphs with F8")]
#[given("the dimension is selected")]
#[given("the user clicks the length dimension and selects it")]
#[given("no sketch command is active and the length dimension is selected")]
fn tools_t_z_step_8(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:8");
}
