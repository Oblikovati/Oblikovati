// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`pattern_p_q_2`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary and leaves Include Geometry active"
)]
#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y and selects the large circle as Boundary"
)]
#[given("a circular Boundary is selected with Include Geometry active")]
#[given("counts are 4 and 2 with both spacings 10 mm and the circular Boundary selected")]
#[when("Include using occurrence base points is selected")]
#[then("Occurrence Base Point becomes active and OK is disabled")]
#[then("the base-point selector is required and OK is unavailable")]
#[when("the seed circle center is selected")]
#[when("the seed center is selected")]
#[then("occurrence point markers appear and OK becomes enabled")]
#[then("green occurrence point markers appear and OK becomes available")]
#[when("Include Geometry is selected")]
#[then("the sampled lower-row third-column circle is red dashed")]
#[then("the sampled lower-row third-column circle becomes red dashed")]
#[then("that sampled circle is continuous")]
#[then("the other outside positions remain red dashed")]
#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, selects Include Centroids, enables Associative and disables Fitted"
)]
#[given("Include Centroids is selected with Associative checked and Fitted unchecked")]
#[when("OK is clicked and the browser pattern is reopened using Edit Pattern")]
#[when("OK is clicked and Edit Pattern is reopened")]
#[when("OK is clicked and Edit Pattern reopened")]
#[then("counts 4 ul and 2 ul and both spacings 10.000 mm are retained")]
#[then("the circular boundary is shaded and Include Centroids remains selected")]
#[then(
    "the preview shows six continuous small-circle positions including the seed and two red dashed positions"
)]
#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Centroids, and reopens the pattern editor"
)]
#[given("the accepted centroid-filtered pattern is open in Edit Pattern")]
#[when("Include Geometry is selected and OK is clicked")]
#[then("that circle returns to a continuous outline")]
#[then("its dashed outline returns and the pattern browser entry remains")]
#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Geometry, and reopens the pattern editor"
)]
#[given("Edit Pattern shows Include Geometry with counts 4 ul and 2 ul and spacings 10.000 mm")]
#[when("OK remains disabled after the point-targeting attempts")]
#[when("F8 is pressed")]
#[then("the pattern editor closes and constraint glyphs are shown with Ready status")]
#[then("Include Geometry remains selected with the prior counts and spacings")]
#[given(
    "the user creates and accepts an associative non-fitted 4-by-2 pattern of the small circle with both spacings 10 mm, selects the large circle as Boundary with Include Geometry, and closes the editor, creates a sketch point inside that boundary and reopens the pattern editor"
)]
#[given("Point creation has placed a point inside the circular boundary")]
#[given("Edit Pattern is reopened")]
#[when("occurrence-base-point inclusion is selected and that point target is clicked")]
#[then("the point selector remains active and OK remains disabled")]
fn pattern_p_q_step_9(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:9");
}

#[then("the uncommitted editor closes")]
#[given(
    "a sketch with an independent seed circle and two eligible perpendicular straight direction references"
)]
#[given("the small independent circle and a separate straight direction reference are available")]
#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2"
)]
#[given("the pattern dialog is open with the circle and both direction references selected")]
#[when("the user set Direction 1 count 3 at 10 mm and reverse its direction")]
#[when("the user set Direction 2 count 2 at 5 mm")]
#[when("the user retain Associative checked and Fitted unchecked and accept")]
#[then("six visible circles including the seed and annotations 10 and 5 appear")]
#[then("the browser contains a rectangular pattern entry")]
#[given(
    "the user opens Rectangular Pattern, selects the circle and horizontal Direction 1, and sets count 2 and spacing 10 mm"
)]
#[given("the user have selected a seed circle and Direction 1 with count 2 and spacing 10 mm")]
#[when("the user replace Direction 1 count with zero and leave the field")]
#[then("the count text is red and additional preview circles disappear")]
#[when("the user dismiss the modal")]
#[then("the pattern dialog remains open with invalid count selected")]
#[when("the user replace that selection with 3")]
#[then("a valid three-occurrence preview returns without reselecting the seed or direction")]
#[given(
    regex = r#"^the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at spacings 10 and 5 mm(?: with Associative on and Fitted off,)? and accepts the pattern(?: in this session)?$"#
)]
#[given("the associative three by two pattern is committed with spacing 10 mm and 5 mm")]
#[given("the accepted circle pattern shows six circles and its browser pattern entry")]
#[given("the recorded rectangular pattern has Direction 1 count 3 at spacing 10 mm")]
#[given("Direction 2 has count 2 at spacing 5 mm")]
#[when("the user right-click its browser entry and choose Edit Pattern")]
#[then("the retained counts and spacing appear")]
#[when("the user change Direction 1 count to 4 and leave the field")]
#[then("the committed six-circle pattern and its browser entry remain")]
#[then("the pattern entry and five copied circles disappear")]
#[then("the pattern entry and six circles including the seed return")]
#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at distances 10 and 5 mm, enables Associative and leaves Fitted off"
)]
#[given("the selected seed has counts 3 and 2 and entered distances 10 mm and 5 mm")]
#[given("Associative is checked and Fitted is unchecked")]
#[when("the user enable Fitted")]
#[then("first-direction preview positions redistribute over the entered total span")]
#[then("the entered counts and distances remain unchanged")]
#[when("the user activate Suppress and select an additional preview occurrence")]
#[then("that occurrence is represented by a suppressed outline")]
#[then("that occurrence remains suppressed at its redistributed position")]
#[when("the user select its suppressed outline again")]
#[then("its continuous preview returns")]
fn pattern_p_q_step_10(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:10");
}

#[when("the user open Edit Pattern and replace Direction 1 count with 4")]
#[then("the preview includes an additional column")]
#[then("the edit dialog closes")]
#[then("Direction 1 count is 4 ul and spacing is 10 mm")]
#[then("Direction 2 count is 2 ul and spacing is 5 mm")]
#[then("the accepted pattern remains in the sketch")]
#[when("Rectangular Pattern is opened and the circle is selected as geometry")]
#[then("both direction count and spacing columns are disabled and OK is unavailable")]
#[when("the straight segment is selected as Direction 1")]
#[then("Direction 1 is enabled with count 2 and spacing 10 mm")]
#[then("one additional circle is previewed and OK is available")]
#[then("Direction 2 remains unset with its fields disabled")]
#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, finishes the sketch, saves and closes the working native document"
)]
#[given("a document with the edited pattern has been saved and closed")]
#[when("the user reopen the document from disk and edit its sketch")]
#[then(
    "the editor shows Direction 1 count 4 ul and spacing 10 mm; Direction 2 count 2 ul and spacing 5 mm; Associative checked and Fitted unchecked"
)]
#[then("the preview shows the four by two circle preview")]
#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm and reopens its editor"
)]
#[given("the rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
#[given("a rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
#[when("the user replace Direction 1 spacing with 0")]
#[then("the spacing field is red and additional preview circles disappear")]
#[when("the user dismiss the modal and replace the selected invalid value with 5")]
#[then("the field is black and a closer-spaced preview returns without reselection")]
#[when("the user click Cancel and reopen Edit Pattern")]
#[then("Direction 1 spacing remains 10 mm and count remains 4 ul")]
#[then("Direction 2 spacing remains 5 mm and count remains 2 ul")]
#[when("the user replace Direction 1 count with 1")]
#[then("the count stays black and extra columns disappear from the preview")]
#[then("the dialog closes without a validation message")]
#[then("the pattern entry remains with a single visible column of two circles")]
#[then("Direction 1 displays 2 and previews another column")]
#[when("the user cancel that inspection and undo the count-one edit")]
#[then("Direction 1 displays 4 ul and Direction 2 displays 2 ul")]
#[then("the spacing fields remain 10 mm and 5 mm")]
#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm"
)]
#[given("an associative four-by-two pattern at spacing 10 and 5 millimeters")]
#[given("an associative four-by-two rectangular pattern at spacing 10 and 5 millimeters")]
#[given("Fitted is unchecked")]
#[when("the user edit the pattern and activate Suppress")]
fn pattern_p_q_step_11(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:11");
}

#[when("the user zoom in and click the lower-left circle boundary")]
#[then("that occurrence has a dashed preview outline")]
#[then("the editor closes and that occurrence remains dashed")]
#[then("the same location has a retained dashed outline")]
#[then("the counts and spacings remain unchanged")]
#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, opens its editor, suppresses a non-seed lower-left occurrence, accepts and reopens the editor"
)]
#[given("the reopened pattern editor shows a dashed occurrence")]
#[when("the user click that occurrence boundary")]
#[then("the editor closes and the circle is continuous at that location")]
#[then("the browser pattern remains and Ready returns")]
#[when("the user open Edit Pattern and clear Associative")]
#[then("the editor closes and the rectangular pattern browser entry disappears")]
#[then("the sampled circles remain visible and Ready returns")]
#[then("the rectangular pattern browser entry returns and Ready returns")]
#[then("counts 4 and 2 and spacings 10 and 5 millimeters are retained")]
#[then("Associative is checked and Fitted is unchecked")]
#[then("the restored pattern remains")]
#[given(
    "the user opens Rectangular Pattern, selects the seed circle as Geometry and the horizontal line as Direction 1"
)]
#[given("a free circle and a horizontal Direction 1 reference in the fixture sketch")]
#[when("Direction 1 count is left at 2 and spacing is entered as 50")]
#[when("Direction 2 is left unset")]
#[when("expanded options show Fitted unchecked")]
#[when("Associative is cleared before OK is clicked")]
#[then("the dialog closes and one copied circle appears to the right of the seed")]
#[then("no spacing annotation is visible for this creation")]
#[given(
    "the user starts Line with Construction enabled, cancels a pointer-defined trial without accepting a segment, restarts Line and selects a start point"
)]
#[given("the first pointer-defined line trial left no retained segment")]
#[when("Line receives length 20 then Tab then angle 60 then Return")]
#[when("Escape ends the chain")]
#[then("the dashed line and numeric annotations remain")]
#[given(
    "the user opens Rectangular Pattern, selects the construction line as Geometry and the independent horizontal line as Direction 1"
)]
#[given("a fresh line-pattern preview has a horizontal direction")]
#[when("the user click inside the candidate regions")]
#[when("the circle outline and rectangle outline are clicked")]
#[then("both boundary regions are shaded")]
#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern for the construction line and selects occurrence-base-point inclusion"
)]
#[given("the fresh preview uses occurrence-base-point inclusion")]
#[when("the user attempt endpoint selection, click OK and press Return")]
#[then("the panel remains open")]
#[then("no Pattern4 is created and the numeric seed remains")]
fn pattern_p_q_step_12(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:12");
}

#[given(
    "the user creates and accepts three separate rectangular patterns from the existing independent circle and direction references to establish Pattern1 through Pattern3, then opens a fresh pattern and selects the construction line and independent horizontal direction"
)]
#[given("the numeric line and horizontal direction are selected")]
#[when("the rectangle outline is selected with default Include Geometry")]
#[then("Sketch Rectangular Pattern4 appears in the browser")]
#[then("reopening shows count 2 ul and spacing 10,000 mm")]
#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4 and reopens its editor"
)]
#[given("Pattern4 accepts seed-start occurrence-base-point inclusion")]
#[given("reopening retains its green start-point markers")]
#[when("the base-point selector is activated and the opposite yellow endpoint is chosen")]
#[when("the edit is accepted and reopened")]
#[then("occurrence-base-point inclusion remains selected")]
#[then("the preview retains the red dashed excluded occurrence")]
#[then("occurrence-base-point inclusion and the excluded occurrence preview remain")]
#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, reopens its editor, changes the base point to the seed end, accepts and reopens it"
)]
#[given("reopened Pattern4 retains its rectangular boundary")]
#[when("boundary selection adds the separate circular outline")]
#[then("the panel closes with Pattern4 retained")]
#[given(
    "the user creates three unrelated rectangular patterns from the separate prior seed, then creates Pattern4 from the 20 mm construction line along the horizontal reference with count 2, spacing 10 mm, the rectangle as Boundary and seed-start occurrence-base-point inclusion, accepts Pattern4, changes the base point to the seed end, accepts both the rectangle and circle as boundaries, then saves and closes the working native document"
)]
#[given("Pattern4 has accepted both circular and rectangular boundary regions")]
#[given("occurrence-base-point inclusion uses the opposite seed endpoint")]
#[when("the sketch is finished and the part is saved and closed by its tab button")]
#[when("the part is reopened from disk and the saved sketch is edited")]
#[when("Pattern4 is reopened")]
#[then("count is 2 ul and distance is 10,000 mm")]
#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, accepts it and reopens Pattern2"
)]
#[given("the recorded fitted circle pattern has count 3 and distance 100 mm")]
#[when("its count is replaced by 2.5 and the field is left")]
#[then("the count remains black and the three-circle preview widens")]
#[then(
    "the editor closes without a warning and the accepted circle positions differ from that preview"
)]
#[when("Edit Pattern is reopened")]
#[then("count 2,5 ul and distance 100.000 mm remain shown")]
#[then("count 2,5 ul and distance 100.000 mm are retained")]
#[then("the wider edit preview returns")]
#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm and reopens Pattern2"
)]
#[given("the reopened pattern with retained fractional count")]
#[when("count -2 is entered and the field left")]
#[then("the count is red and additional preview circles disappear")]
#[when("the modal is dismissed and selected count replaced by 3")]
#[then("the three-circle preview returns without reselecting the seed or direction")]
#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the range warning and recovers the selected count to 3"
)]
fn pattern_p_q_step_13(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:13");
}

#[given("recovered pending count 3 with Fitted enabled")]
#[when("distance -10 is entered and OK clicked")]
#[then("the field is red and an out-of-range modal appears")]
#[then("the same out-of-range modal appears")]
#[when("that modal is dismissed and Fitted cleared")]
#[then("the overlapping preview redistributes while -10 remains red")]
#[when("OK is clicked again")]
#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, enters count minus 2, dismisses the warning, recovers count 3, enters distance minus 10, dismisses its warning, disables Fitted and triggers the warning again"
)]
#[given("the rejected negative spacing trial with pending count 3 and Fitted cleared")]
#[when("its warning is dismissed and Cancel clicked")]
#[when("Edit Pattern is reopened and options expanded")]
#[then("the accepted three-circle layout returns")]
#[given(
    "the user creates Pattern1 from the direction line, then creates associative fitted Pattern2 from the circle along Z with count 2.5 and distance 100 mm, reopens Pattern2, attempts the negative count and distance edits, cancels them and closes the editor"
)]
#[given("count 2.5 has been accepted and the later negative trials cancelled")]
#[given("the pattern editor is closed")]
#[given(
    "the user creates an associative non-fitted circle pattern with count 4 and spacing 10 mm along Z, and count 2 and spacing 5 mm in the negative Y direction"
)]
#[given("the recorded circle-pattern fixture has counts 4 and 2 at spacings 10 mm and 5 mm")]
#[when("the user measure the top-left circle curve and the adjacent top-row occurrence point")]
#[then("Measure reports Center Distance 10.000 mm")]
#[then("the selected point has the same X and Y as the circle center and Z differs by 10 mm")]
#[when(
    "the user start a fresh Measure session and select the top-left and lower-left circle curves"
)]
#[then("Measure reports Center Distance 5.000 mm")]
#[then("both circles have displayed diameter 1.809 mm")]
#[then("their center Y coordinates are 23.101 and 18.101 mm with equal X and Z")]
#[given(
    regex = r#"^the user creates and accepts a nonassociative two-occurrence circle pattern along Z with spacing 50 mm(?: in this session)?$"#
)]
#[given("the fresh nonassociative creation is accepted")]
#[given("the fresh nonassociative pattern is accepted and the seed and copy are visible")]
#[when("Measure selects the seed center and copied center as Points")]
#[then("Minimum Distance displays 50.000 mm")]
#[then("displayed delta magnitudes are X 0.000, Y 0.000 and Z 50.000 mm")]
#[then("both point positions have Y -14.895 mm")]
#[when("Escape clears selection and Control+Z is pressed")]
#[then("the copied circle disappears and the seed remains")]
#[then("the copied circle returns at its prior visible position")]
#[given(
    "the user creates an initial rectangular pattern from the direction line, then starts a second pattern of the circle along Z with count 3, distance 100 mm and Fitted off"
)]
#[given("a circle seed and horizontal direction reference")]
#[given("Direction 1 has count 3 and distance 100 mm with Fitted cleared")]
#[when("Fitted is selected")]
#[then("the middle and last preview occurrences move closer to the seed")]
#[then("the former middle position becomes the last preview position")]
fn pattern_p_q_step_14(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:14");
}

#[then("the dialog closes and three circles remain visible")]
#[then("Sketch Rectangular Pattern2 appears in the browser")]
#[given(
    regex = r#"^the user creates an initial rectangular pattern from the direction line, then creates and accepts (?:a|an associative) three-occurrence fitted circle pattern along Z with total span 100 mm$"#
)]
#[given("the accepted three-occurrence Fitted pattern with entered distance 100 mm")]
#[given("the accepted measured Fitted pattern")]
#[when("Measure selects the seed center and middle center")]
#[when("Measure selects the seed and middle center Points")]
#[then("Minimum Distance is 50.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 50.000 mm with Delta X and Y zero")]
#[when("Measure is restarted and selects the seed center and final center")]
#[when("Measure is restarted and selects seed and last center Points")]
#[then("Minimum Distance is 100.000 mm and Delta X and Y are zero")]
#[then("Minimum Distance is 100.000 mm with Delta X and Y zero")]
#[when("Edit Pattern is opened and options expanded")]
#[then("Direction 1 shows 3 ul and 100.000 mm")]
#[then("Associative and Fitted remain checked")]
#[then("the dialog closes with the accepted circles visible")]
#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, retaining both patterns in the active sketch"
)]
#[given("the recorded sketch contains the fitted and base-point patterns")]
#[when("Finish Sketch and Save are invoked")]
#[then("Save As opens with a proposed filename")]
#[when("Save is clicked and replacement of the backed-up fixture is confirmed")]
#[then("the save dialogs close and the document tab displays the saved name")]
#[when("the document-window Close button is clicked")]
#[then("the MCAD Software Home appears")]
#[when("the saved part Recent row is selected and Open Selected clicked")]
#[then("the document opens and the saved sketch can be edited")]
#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, finishes the sketch, saves and closes the working native document, reopens it and edits Sketch1"
)]
#[given("the fixture has been saved, closed and reopened")]
#[when("Pattern2 Edit Pattern is opened and options expanded")]
#[then("Direction 1 shows count 3 ul and distance 100.000 mm")]
#[then("Direction 2 fields remain disabled with no direction selected")]
#[then("the dialog closes and three large circles remain visible")]
#[when("Pattern3 Edit Pattern is opened and options expanded")]
#[then("Include using occurrence base points remains selected")]
#[then("the lower circle boundary is shaded with six occurrence center markers visible")]
#[then("Associative remains checked and Fitted remains cleared")]
#[then("the dialog closes with the six small circles visible")]
#[given(
    "the user opens Rectangular Pattern and selects the small seed circle, horizontal direction and lower circular Boundary"
)]
#[given("the later separate circle seed and boundary in clear lower canvas")]
fn pattern_p_q_step_15(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:15");
}

#[when("the horizontal reference is used for Direction 1 with count 6 and spacing 11 mm")]
#[when("the seed center is selected for occurrence-base-point inclusion")]
#[when("OK is clicked with Associative checked and Fitted cleared")]
#[then("a pattern entry and six small circles including the seed appear")]
#[when("creation is undone and redone after a cancelled inspection")]
#[then("its five added circles and browser entry disappear and return")]
#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary"
)]
#[given("the fresh circle seed with Direction 1 and a closed circle boundary selected")]
#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary, chooses occurrence-base-point inclusion and selects the seed center"
)]
#[given("six occurrences at 11 mm with a circle boundary and seed-center base point")]
#[given("the count-six base-point preview with Associative on and Fitted off")]
#[then("the final circle is red and dashed where it crosses the boundary")]
#[when("Include using occurrence base points is restored")]
#[then("the final circle is continuous and the center markers return")]
#[then("count 6 ul and distance 11.000 mm are shown")]
#[then("count 6 ul, distance 11.000 mm and base-point inclusion remain shown")]
#[then("Direction 1 shows count 6 ul and distance 11.000 mm")]
#[then("Include using occurrence base points remains selected with the lower boundary shaded")]
#[then("six occurrence point markers are visible")]
#[given(
    "the user opens Rectangular Pattern, selects the small seed circle and horizontal direction, sets count 6 and spacing 11 mm with Associative on and Fitted off, and selects the lower circle as Boundary, chooses occurrence-base-point inclusion, selects the seed center, accepts the pattern and reopens its editor"
)]
#[given("the reopened base-point pattern")]
#[when("the selected boundary is activated and its outline clicked")]
#[then("the lower boundary remains shaded")]
#[when("Boundary is activated and the earlier upper circle outline clicked")]
#[then("both circles appear shaded")]
#[then("the dialog closes without accepting that selection trial")]
#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, reopens Pattern3, previews adding the upper circular boundary and cancels the edit"
)]
#[given("the accepted six-occurrence base-point pattern after the cancelled edit")]
#[then("Pattern3 and five additional circles disappear while the seed and boundary remain")]
#[then("Pattern3 and six small circles including the seed return")]
#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction, then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, reopens Pattern3, previews adding the upper circular boundary, cancels the edit, then undoes and redoes the creation"
)]
#[given(
    "the additional upper-circle boundary selection was cancelled before creation Undo and Redo"
)]
#[when("Pattern3 is reopened")]
#[then("only its original lower boundary is shaded")]
#[when("Boundary is activated and the canvas context menu opened")]
#[then("the menu offers Cancel, OK, Home View, Continue, Previous View and How To")]
#[then("Cancel OK Home View Continue Previous View and How To are visible")]
#[when("Continue is chosen")]
#[when("Continue is clicked")]
#[then("the menu closes and the dialog retains its shaded boundary")]
fn pattern_p_q_step_16(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:16");
}
