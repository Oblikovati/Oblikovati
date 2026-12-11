// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`pattern_p_q_1`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/parallel/fixed-line-ellipse.opd` is open with Sketch1 being edited")]
#[given("the sketch contains a free rotated ellipse and a fixed line")]
#[when("the user invoke Parallel and select the fixed line")]
#[when("the user select the ellipse boundary")]
#[then("the ellipse rotates and paired Parallel glyphs appear")]
#[then("the fixed line remains in place and the command requests its first selection again")]
#[then("Ready returns with the relation retained")]
#[when("the user invoke Parallel and select the fixed line followed by the ellipse boundary")]
#[then("the ellipse major axis aligns with the fixed line and paired glyphs appear")]
#[when("the user undo and redo the relation creation")]
#[then("the preceding and accepted ellipse orientations return in turn")]
#[when("the user right-click the isolated glyph beside the fixed line")]
#[then("the fixed line and ellipse highlight blue and their corresponding glyphs highlight red")]
#[then("the ellipse axis is displayed")]
#[when("the user choose Delete")]
#[then("both Parallel glyphs disappear without visible geometry movement")]
#[when("the user undo and redo deletion")]
#[then("both glyphs return and disappear in turn")]
#[given("`fixtures/cad/collinear/oblique-lines.opd` is open with Sketch1 being edited")]
#[given("two independent free lines have lengths 16.570 mm and 17.120 mm")]
#[when("the user invoke Parallel and select the upper then lower line interior")]
#[then("the first line rotates to match the second direction and paired Parallel glyphs appear")]
#[then("the relation remains")]
#[when("the user invoke Parallel and select only the first line")]
#[then("the second line or ellipse axis is requested")]
#[then("the original slopes remain unchanged")]
#[given("`fixtures/cad/parallel/related-lines.opd` is open with Sketch1 being edited")]
#[given("the lines have a retained Parallel relation")]
#[when("the user measure both curves")]
#[then("their angle is 0.00 degrees and minimum distance is 12.464 mm")]
#[then("their lengths are 16.570 mm and 17.120 mm")]
#[given("`fixtures/cad/collinear/oblique-preserved-lengths.opd` is open with Sketch1 being edited")]
#[given("the first line has a 16.570 mm driving length and the second line is grounded")]
#[when("the user invoke Parallel, select only the first segment, and press Escape")]
#[then("both original segment slopes remain unchanged")]
#[when("the user invoke Parallel again and select the upper then lower segment")]
#[then("the first segment rotates to match the second and Parallel glyphs appear")]
#[then("the command requests its first line again")]
#[when("the user press Escape and measure the two curves")]
#[then("their inter-line angle is 0.00 degrees")]
fn pattern_p_q_step_1(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:1");
}

#[then("both lengths remain 16.570 mm and 17.120 mm")]
#[then("both lengths remain unchanged")]
#[when("the user close Measure and undo Parallel once")]
#[when("the user reopen Measure and select the two curves")]
#[then("Measure reports the original nonzero angle of 18.71 degrees")]
#[when("the user close Measure and redo Parallel once")]
#[then("Measure reports 0.00 degrees again")]
#[when("the user invoke Parallel and select both related segments again")]
#[then("the Create Constraint dialog reports that the sketch constraint already exists")]
#[when("the user expand Prompts")]
#[then("four message-frequency options are visible")]
#[then("Always show this message is selected")]
#[then(
    "the other options offer once per operation, suppress for this session and suppress permanently"
)]
#[when("the user leave that option unchanged and click Cancel")]
#[then("the dialog closes and Parallel requests its first line again")]
#[then("the command exits and the existing geometry remains visible")]
#[given("`fixtures/cad/collinear/fixed-lines.opd` is open with Sketch1 being edited")]
#[given("both independent nonparallel lines have Fix relations")]
#[then("both selected lines are highlighted blue")]
#[then("Parallel requests its first line or ellipse axis again")]
#[then("Ready returns and the fixed lines remain unmoved")]
#[given(
    "the user creates an associative fitted pattern of the construction circle about the sketch origin with count 5 and span 180 degrees, accepts it and reopens Edit Pattern"
)]
#[given("the inclusion and occurrence base-point controls are disabled")]
#[when("the user activate Boundary and select the visible shaded annular model region")]
#[then("the three inclusion choices become available")]
#[when("the user select Include using occurrence base points")]
#[then("the occurrence base-point selector becomes active and OK is disabled")]
#[when("the user select Include Centroids")]
#[then("the base-point selector is disabled and OK becomes available")]
#[given("the user selects the annular top face as boundary and chooses Include Centroids")]
#[when("the user click OK and then undo and redo the edit")]
#[then("Include Centroids and the enabled boundary modes are retained")]
#[then("count 5 and span 180 degrees remain displayed")]
#[when("the user cancel inspection and undo the boundary edit")]
#[then("the boundary-dependent controls are disabled again")]
#[then("the five construction-circle previews are visible")]
#[then("the dialog closes with the pattern browser entry retained")]
#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and angle 360 degrees"
)]
#[given("the rectangular region is selected as Boundary")]
#[then("Include Geometry shows the left crossing occurrence red and dashed")]
fn pattern_p_q_step_2(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:2");
}

#[when("Include Centroids is selected")]
#[then("the same circle becomes continuous with its center inside the region")]
#[when("OK is clicked and the pattern reopened")]
#[then("Circular Pattern2 retains Include Centroids and the continuous left occurrence")]
#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts both patterns and leaves the sketch active"
)]
#[given("Circular Pattern1 and Circular Pattern2 are retained")]
#[when("the sketch is finished and Ctrl+S is pressed")]
#[then("the part workspace returns without a save warning")]
#[then("the part workspace returns without a warning")]
#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, finishes the sketch and saves the working native document"
)]
#[given("the part has been saved")]
#[when("its tab is closed and the part is reopened from disk")]
#[when("the saved sketch and circular pattern are edited")]
#[then("count is 6 ul and angle is 360,00 deg")]
#[then("Include Centroids and the shaded rectangle remain")]
#[then("six green center markers appear")]
#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, saves and closes the working native document, reopens it, edits the sketch and opens Pattern2"
)]
#[given("disk-reopened Pattern2 uses Include Centroids")]
#[when("Include Geometry is selected and accepted")]
#[then("both side-crossing occurrences appear red and dashed")]
#[then("both side circles appear continuous")]
#[then("their red dashed appearances return")]
#[given(
    "the user creates an associative circular pattern of the independent horizontal line about the origin, accepts it, reopens its editor, and selects the separate lower circle as Boundary"
)]
#[given("Circular Pattern1 uses the independent horizontal line")]
#[given("the separate lower circle is selected as Boundary")]
#[when("occurrence-base-point inclusion is selected")]
#[then("a reference is required and OK is disabled")]
#[when("the original line left endpoint is selected")]
#[when("OK is clicked and the editor reopened")]
#[then("the selected base-point inclusion mode and boundary are retained")]
#[when("the editor is cancelled unchanged and Undo then Redo are pressed")]
#[then("the unbounded and bounded line appearances are restored in turn")]
#[given(
    "the user opens Circular Pattern, selects the construction circle as Geometry and the sketch origin as Axis"
)]
#[given("the user opens Circular Pattern and selects the construction circle and sketch origin")]
#[given(
    "the user opens Circular Pattern and selects the construction circle as Geometry without selecting Axis"
)]
#[given("a sketch with a seed circle and a center point")]
#[given("the construction-circle seed and sketch origin selected as Axis center")]
#[given("a construction circle seed and the sketch origin are selected")]
#[given("the inner circle and sketch origin selected as center")]
#[given("the user have selected an independent seed circle without selecting Axis")]
fn pattern_p_q_step_3(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:3");
}

#[given("count and angle inputs and OK are unavailable")]
#[when("the user set count 4 and angle 180 degrees")]
#[when("the user retain Associative and Fitted checked and reverse direction")]
#[then("three additional construction-style circles and a 180-degree annotation appear")]
#[then("the browser contains a circular pattern entry")]
#[when("the user select the sketch origin as Axis center")]
#[then("count 6, angle 360 degrees and OK become available with distributed previews")]
#[when("the user replace count with zero")]
#[then("the count is red and additional previews disappear")]
#[then("a modal reports The expression evaluates out of the expected range")]
#[when("the user dismiss it and enter 4 in the selected count field")]
#[then("a valid preview returns without reselecting the seed or center")]
#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin with count 4 and span 180 degrees"
)]
#[given("a fitted associative four-occurrence pattern over 180 degrees is committed")]
#[when("the user choose Edit Pattern from its browser context menu")]
#[then("its retained count and angle are displayed")]
#[when("the user reverse its direction and click Cancel")]
#[then("its committed direction and four-circle distribution are restored")]
#[then("its browser entry remains")]
#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin in this session"
)]
#[given("an associative circular pattern has been created")]
#[given("the user have exited the pattern editor")]
#[then("the created pattern disappears")]
#[then("the visible distribution and pattern browser entry return")]
#[when("the user retain count 6 and angle 360 degrees")]
#[when("the user retain Associative and Fitted checked and accept")]
#[then("five additional circles and distribution annotations appear")]
#[when("the user undo and immediately redo")]
#[then("the visible circular-array copies and annotations disappear and return")]
#[when("the user set count 4 and angle 180 degrees with Associative and Fitted checked")]
#[then("four distinct circle positions span the half-turn about the selected center")]
#[when("the user disable Fitted")]
#[then("only two circle positions are visually distinguishable")]
#[when("the user reenable Fitted and reverse direction")]
#[then("four distinct positions span the opposite half-turn")]
#[when("the user accept")]
#[then(
    "three additional circles, the half-turn annotation, and a browser pattern entry are created"
)]
#[then("the added circle representations retain construction-style outlines")]
#[given(
    "the user opens Circular Pattern and selects the independent horizontal line and sketch origin"
)]
#[given("the independent horizontal line is selected as Geometry")]
fn pattern_p_q_step_4(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:4");
}

#[given("the origin is selected as Axis")]
#[when("the options show count6 and angle360 degrees")]
#[when("Fitted is cleared and OK is clicked")]
#[then("a circular pattern browser entry is created")]
#[then("only the seed-side line position is visually distinguishable")]
#[then("reopening retains 6 ul and 360,00 deg with Fitted cleared")]
#[given(
    "the user creates and accepts a line pattern about the origin with count 6, angle 360 degrees and Fitted off, then reopens its editor"
)]
#[given("the accepted line pattern has count6 and angle360 with Fitted cleared")]
#[when("Fitted is enabled and accepted")]
#[then("six separated line positions appear around the origin")]
#[then("the seed-side appearance returns")]
#[then("the distributed line positions return")]
#[given("the user opens Circular Pattern with no geometry or axis selected")]
#[given("a clicked circle crosses the rectangle right edge")]
#[given("a separate sketch point is placed inside the rectangle")]
#[when("the circle is selected as Geometry and the point as Axis")]
#[then("count6 and angle360 become enabled with six distinct circle previews")]
#[given("the recorded circular pattern has count 4 and angle 180 degrees")]
#[when("the user open Edit Pattern and replace the count with 5")]
#[then("the dialog closes and the pattern distribution changes")]
#[when("the user press Ctrl+Z followed directly by Ctrl+Y")]
#[when("the user reopen Edit Pattern")]
#[then("the count is 5 ul and the angle remains 180 degrees")]
#[when("the user click Cancel without changing properties")]
#[when("the user click Cancel without changing values")]
#[then("the edited pattern remains in the sketch")]
#[then("the persisted pattern remains in the sketch")]
#[given(
    "the user creates an associative fitted four-occurrence 180-degree pattern, edits its count to 5 and accepts in this session"
)]
#[given("the user have accepted an occurrence count edit from 4 to 5 at 180 degrees")]
#[when("the user press Ctrl+Z and open Edit Pattern")]
#[then("the count is 4 ul and the angle is 180 degrees")]
#[when("the user click Cancel and press Ctrl+Y")]
#[then("the count remains 4 ul")]
#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin with count 5 and span 180 degrees"
)]
#[given("an associative fitted circular pattern has five occurrences over 180 degrees")]
#[when("the user open Edit Pattern and expand its options")]
#[when("the user activate Suppress and click the lower endpoint occurrence outline")]
#[then("the selected occurrence has a dashed preview outline")]
#[when("the user click OK and press Ctrl+Z followed directly by Ctrl+Y")]
#[then("the lower endpoint occurrence has a retained dashed outline")]
fn pattern_p_q_step_5(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:5");
}

#[then("count remains 5 ul and span remains 180 degrees")]
#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern, edits it, suppresses the lower endpoint occurrence, accepts and reopens the editor"
)]
#[given("Edit Pattern shows a retained dashed lower endpoint occurrence")]
#[when("the user expand options and activate Suppress")]
#[when("the user click that dashed occurrence outline")]
#[then("its preview becomes continuous")]
#[when("the user click OK and reopen Edit Pattern")]
#[then("the occurrence still has a continuous preview outline")]
#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern of the construction circle about the origin, verifies the lower endpoint is unsuppressed, finishes the sketch, saves and closes the working native document"
)]
#[given("the edited part containing the recorded sketch has been saved and closed")]
#[when("the user reopen the part from disk and edit the saved sketch")]
#[when("the user open this pattern using Edit Pattern")]
#[when("the user expand its options")]
#[then("the editor shows count 5 ul, angle 180 degrees, and Associative and Fitted checked")]
#[then("the preview shows the restored lower endpoint occurrence with a continuous circle outline")]
#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern of the construction circle about the origin, accepts it and reopens its editor"
)]
#[given("a circular pattern has count 5 ul and angle 180 degrees")]
#[when("the user replace the angle with 0")]
#[then("the field remains black and distributed preview circles are no longer distinct")]
#[then("the dialog closes without a validation message and the pattern entry remains")]
#[then("count is 5 ul and angle is 0.00 deg")]
#[when("the user cancel inspection and undo the edit")]
#[then("count is 5 ul and angle is 180.00 deg")]
#[given(
    "the user creates an unrelated rectangular pattern of the independent line, then creates an associative fitted five-occurrence 180-degree circular pattern of the crossing circle about the interior point"
)]
#[when("the user edit it and clear Associative while retaining Fitted")]
#[then("the editor closes and the circular pattern entry disappears from the browser")]
#[then("the unrelated rectangular pattern entry remains")]
#[when("the user zoom out to view the pattern")]
#[then("circle geometry remains without a complete occurrence-count assertion")]
#[then("the circular pattern entry returns")]
#[when("the user reopen Edit Pattern and expand options")]
#[then("count is 5 and angle is 180 degrees")]
#[then("Associative and Fitted are checked")]
#[then("the restored associative pattern remains")]
#[given(
    "the user creates an associative fitted circular pattern of the construction circle about the origin, count 5, span 180 degrees, in the direction that first decreases Z, and accepts it in this session"
)]
#[given("the fixture sketch retains a circular pattern with count 5 and span 180 degrees")]
#[given("its retained Associative and Fitted options are checked")]
#[when("the user select its browser entry and open Measure")]
#[when("the user measure each of the five highlighted circle curves separately")]
#[then("each reports diameter 4.000 mm and radius 2.000 mm")]
fn pattern_p_q_step_6(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:6");
}

#[then("the displayed global center coordinates in millimeters are")]
#[then("calculations from those coordinates support four approximately 45-degree intervals")]
#[then("the first and last center vectors are opposites about the selected origin")]
#[then("the circular pattern browser entry and its geometry remain present")]
#[given(
    "the user opens Circular Pattern, selects the separate ellipse and origin, and sets count 6 and angle 360 degrees"
)]
#[given("a fresh Circular Pattern selects the separate ellipse and origin")]
#[given("count6 and angle360 degrees preview six ellipse positions")]
#[when("Associative is cleared with Fitted checked")]
#[then("the original ellipse and five additional ellipse outlines remain")]
#[then("no new circular pattern browser entry is created")]
#[given(
    "the user creates two associative circular patterns from the independent line and crossing circle, then creates a separate fitted six-occurrence full-turn ellipse pattern with Associative off and accepts it in this session"
)]
#[given("the fresh nonassociative ellipse copies were accepted")]
#[then("the five added outlines and their centers disappear while the seed remains")]
#[then("those additions return")]
#[then("the browser still contains only the two pre-existing circular pattern entries")]
#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and opens its editor"
)]
#[given("Pattern2 uses count6 and Include Geometry")]
#[when("span 120 is entered one key at a time")]
#[when("symmetry is enabled")]
#[then("two direction arrows and preview circles on both sides of the seed direction appear")]
#[when("Reverse is clicked")]
#[then("the farther even-count occurrence changes sides in the preview")]
#[then("span 120,00 deg and the selected symmetry control remain")]
#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, and reopens Pattern2"
)]
#[given("reopened Pattern2 retains count6 and symmetric span 120")]
#[given("Pattern2 retains count6 and symmetric span 120")]
#[when("Axis is activated and the rectangle lower-left vertex selected")]
#[then("the preview redistributes about that vertex")]
#[then("the relocated array is retained in the sketch")]
#[then("the previous interior-point distribution returns")]
#[then("the relocated array returns")]
#[when("count minus2 is entered one key at a time")]
#[then("the count turns red and added previews disappear")]
#[then("an out-of-expected-range warning appears")]
#[then("an out-of-expected-range warning opens")]
#[when("the warning is dismissed and6 entered")]
#[then("the preview returns without reselecting Geometry or Axis")]
#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, reopens Pattern2, enters minus 2 for count, dismisses the warning and recovers the count to 6"
)]
#[given("the recovered count field is selected")]
#[when("2 then period then 5 are entered separately")]
fn pattern_p_q_step_7(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:7");
}

#[then("the fractional configuration is accepted")]
#[when("the editor is reopened")]
#[then("count2,5 ul and span 120,00 deg remain")]
#[when("the unchanged editor is cancelled and Undo then Redo are pressed")]
#[then("the prior six-occurrence and fractional appearances return in turn")]
#[given(
    "the user creates line Pattern1 and circle Pattern2, selects the rectangle Boundary and Include Geometry for Pattern2, accepts Symmetric with span 120 degrees, changes its Axis to the rectangle lower-left vertex, then accepts count 2.5"
)]
#[given("fractional count and prior accepted symmetry and Axis edits remain")]
#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
#[when("the user close it and reopen it from Documents")]
#[when("the user close and reopen the saved part in the same session")]
#[when("edit the saved sketch and circular pattern")]
#[then("count 2.5, span 120, Symmetric and the Geometry boundary rule are retained")]
#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5 and reopens its editor"
)]
#[given("the recorded circular pattern is open with count 2.5")]
#[when("the user enter minus 1 degree and click OK")]
#[when("the user dismiss it and replace the selected expression with 1.5")]
#[when("accept and reopen the pattern")]
#[then("angle 1.50 degrees and count 2.5 are retained")]
#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with fractional count 2.5 and angle 1.5 degrees, reopens it, enters count 5 and span 120 degrees and enables Symmetric without accepting"
)]
#[given("the recorded circular pattern has count 5 and span 120 in its preview")]
#[when("the user disable and reenable Symmetric")]
#[then("the circle distribution changes and returns")]
#[when("the user toggle Reverse with Symmetric enabled")]
#[then("the same five positions remain distinguishable in this trial")]
#[when("the user accept and reopen")]
#[then("count 5 and span 120 persist with Symmetric enabled and Reverse cleared")]
#[when("the user cancel inspection and undo then redo")]
#[then("the prior fractional-angle appearance and accepted odd-count appearance return in turn")]
#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
#[given("the accepted five-occurrence symmetric pattern is saved")]
#[then("count 5 and span 120 remain with Symmetric enabled and Reverse cleared")]
#[then("Include Geometry and the shaded rectangular boundary remain")]
#[when("the user cancel inspection")]
#[then("the accepted pattern remains")]
#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y"
)]
#[given("the small circle is selected as Geometry and both direction references are set")]
#[when("Boundary is activated")]
#[then("the prompt is Select an area to fill with the pattern")]
#[when("the larger circle outline is clicked")]
#[then("its interior is shaded and the inclusion-mode controls become available")]
fn pattern_p_q_step_8(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:8");
}
