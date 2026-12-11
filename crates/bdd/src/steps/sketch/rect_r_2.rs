// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`rect_r_2`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the rectangle extends upward and rightward in the recorded view")]
#[then("it overlaps part of the existing ellipse")]
#[then("the rectangle remains and Ready returns")]
#[given(
    "the user adds a 30 mm flange at 90 degrees with a 1 mm bend radius along the profile edge from (0, 0) to (120, 0) mm"
)]
#[given(
    "the user creates a sketch on the base face and creates a Flat Pattern before returning to the folded part"
)]
#[given(
    "the user edits that sketch and projects both the base face and the reverse face of the long flange using Project Flat Pattern"
)]
#[given("the base-face and unfolded-flange projected contours remain visible in the sketch")]
#[when("the user opens Region Properties and clicks the unfolded flange contour interior")]
#[when("the user clicks its projected boundary")]
#[when("the user activate Click to add and click the boundary again")]
#[then("no loop is listed and Calculate remains disabled")]
#[then("no numeric result is displayed")]
#[given(
    "the user creates a sketch on the rectangular solid's top face and projects its four boundary edges"
)]
#[given(
    "the user creates a sketch on the rectangular solid's 40 by 30 mm top face and projects its four boundary edges"
)]
#[when("the user open Region Properties without selecting a region")]
#[when("the user opens Region Properties and clicks inside the projected rectangle")]
#[then("Sketch Loop1 is listed and the rectangular region is highlighted")]
#[then("Calculate is enabled")]
#[when("the user clicks Calculate")]
#[then("the report displays an area of 1200 square millimetres and a perimeter of 140 millimetres")]
#[then("the dialog closes and the sketch returns to Ready")]
#[then("the projected contours remain visible")]
#[then("the projected boundary remains visible")]
#[when("the user open Region Properties from the sketch context menu")]
#[when("the user open Region Properties")]
#[then("the Selections list is empty")]
#[then("Dual Units displays None and Calculate is disabled")]
#[when("the user open Region Properties and click inside the rectangle")]
#[when("the user open Region Properties and select the rectangle")]
#[when("the user open Region Properties and click the rectangle interior")]
#[then("Sketch Loop1 appears and Calculate is enabled")]
#[then("Sketch Loop1 appears and Calculate becomes enabled")]
#[then("the reported area is 364.313 square millimetres")]
#[then("the perimeter is 76.882 millimetres")]
#[then("the centroid relative to Sketch Origin is X 22.685 and Y 21.615 millimetres")]
#[then("the dialog closes with the rectangle retained")]
#[when("the user choose Inch in Dual Units")]
#[when("the user click Calculate and scroll the result panel downward")]
#[then("a separate dual-unit section reports area 0.565 square inches")]
#[then("the perimeter is 3.027 inches")]
fn rect_r_step_9(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "rect_r:9");
}

#[then("the centroid is X 0.893 and Y 0.851 inches")]
#[when("the user choose None in Dual Units")]
#[then("the visible report returns to the metric section without another Calculate click")]
#[when("the user open Region Properties and move the dialog aside")]
#[when("the user select the lower rectangle interior and then the upper rectangle interior")]
#[then("Selections lists Sketch Loop1 and Sketch Loop2")]
#[then("both regions are shaded blue")]
#[then("the report shows area 704.339 square millimetres and perimeter 151.503 millimetres")]
#[then("the centroid relative to Sketch Origin is X 22.685 and Y 4.968 millimetres")]
#[then("the report closes and both rectangles remain")]
#[then("no loop is selected and Calculate remains disabled")]
#[when("the user apply Coincident between the separated upper-right endpoints")]
#[when("the user reopen Region Properties and click inside the rectangle")]
#[then("Sketch Loop1 is listed and its interior is highlighted")]
#[then("area is 4956.933 square millimetres and perimeter is 281.632 millimetres")]
#[then("centroid is X minus 139.131 and Y 269.475 millimetres relative to Sketch Origin")]
#[then("the result closes and Ready returns")]
#[then("Calculate is disabled with an empty selection list")]
#[when("the user click inside the circle")]
#[when("the user click Calculate with Dual Units set to None")]
#[then("the report displays area 5026.548 square millimetres and perimeter 251.327 millimetres")]
#[then("the centroid relative to Sketch Origin is X minus 129.56 and Y 35.06 millimetres")]
#[then("principal radii of gyration R1 and R2 are both 20 millimetres")]
#[then("the report closes and its blue region highlight clears")]
#[given(
    "the user opens Rotate, enables single-selection optimization, disables Copy and selects the ellipse"
)]
#[when("Precise Input is enabled and X/Y mode is selected")]
#[when("X 0 and Y 0 are entered and accepted with Return")]
#[then("a question offers removal of constraints to other geometry")]
#[then("the constraint-removal question appears")]
#[when("No is selected")]
#[when("minus followed by 4 and 5 is entered")]
#[then("the field shows positive 45 rather than negative 45")]
#[then("Rotate reports that selected geometry could not be rotated")]
#[then("the selected-geometry-could-not-be-rotated error appears")]
#[when("Cancel is clicked in the error")]
#[then("Rotate returns to geometry selection with Angle blank and Apply disabled")]
#[then("Rotate returns to geometry selection with blank Angle and disabled Apply")]
#[then("Ready returns with the ellipse at its prior visible position")]
#[given("the user opens Rotate and sets both expanded constraint policies to Prompt")]
#[when("both policies are changed to Never")]
fn rect_r_step_10(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "rect_r:10");
}

#[when("the ellipse and visible origin region are selected")]
#[then("the angle field becomes available without a constraint-removal question")]
#[when("4 and 5 are entered separately and Apply is clicked")]
#[when("both policies are restored to Prompt and Done is clicked")]
#[given("Rotate is open without selected geometry")]
#[when("the angle field arrow is clicked")]
#[then("Select Feature Dimension, Parameters and recent values are offered")]
#[when("Parameters is selected")]
#[then("Parameters opens with the model-parameter table")]
#[when("Done is clicked without editing a parameter")]
#[then("Rotate remains open with blank Angle and disabled Apply")]
#[then("the status requests a dimension reference")]
#[then("Rotate closes without a committed rotation")]
#[given(
    "the user opens Rotate, enables optimization, disables Copy and selects the upper horizontal line"
)]
#[when("its left endpoint is chosen as rotation center")]
#[when("Yes is clicked and the keys produce displayed Angle 45")]
#[when("Home then minus are pressed")]
#[then("the preview reverses from descending-right to rising-right")]
#[when("Apply is clicked and the settled result is observed")]
#[then("Angle clears and the rising diagonal replaces the upper horizontal source")]
#[then("the lower horizontal reference remains")]
#[given(
    "the user opens Rotate with optimization on and Copy off, selects the upper line and chooses its left endpoint as center"
)]
#[given(
    "the user accepts the constraint-removal question, enters 45, presses Home then minus, applies the rotation and finishes Rotate"
)]
#[when("the diagonal and horizontal references are measured as Curves")]
#[when("the same two references are measured as Curves")]
#[then("each length is 116.334 mm and their included angle is 45.00 degrees")]
#[then("both lengths remain 116.334 mm and their included angle remains 45.00 degrees")]
#[then("minimum distance is 33.058 mm and maximum distance is 141.652 mm")]
#[then("minimum and maximum distances remain 33.058 mm and 141.652 mm")]
#[when("Measure is closed and Undo is pressed")]
#[then("the upper source becomes horizontal again")]
#[then("the rising diagonal returns")]
#[given("the user undoes and redoes the rotation in this session")]
#[when("the sketch is finished and its part saved and closed")]
#[given(
    "the user opens Rotate, selects the diagonal and chooses its lower endpoint as the rotation center"
)]
#[given("the separate 120-degree annotation is visible")]
#[given("Angle displays 0.00 degrees")]
#[when("Select Feature Dimension is chosen from the Angle menu")]
#[when("the sketch browser entry then the 120-degree annotation are clicked")]
#[then("no parameter reference is inserted and Angle remains 0.00 degrees")]
fn rect_r_step_11(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "rect_r:11");
}

#[when("Escape closes Rotate and another Escape dismisses the candidate")]
#[then("the MCAD Software returns Ready without applying this trial")]
#[given("the circle is selected in Rotate with the sketch origin as center")]
#[when("angle digits 9 and 0 are entered separately")]
#[then("a rotated preview is visible")]
#[when("Apply is clicked with Copy unchecked")]
#[then("the circle is visibly displaced from its prior position")]
#[then("Angle clears while Rotate stays open")]
#[then("Rotate closes")]
#[given("the standalone line is selected in Rotate with Copy off and the sketch origin as center")]
#[when("angle digits 3, 6 and 0 are entered separately")]
#[then("360 is red and Apply is disabled")]
#[then("the final 360 text is red and Apply is disabled")]
#[then("clicking disabled Apply leaves the dialog in place without a popup")]
#[when("the entire field is replaced with 0")]
#[when("the user replace the entire Angle field with 0")]
#[then("Apply becomes enabled")]
#[then("the value is normal and Apply is enabled")]
#[then("applying zero clears Angle without visible line displacement")]
#[given(
    "the user has applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
#[given("Rotate is reopened with the source diagonal and origin center selected")]
#[when("angle digits 4 and 5 are entered without clicking Apply")]
#[then("a changed rotation preview appears")]
#[then("a distinct purple rotation preview appears")]
#[then("the preview disappears and the source and earlier copy retain their visible positions")]
#[given(
    "the user rotated the circle 90 degrees about the sketch origin with Copy off, applied the change and clicked Done"
)]
#[then("the circle returns to its previous visible position")]
#[then("the circle returns to its rotated visible position")]
#[given("the sketch contains an unselected circle")]
#[when("Rotate is opened with no geometry selected")]
#[then("Precise Input, Copy and Optimize for Single Selection are unchecked")]
#[then("Angle is blank and Apply is disabled before the required selections")]
#[then("Angle is blank and Apply is disabled")]
#[when("geometry and a center are selected")]
#[then("Angle shows selected zero and Apply becomes available")]
#[then("Angle shows selected zero and Apply is enabled")]
#[given("the standalone diagonal line is visible")]
#[when("the user open Rotate, select that line and choose the origin region as center")]
#[when("enter 9 followed by 0 into Angle")]
#[then("the dialog previews the rotated line")]
fn rect_r_step_12(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "rect_r:12");
}

#[when("the user enable Copy and click Apply")]
#[then("Angle clears and Apply is disabled while Rotate remains open")]
#[then(
    "the source diagonal remains and a new interrupted blue line appears above-left of the origin"
)]
#[when("the user press Escape before Apply")]
#[then("Rotate closes and both source and copied result remain")]
#[when("the user undo and inspect the settled state")]
#[then("the new line disappears and the source remains")]
#[when("the user immediately redo and inspect the settled state")]
#[then("the copied line returns")]
#[given(
    "the user has enabled Precise Input, applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
#[given("the source line and committed copy are visible")]
#[given("the source and copied line are visible")]
#[when("the user reopen Rotate")]
#[then("Copy is unchecked and Precise Input is checked")]
#[when("the user select the original diagonal and recorded origin region as center")]
#[when("enter 4 followed by 5 in Angle")]
#[then("Rotate and its coordinate toolbar close")]
#[then("the preview disappears while the source and earlier copy remain at their prior locations")]
#[when("the user click the empty canvas location")]
#[then("the candidate selector clears")]
#[when("the user open Rotate with Copy unchecked and select the line and recorded origin region")]
#[when("enter Angle digits 3, 6 and 0 separately")]
#[when("the user click disabled Apply")]
#[then("Rotate stays open with the red value and no validation popup")]
#[then("Angle clears and Apply becomes disabled without visible line displacement")]
#[then("Rotate closes and Ready returns")]
#[then("the source and earlier copied line remain in their recorded locations")]
#[given("the user opens Rotate with Copy, Precise Input and optimization off")]
#[when("the diagonal and horizontal line are selected by separate ordinary clicks")]
#[then("both remain highlighted while Select is active")]
#[when(
    "the diagonal's lower endpoint is supplied as the common center and the constraint prompt is answered Yes"
)]
#[when("keys 9 and 0 and slash are entered separately")]
#[then("90/ is red and Apply is disabled")]
#[when("2 is appended")]
#[then("90/2 is valid and Apply is enabled with a changed paired-source preview")]
#[given(
    "the user selects both lines, chooses the diagonal's lower endpoint as center and answers Yes to the constraint prompt"
)]
#[given("the user enters 90/2 in Angle, leaving a valid two-source preview")]
#[when("Apply then Done are clicked")]
#[then("the vertical and rising-diagonal result remains")]
#[then("both prior source positions return together")]
fn rect_r_step_13(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "rect_r:13");
}

#[then("the previous visible fixture is restored")]
#[then("both rotated positions return together")]
#[given("the connected rectangle has perpendicular relations")]
#[given("Rotate has Copy, Precise Input and optimization off")]
#[when("both constraint policies are set to Always")]
#[when("the rectangle upper edge and its left-endpoint center are selected")]
#[when("the same edge and center are selected")]
#[then("Angle entry becomes available without a question")]
#[when("individual keys enter 15 and Apply then Done are clicked")]
#[then(
    "the upper edge remains visibly sloping while the other rectangle sides keep their prior positions"
)]
#[then("the upper edge returns to its horizontal position")]
#[given(
    "the user applies a 15-degree rotation to the upper edge under both Always policies, closes Rotate and undoes the rotation"
)]
#[given("reopened Rotate retains both Always policies")]
#[when("only dimensional relaxation is set to If No Equation")]
#[when("individual keys enter 15 and Apply is clicked")]
#[then("Rotate returns to geometry selection without a question or error")]
#[then("the upper edge has the sloping result")]
#[then("no equation-linked conditional contrast is claimed")]
#[given("the diagonal is selected in Rotate and the command is requesting a center")]
#[when("Precise Input is enabled and Absolute selected and Reset to Origin clicked")]
#[when("individual keys replace X and Y with zero and Return is pressed")]
#[then("the toolbar retains X 0 and Y 0 while Angle remains blank and Apply disabled")]
#[when("the toolbar settings menu is opened")]
#[then("Pin Mini-Toolbar Position and Auto Fade and Close are listed")]
#[when("Close is chosen")]
#[then("the toolbar disappears and Angle entry with enabled Apply is exposed")]
#[then("Precise Input remains checked in this reference")]
#[given("the user opens Rotate, selects the diagonal and requests a rotation center")]
#[given("the user enables Precise Input, selects Absolute and resets to the sketch origin")]
#[given("the user enters X 0 and Y 0, presses Return and closes the mini-toolbar")]
#[given("Angle entry is exposed")]
#[then("Angle clears and the displaced steeper line replaces the original diagonal position")]
#[then("the horizontal reference remains")]
#[then("the diagonal returns to its prior visible position")]
#[given("Rotate is open with its three checkboxes unchecked")]
#[when("Optimize for Single Selection is enabled and the ellipse is selected")]
#[then("selection automatically advances to Center Point")]
#[when("Escape is pressed before choosing a center")]
#[then("the ellipse remains in its previous visible location")]
fn rect_r_step_14(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "rect_r:14");
}

#[given(
    regex = r#"^`(fixtures/cad/region-properties/[^`]+\.opd)` is open with Sketch1 being edited$"#
)]
#[given(
    regex = r#"^a writable copy of `(fixtures/cad/(?:rotate|stretch|rectangle-two-point)/[^`]+\.opd)` is open with Sketch1 being edited$"#
)]
fn rect_r_step_15(world: &mut BddWorld, _a0: String) {
    driver::verify_sketch_live(world, "rect_r:15");
}
