// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`pattern_p_q_3`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the menu closes with the selected boundary still shaded")]
#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, accepts it and reopens Pattern3"
)]
#[given("Pattern3 has six one-direction occurrences at spacing 11 mm with a circular boundary")]
#[when("the Direction 1 Symmetric control is enabled")]
#[then("its preview extends to both sides of the seed without changing count or spacing")]
#[then("one left occurrence is red and dashed while five are continuous")]
#[then("the earlier one-excluded five-included preview returns")]
#[when("OK is clicked then Undo and Redo are used")]
#[then("the prior one-sided layout and accepted symmetric layout return in sequence")]
#[then("Symmetric remains selected with count 6 ul and spacing 11.000 mm")]
#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, accepts and reopens Pattern3"
)]
#[given("the reopened six-occurrence symmetric Direction 1")]
#[given("Direction 1 is symmetric with count 6 and spacing 11 mm")]
#[when("Direction 1 Reverse is clicked")]
#[when("Reverse is clicked again")]
#[then("the preview extent shifts and two left positions become red and dashed")]
#[then("four positions remain continuous")]
#[when("an oblique line is selected for Direction 2 and its count changed to 3")]
#[when("Direction 2 Symmetric is enabled at spacing 10 mm")]
#[then("preview rows appear above and below the seed row")]
#[when("options are expanded")]
#[then("both Symmetric controls remain selected")]
#[then("counts 6 ul and 3 ul and spacing 11.000 mm and 10.000 mm are retained")]
#[then("occurrence-base-point inclusion and the circular boundary remain shown")]
#[given(
    "the user creates Pattern1 and Pattern2 from the two separate upper seed circles, then creates Pattern3 from the central seed with the horizontal direction, count 6, spacing 11 mm, Associative on, Fitted off, circular Boundary and seed-center occurrence-base-point inclusion, enables Direction 1 Symmetric, adds the oblique line as Direction 2 with count 3, spacing 10 mm and Symmetric enabled, accepts and reopens Pattern3"
)]
#[given("the reopened accepted two-direction symmetric pattern with Direction 2 count 3")]
#[given("the retained two-direction symmetric Pattern3 with its circular boundary")]
#[when("Direction 2 Reverse is clicked")]
#[then("no visible change to the three-row positions is established")]
#[then("the editor closes with the accepted symmetric pattern still present")]
#[when("Boundary is activated and the selected region interior clicked")]
#[then("the circular region remains shaded")]
#[when("the canvas context menu is opened")]
#[then("no Clear Selection entry is visible")]
#[when(
    "the user invoke Perpendicular and select the lower fixed line followed by the ellipse boundary"
)]
#[when("the user invoke Perpendicular and select the fixed line then ellipse boundary")]
#[when("the user invoke Perpendicular and select the line then ellipse again")]
#[then("the ellipse rotates and paired Perpendicular glyphs appear")]
#[then("the fixed line remains visibly in place")]
#[then("the command requests its first line or ellipse axis again")]
fn pattern_p_q_step_17(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:17");
}

#[then("Ready returns with the accepted relation retained")]
#[then("Ready returns and the accepted relation remains")]
#[then("the accepted major-axis relation remains")]
#[when("the user undo and redo its creation")]
#[then("four message-frequency choices are visible with Always show this message selected")]
#[when("the user leave that option unchanged and click Cancel then press Escape")]
#[when("the user right-click the isolated glyph beside the line")]
#[then("the line and ellipse highlight blue and both corresponding glyphs highlight red")]
#[then("both Perpendicular glyphs disappear without visible geometry displacement")]
#[when("the user undo and redo removal")]
#[given("`fixtures/cad/perpendicular/related-lines.opd` is open with Sketch1 being edited")]
#[given("two free line segments are initially nonperpendicular")]
#[when("the user invoke Perpendicular and select both line interiors")]
#[then("the first line rotates and paired Perpendicular glyphs appear")]
#[when("the user invoke Perpendicular and select only the upper line")]
#[then("the selected upper line is highlighted blue")]
#[then("both original slopes remain unchanged")]
#[given("the two lines have a retained Perpendicular relation")]
#[when("the user move Measure aside and select both curves")]
#[then("Measure reports an angle of 90.00 degrees and minimum distance of 48.240 mm")]
#[given("the user applies Parallel to the upper then lower line and exits the command")]
#[when("the user invoke Perpendicular and select both segments")]
#[then("Create Constraint reports that the sketch would be over-constrained")]
#[when("the user click Cancel and press Escape")]
#[then("the parallel geometry remains visible")]
#[when("the user undo the preceding Parallel transaction")]
#[then("both independent segment slopes return")]
#[when("the user invoke Perpendicular, select the first then second segment and press Escape")]
#[then("the relation commits and both lengths remain 16.570 mm and 17.120 mm")]
#[when("the user open Measure and select both curves")]
#[when("the user reopen Measure and select both curves")]
#[when("the user close Measure and undo Perpendicular once")]
#[then("the angle is 18.71 degrees")]
#[when("the user close Measure and redo Perpendicular once")]
#[then("the angle is 90.00 degrees and the committed placement returns")]
#[given("both independent nonperpendicular lines have Fix relations")]
#[when("the user invoke Perpendicular and select their visible interiors")]
#[then("Perpendicular requests its first line or ellipse axis again")]
#[then("Ready returns and both lines remain in place")]
#[given("Sketch2 is being edited on a fixed plane coincident with the top planar face")]
fn pattern_p_q_step_18(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:18");
}

#[given("the saved 3D sketch point at (-20, -12.5, 20) mm on that face is visible")]
#[when("the user clicks the point's viewport location")]
#[when("presses Escape")]
#[then("the pick cue closes")]
#[then("the placed sketch point remains visible at the shared viewport location")]
#[given("a writable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open for sketch editing")]
#[given("the user places a standalone point with Center Point enabled and ends Point placement")]
#[given(
    "the user places a standalone center point, ends Point placement, and converts it to a regular point"
)]
#[given(
    "the user creates a rectangle with geometric constraints and a separate standalone center point"
)]
#[given(
    "the user creates a rectangle with visible geometric constraint glyphs and a separate regular point"
)]
#[given("no sketch command is active and the regular point is selected")]
#[when("the user right-clicks the regular point marker")]
#[then("the marking menu shows Center Point checked and offers Finish 2D Sketch")]
#[then("the marking menu again shows Center Point checked")]
#[then("the marking menu offers Center Point without a check mark and offers Finish 2D Sketch")]
#[then("the marking menu again offers Center Point without a check mark")]
#[then("the center-point cross remains selected in blue")]
#[then("the point remains selected as a blue dot")]
#[then("the point is no longer selected in blue")]
#[then("the regular point is no longer selected in blue")]
#[then("the general sketch marking menu offers Create Line and Finish 2D Sketch")]
#[then("the point-specific checked Center Point action is absent")]
#[then("the point-specific Center Point action is absent")]
#[then("the point and rectangle remain in place")]
#[given("Center Point is enabled in Format")]
#[given("the user enables Center Point and starts Point in center-point mode")]
#[given("the user starts Point in center-point mode")]
#[when("the user starts Point in center-point mode")]
#[given("the user starts Point")]
#[when("the user press Escape without placing a point")]
#[then("no new point marker is visible")]
#[then("the menu closes and Ready remains displayed")]
#[when("I press Escape twice without clicking the canvas")]
#[when("the user press Escape twice without clicking the canvas")]
#[when("the user right-click empty canvas to inspect the refreshed state")]
#[when("I right-click empty canvas to inspect state")]
#[when("the user right-click empty canvas to inspect state")]
#[then("Ready is displayed and the menu offers Repeat Point, Center Point")]
#[then("the status is Ready and the menu offers Repeat Point, Center Point")]
#[then("no new point marker is retained")]
fn pattern_p_q_step_19(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:19");
}

#[then("the Ready-state menu closes")]
#[when("the user starts Point and places one center point")]
#[then("the center-point cross remains visible")]
#[then("the point cross disappears")]
#[then("the point cross returns at its prior visible location")]
#[given("the Format Center Point toggle is off")]
#[when("I invoke Point")]
#[when("the user invoke Point")]
#[then("the prompt is Select Sketch Point")]
#[when("I click two separate canvas positions")]
#[when("the user click two separate canvas positions")]
#[then("both dot-style markers appear")]
#[then("Point remains available after each placement")]
#[then("Ready is displayed with both point markers retained")]
#[given("the first regular point is the conversion target and the second is the unchanged point")]
#[when("the user right-click the first point and choose Center Point")]
#[when("I right-click the first point and choose Center Point")]
#[then("its selected marker is a cross")]
#[then("the point is a Center Point again")]
#[then("reopening its context menu shows Center Point checked")]
#[when("the user choose Center Point again")]
#[when("I choose Center Point again")]
#[then("the first point returns to a dot marker")]
#[then("the point returns to its dot marker")]
#[then("the separate point retains its dot marker at its displayed location")]
#[given("the user has converted the first regular point to Center Point")]
#[when("the user reopen the point context menu")]
#[when("I reopen the point context menu")]
#[then("Center Point is checked")]
#[given("no geometry is selected and Center Point is enabled in Format")]
#[then("the prompt is Select center point")]
#[when("I click empty canvas and press Escape")]
#[when("the user click empty canvas and press Escape")]
#[then("a center point remains at that location")]
#[then("existing regular points retain their dot-style type")]
#[when("the user clicks the same sketch location twice and presses Escape")]
#[when("the user click the same canvas location twice and press Escape")]
#[then("no validation dialog appears")]
#[when("the user open Select Other at the overlapping location and expand its candidate list")]
#[then("the list contains two point candidates")]
fn pattern_p_q_step_20(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:20");
}

#[when("the user expand the Create panel")]
#[then("Precise Input is available")]
#[given("`fixtures/cad/points-import/three-points.xlsx` is available as a local workbook")]
#[given("an editable sketch and a two-column numeric spreadsheet without headers")]
#[given("the spreadsheet rows are (0, 0), (10, 0) and (10, 5)")]
#[when("the user open Points, select the spreadsheet and accept Create points")]
#[then("three point markers appear in an L-shaped arrangement")]
#[given("the user opens Points, selects the workbook and opens File Open Options")]
#[given("File Open Options initially has Create points selected")]
#[when("the user select Create lines and then Create spline")]
#[then("only the chosen radio option is selected")]
#[when("the user cancel Options and reopen it")]
#[then("Create points is selected again")]
#[then("no imported geometry has been created")]
#[given("the recorded initial sketch")]
#[when("the user open Points and cancel file selection")]
#[then("the sketch returns to Ready without visible new imported points")]
#[given("the user imports the three-row workbook with Create points in this session")]
#[given("a committed point import")]
#[then("the visible imported point markers disappear and return")]
#[given(
    "a Coordinates worksheet contains numeric rows (0, 0), (10, 0) and (10, 5) without headers"
)]
#[given("the recorded sketch status is 237 dimensions needed")]
#[when("the user select the workbook using a Windows path and accept Create points")]
#[then("Open closes and the sketch returns to Ready without an error dialog")]
#[then("three blue point markers appear in the recorded L arrangement")]
#[then("the sketch status displays 243 dimensions needed")]
#[when("the user undo the import")]
#[then("the imported markers disappear and status returns to 237")]
#[then("the imported markers and 243 status return")]
#[given(
    "the user stages a writable copy of the workbook at a Windows temporary path and opens Points with that path entered using a forward slash"
)]
#[given("the recorded Open dialog contains the typed temporary workbook path with a forward slash")]
#[when("the user click Open")]
#[when("the user click Open again")]
#[then("a warning states that the filename is not valid")]
#[when("the user dismiss the warning and replace the slash with a Windows backslash")]
#[then("the retained workbook import proceeds in the recorded fixture")]
#[given(
    "the user opens Points, sets File Open Options to Create points, accepts the option and cancels the file chooser"
)]
#[given("the recorded sketch remains active after intervening feature captures")]
#[when("the user open Points Import and its Options dialog")]
#[then("Create points is selected in the captured state")]
fn pattern_p_q_step_21(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:21");
}

#[when("the user cancel Options")]
#[then("the parent Open dialog remains")]
#[when("the user cancel Open")]
#[then("the sketch returns to Ready without importing a workbook")]
#[given("the user imports that workbook with Create points in this session")]
#[given("the three imported markers from the retained two-column workbook are visible")]
#[when("the user dimension the recorded origin-position and upper reference pair vertically")]
#[then("d74 initially selects 10.0000000 mm")]
#[when("the user accept unchanged and dimension the upper and left Point candidates horizontally")]
#[then("d75 initially selects 5.0000000 mm")]
#[when("the user accept unchanged and exit General Dimension")]
#[then("the sketch displays the 10 and 5 verification annotations")]
#[when("the user perform the four recorded Undo commands")]
#[then("both temporary annotations are absent and imported markers remain")]
#[then("the sketch status returns to 243 dimensions needed")]
#[given("a reference dimension annotation is placed near the expected imported spline region")]
#[given("the user imports the workbook with Create points, then Create lines, then Create spline")]
#[given("the user undoes and redoes the spline import in this session")]
#[when(
    "the user right-clicks the upper curved segment near the dimension annotation at the recorded point (601, 320) in a 1700 by 1012 pixel application window"
)]
#[then("the context menu offers Convert to CV Spline, Fit Method and Insert Point")]
#[then("it also offers curvature, handle, closure and tension commands")]
#[when("the user dismiss the context menu")]
#[then("the selection candidate reads Spline")]
#[then("the candidate changes to Dimension (Sketch3) in this crowded fixture")]
#[when("the user clicks the recorded empty canvas location (1000, 850) in that window")]
#[then("the candidate selector closes without applying a context editing command")]
#[given(
    "the user imports the workbook with Create points, then opens Points again and selects the same workbook"
)]
#[given("the retained workbook is selected from filename history")]
#[given("the retained coordinate workbook is selected from filename history")]
#[when("the user choose Create lines and accept File Open Options")]
#[when("the user reopen Options")]
#[when("the user open Options")]
#[then("Create lines remains selected")]
#[then("the previously accepted Create lines setting is selected")]
#[when("the user accept Options and open the workbook")]
#[then("Open closes without an error window")]
#[then("connecting geometry follows the recorded L near the existing imported points")]
#[then("status changes from 243 to 249 dimensions needed")]
#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a line type definition file"
)]
#[given(
    "the user loads BORDER from the definition file and sets the current format to BORDER, Blue and 3.99 mm with no geometry selected"
)]
fn pattern_p_q_step_22(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:22");
}

#[given("Show Format is enabled")]
#[given(
    "the user imports the workbook with Create points, then imports it again with Create lines"
)]
#[given("the user assigns Dashed and Red to the existing separate line and enables Show Format")]
#[given(
    "the existing line displays its assigned formatting and the sketch shows 249 dimensions needed"
)]
#[when("the user hide Show Format")]
#[when("the user hides Show Format")]
#[then("continuous default-format connecting segments are visible")]
#[then(
    "the existing line uses its default-format display and the connecting segments remain visible"
)]
#[when("the user undoes once")]
#[then("assigned formatting returns and status remains 249")]
#[then(
    "the existing line's assigned formatting returns and the sketch still shows 249 dimensions needed"
)]
#[then("the added connecting geometry disappears and status returns to 243")]
#[then(
    "the imported connecting geometry disappears and the sketch returns to 243 dimensions needed"
)]
#[then("the original imported point markers remain")]
#[then("the imported point markers remain")]
#[then("the connecting geometry returns and status displays 249")]
#[then("the connecting geometry returns and the sketch shows 249 dimensions needed")]
#[given(
    "the user imports the workbook with Create points, then imports it again with Create lines, and opens Points again with the workbook selected"
)]
#[given("the recorded sketch retains earlier point and line imports at status 249")]
#[when("the user select Create spline, accept Options and open the workbook")]
#[then("a blue curved result appears near the imported L")]
#[then("status displays 255 dimensions needed")]
#[then("that curved result disappears and status returns to 249")]
#[then("the curved result returns and status displays 255")]
#[given("the recorded six-side profile exists")]
#[given("the user edits d36 from 2 mm to 3 mm and accepts the edit in this session")]
#[given("the resized polygon and d36 annotation 3 are present")]
#[given("the isolated six-side polygon has accepted horizontal dimension d37 at 1.1680523 mm")]
#[given("the user invokes General Dimension and opens d37")]
#[given("Edit Dimension d37 has the accepted value 1 mm selected")]
#[given(
    "the user edits d37 from 1.1680523 mm to 1 mm, then reopens it, enters 2 and cancels that replacement in this session"
)]
#[given("the isolated polygon remains at d37 equal to 1 mm after the canceled replacement")]
#[when("the user start General Dimension and select its recorded upper side")]
#[when("the user place the annotation")]
#[when("the user focus the value, select all and enter digit 3")]
#[when("the user press Escape to dismiss the chooser and Escape again to exit")]
#[when("the user dismiss the chooser and exit with Escape")]
#[when("the user right-click at (682, 500) in the overlapping annotation region")]
#[when("the user chooses Dimension Properties")]
#[when("the user click Cancel without changing fields")]
fn pattern_p_q_step_23(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:23");
}

#[when("the user starts General Dimension and clicks the visible right-hand 4 annotation")]
#[when("the user press Escape without entering a replacement")]
#[when("the user click its annotation")]
#[when("the user reopen that annotation")]
#[when("the user press 1 and then Return")]
#[when("the user press 2")]
#[then("Edit Dimension d36 opens with 2.0000000 millimeters")]
#[then("the dialog closes and the polygon visibly enlarges")]
#[then("the side annotation displays 3")]
#[then("Ready returns with the dimension retained")]
#[then("the polygon shrinks and the annotation becomes 2")]
#[then("the dimension remains")]
#[then("the enlarged polygon and annotation 3 return")]
#[then("the owned dialog identifies the selected dimension as d28")]
#[then("its value is displayed disabled as 3.000 millimeters")]
#[then("precision is shown as 0.123 and tolerance type is Default")]
#[then("the upper and lower tolerance value fields are disabled")]
#[then("Edit Dimension identifies d1 and displays selected value 4 millimeters")]
#[then("the edit box closes and the geometry-selection prompt returns")]
#[then("Edit Dimension d37 opens with the existing value selected")]
#[then("the profile visibly becomes smaller and the annotation reads 1")]
#[then("the editor identifies d37 with selected value 1 mm")]
#[then("its field shows 2 without a geometry change")]
#[then("the pending replacement is discarded and the annotation remains 1")]
#[then("Ready returns with the smaller polygon")]
#[then("the larger profile returns with annotation 1.168")]
#[then("the smaller profile returns with annotation 1")]
#[given("polygon dimension d36 and neighboring dimensions d28 and d1 are visible")]
#[given("the application window is 1700 by 1012 pixels")]
#[given(
    "the user creates polygons with side counts 5, 3, 4, 6 and 120 in that order, then reopens Polygon and enters 6"
)]
#[given("Polygon is open with six sides in the recorded fixture")]
#[given("its session history contains the recorded recent side counts")]
#[when("the user open the side-count arrow")]
#[when("the user choose Parameters from the side-count expression menu")]
#[when("the user focus Keyword and enter d then 3 then 6")]
#[when("the user select that Equation cell and press F2")]
#[then("the menu shows Measure, Select Feature Dimension and Parameters")]
#[then("the recent entries are 120, 6, 4, 3 and 5")]
#[then("the menu closes without a selection")]
#[then("the field tooltip identifies Number of Sides")]
fn pattern_p_q_step_24(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:24");
}
