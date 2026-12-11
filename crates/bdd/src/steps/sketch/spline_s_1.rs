// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`spline_s_1`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Scale and selects the circle and its center")]
#[when("factor 2 is entered")]
#[then("a larger circle preview appears at the same visible center")]
#[then("the enlarged circle remains and Scale clears its factor field")]
#[then("Scale closes")]
#[given(
    "separate writable copies of `fixtures/cad/scale/circle.opd` and `fixtures/cad/scale/ellipse.opd`"
)]
#[when("the user applies factor zero to the circle about its center")]
#[when(
    "in separate ellipse trials applies factor one about its center and attempts negative one about the origin"
)]
#[then("zero is accepted with the circle outline absent and reversible history")]
#[then("one is accepted without visible ellipse size or position change")]
#[then("negative one appears red with Apply disabled")]
#[given("Scale is open without selected geometry")]
#[then("Scale closes without an applied scale")]
#[given(
    "the user scales the circle about its center by factor 2 and finishes Scale in the current session"
)]
#[given("an accepted center-based factor-two circle scale")]
#[then("the smaller circle outline returns at the same visible center")]
#[then("the larger circle outline returns")]
#[when("Scale opens in the initial circle fixture")]
#[then("Precise Input and optimization are unchecked and Apply is disabled")]
#[when("the circle and its center are selected")]
#[then("the factor field shows selected zero and Apply is available")]
#[given("the baseline circle is visible")]
#[given("the original-size circle is visible")]
#[when("the user open Scale and turn Precise Input off")]
#[when("the user select the circle and its center as base point")]
#[when("the user enter factor 2")]
#[then("a larger live circle preview is visible")]
#[then("Scale closes and the original-size circle outline returns")]
#[then("the transient point selector is dismissed separately")]
#[given("the user records the baseline circle center")]
#[when("the user repeat center-based Scale with factor 2 and click Apply")]
#[then("the factor field clears and Scale remains open")]
#[then("the enlarged circle remains")]
#[when("the user measure it as a Curve")]
#[then("its diameter is 16.749 mm and radius is 8.375 mm")]
#[then("its circumference is 52.619 mm and angle is 360.00 degrees")]
#[then("its displayed center matches the pre-Scale center")]
#[then("the smaller and larger circle outlines appear respectively")]
#[given("the circle has a diameter of 16.749 mm")]
#[when("the user open Scale and select the circle")]
fn spline_s_step_1(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:1");
}

#[when("the user choose its center as the base point")]
#[when("the user type 0 and click Apply")]
#[then("the factor field clears and source selection resumes")]
#[then("the circle outline remains absent")]
#[then("the circle outline disappears again")]
#[then("the enlarged circle outline returns")]
#[then("the enlarged circle outline returns for subsequent work")]
#[given("Scale opens with Precise Input on and optimization off")]
#[when("optimization is enabled and the ellipse is selected")]
#[then("Scale advances to Base Point and displays its precise X/Y toolbar")]
#[then("Scale Factor stays blank and Apply stays disabled")]
#[when("Escape is pressed before accepting a base point")]
#[then("Scale and its toolbar close and Ready returns")]
#[then("the ellipse retains its prior visible location")]
#[given("Scale has Precise Input and optimized selection enabled")]
#[when("the ellipse and its visible center are selected")]
#[then("the initial factor is selected zero and the ellipse outline is absent in preview")]
#[when("1 is entered")]
#[then("the ellipse preview appears at its original visible size and position")]
#[then("no question or error appears")]
#[then("the factor clears and Apply becomes disabled while Scale stays open")]
#[then("Ready returns with the ellipse visible")]
#[given("Scale is open with the ellipse selected and the origin region chosen as base")]
#[when("minus and 1 are entered separately")]
#[then("Scale Factor shows red negative one and Apply is disabled")]
#[then("the original ellipse outline remains visible")]
#[when("disabled Apply is clicked")]
#[then("the red field remains without a popup or visible commit")]
#[then("Scale closes and Ready returns")]
#[when("the ellipse is selected and the origin region is chosen as base")]
#[then("the preview ellipse is enlarged and its center moves up and right in this view")]
#[when("Apply and then Done are clicked")]
#[then("the enlarged displaced ellipse remains without a question or error")]
#[then("the enlarged displaced ellipse remains")]
#[then("the original visible ellipse size and center return")]
#[then("the original visible ellipse returns")]
#[then("the original visible ellipse size returns")]
#[given("the user opens Scale, enables Precise Input and optimization, and selects the ellipse")]
#[when("0 is entered in X then Tab then 0 in Y then Return")]
#[then("the base is accepted without a question or error")]
fn spline_s_step_2(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:2");
}

#[then("Scale Factor is selected zero and Apply is enabled")]
#[when("factor 2 is entered and Apply then Done are clicked")]
#[given("the user opens Scale and selects the ellipse and its center")]
#[given("the user opens Scale and selects the ellipse and its visible center")]
#[when("2 then slash are entered")]
#[then("the incomplete expression is red and Apply is disabled")]
#[when("the final 2 is entered")]
#[then("2/2 is normal, Apply is enabled and the preview has the original visible size")]
#[when("the factor menu is opened")]
#[then("Measure, Select Feature Dimension, Parameters and recent values are offered")]
#[then("the menu closes while Scale retains 2/2")]
#[then("a tooltip reports factor 1.000 ul and the status requests a dimension reference")]
#[then("the field remains 2/2")]
#[then("Scale closes without a visibly changed ellipse")]
#[when("2 then slash then 1 are entered separately")]
#[then("incomplete 2/ disables Apply and complete 2/1 enables it")]
#[then("the completed expression previews an enlarged ellipse")]
#[then("the factor clears without a question or error and geometry selection resumes")]
#[then("the enlarged ellipse remains")]
#[given("Scale is open before geometry selection")]
#[when("the user choose Parameters from the factor menu")]
#[then("Parameters displays its model parameter table")]
#[then("Scale returns with a blank factor and a dimension-reference instruction")]
#[when("the user click the 25 Â± 1 mm spacing dimension d69 between the two separate lines")]
#[then("the factor contains red d69")]
#[when("the user press slash and click the same dimension")]
#[then("the factor contains black d69/d69")]
#[when("the user click Select and select the ellipse and its center as base")]
#[then("Apply is enabled and the ellipse retains its visible size")]
#[then(
    "an error says the selected geometry could not be scaled and refers to Constraint Settings for Sketch Edit Tools"
)]
#[when("the user cancel the error")]
#[then("Scale returns to geometry selection with a blank factor and disabled Apply")]
#[then("the status returns to Ready with the visible ellipse unchanged")]
#[given(
    "the user opens Scale, enters d69/d69 by selecting the 25 Â± 1 mm spacing dimension twice with a slash between them"
)]
#[given(
    "the user selects the ellipse and its center, attempts Apply and dismisses the scaling error"
)]
#[given("the user closes Scale and reopens it before geometry selection")]
#[when("the user open the factor menu")]
#[then("history includes d69/d69 despite its previous Apply failure")]
#[when("the user choose Select Feature Dimension and click the d69 spacing annotation")]
#[then("the factor stays blank and the status requests a feature followed by a dimension")]
fn spline_s_step_3(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:3");
}

#[when("the user click Sketch Rectangular Pattern1 in the browser")]
#[then("the factor remains blank without a new displayed dimension set")]
#[then("Scale closes while the feature-selection status instruction persists")]
#[given("the user opens Scale with the dimension-governed oblique line visible")]
#[when("the user set dimensional relaxation to If No Equation and geometric breaking to Never")]
#[when("the user select the line and its left endpoint as base and enter 2")]
#[then("the preview shows changed dimension values and driven length 90.169")]
#[then("the retained result shows driven length 86.049")]
#[then("the changed line remains")]
#[given("two horizontal lines are visible above the ellipse")]
#[given("Scale is open with no geometry selected")]
#[given("Scale is open")]
#[when("the user choose Measure from the factor menu")]
#[then("the status bar requests an item to measure without opening a separate window")]
#[when("the user click the upper horizontal line")]
#[then("the factor field contains a red clipped value ending in mm")]
#[when("the user hover the factor field")]
#[then("the warning says Expected [ul] but found [mm]")]
#[then("Scale closes and the status returns to Ready without applying the factor")]
#[given("Sketch1 is hidden and Sketch2 is being edited")]
#[when("the user choose Select Feature Dimension and click inactive hidden Sketch1 in the browser")]
#[then("the factor stays blank and no new dimension set is displayed")]
#[then("Scale closes while the feature-first instruction persists")]
#[given("the isolated 116.334 mm diagonal and horizontal reference are present")]
#[given("Scale opens with optimization on and precise input off")]
#[when("the diagonal and its lower-left endpoint are selected")]
#[when("factor 2 is entered and applied")]
#[when("Done closes Scale")]
#[then("the longer diagonal remains")]
#[then("the longer diagonal returns")]
#[when("Measure selects the diagonal curve and the horizontal reference")]
#[then("their displayed lengths are 232.668 mm and 116.334 mm")]
#[then("their displayed angle is 45.00 degrees")]
#[then("the angle is displayed as 45.00 degrees")]
#[when("Measure closes and Undo is invoked")]
#[then("the shorter diagonal returns")]
#[given("the diagonal is scaled by factor 2 about its lower-left endpoint")]
#[given(
    "the diagonal and horizontal reference are measured and their minimum and maximum distances recorded"
)]
#[given("the part is saved")]
#[when("the part closes through Ctrl+F4 and reopens in the same session")]
fn spline_s_step_4(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:4");
}

#[when("the saved sketch is edited and both curves are measured")]
#[then("the diagonal length is displayed as 232.668 mm")]
#[then("the horizontal length is displayed as 116.334 mm")]
#[then("the displayed minimum and maximum distances match before saving")]
#[given("the user opens Scale with optimization disabled and precise input off")]
#[when("the diagonal and horizontal line are selected")]
#[when("their common scale base is selected at the diagonal endpoint")]
#[then("a geometric constraint removal question appears")]
#[when("the user answers No")]
#[when("keys 0 period and 5 enter factor 0.5")]
#[when("Apply and Done are clicked")]
#[then("both selected lines remain visibly shorter")]
#[then("connected rectangle geometry also changes")]
#[when("Undo and Redo are invoked")]
#[then("the longer and shorter visible results return together respectively")]
#[when("Undo is invoked again")]
#[then("the saved visible geometry returns")]
#[given("Scale has precise input enabled and the diagonal selected")]
#[when("Base Point is selected and the overlapping dialog is moved down")]
#[then("the coordinate menu offers four coordinate modes")]
#[when("Distance and X axis angle is chosen")]
#[then("Distance and Angle fields appear")]
#[when("the reference menu is opened")]
#[then("Relative and Absolute are offered")]
#[when("Absolute then Reset to Origin are clicked")]
#[then("the pending base stage remains active")]
#[when("the settings menu opens")]
#[then("Pin Mini-Toolbar Position Auto Fade and Close are listed")]
#[then("the toolbar hides and Precise Input becomes unchecked")]
#[when("optimization is enabled and Escape is pressed")]
#[then("Scale closes without Apply")]
#[given("Scale expanded options initially show both policies Prompt")]
#[when("both are changed to Never")]
#[when("the upper horizontal line and its left endpoint are selected")]
#[then("the upper line previews a longer rightward span")]
#[then("the gap annotation remains 25 plus or minus 1")]
#[then("the operation is accepted without a question or error and the factor clears")]
#[then("the longer upper line remains")]
#[then("the shorter span and original annotation layout return")]
#[given("Scale is open with the dimension-governed oblique line visible")]
fn spline_s_step_5(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:5");
}

#[when("the user expand settings and set both constraint policies to Never")]
#[when("the user select the oblique line and its left endpoint as base")]
#[when("the user select the dimension-governed line and its left endpoint as base")]
#[when("the user select the line and its left endpoint as base")]
#[then("the preview is displaced and retains the displayed dimension values")]
#[then("no question or error appears and the factor clears")]
#[then("the displaced line remains with approximately its original visible span")]
#[when("the user restore both policies to Prompt and click Done")]
#[when("the user restore Prompt policies and click Done")]
#[then("the displaced result remains")]
#[then("the line and annotations return to their original position")]
#[then("the original line and annotations return")]
#[then("Scale closes and the original line and annotations are restored")]
#[then("the line returns to its original location")]
#[then("the original visible geometry remains")]
#[given(
    "the dimension-governed oblique line with 30 mm and expression-linked 60 mm components is visible"
)]
#[when("the user set both constraint policies to Always")]
#[then("the settled initial zero preview is nearly collapsed")]
#[when("the user enter 2 and click Apply")]
#[then("the factor clears without a question or error")]
#[then("the retained line displays dimensions 60 and 120 and driven length 134.164")]
#[then(
    "the factor clears and the doubled line displays dimensions 60 and 120 and driven length 134.164"
)]
#[then("the 120 annotation no longer shows the former expression marker")]
#[then("the 120 annotation lacks the former expression marker")]
#[then("the doubled result remains")]
#[then("the original line and expression-marked 60 annotation return")]
#[given("Scale uses Prompt for both constraint policies")]
#[then("a question asks whether existing dimensions should be relaxed if necessary")]
#[when("the user answer No")]
#[then("a second question asks whether constraints to other geometry should be removed")]
#[when("the user answer No and replace the selected factor with 2")]
#[then(
    "the factor clears and the displaced result retains the original displayed dimension values"
)]
#[when("the user click Done and undo")]
#[when("the user answer Yes to relaxing dimensions and No to removing geometric constraints")]
#[when("the user replace the selected factor with 2 and click Apply")]
#[given("Scale uses Prompt constraint policies with the dimension-governed line selected")]
#[when(
    "the user choose its left endpoint as base and open the dimensional-question message dropdown"
)]
#[then(
    "four alternatives cover always, once per operation, this session, and permanent suppression"
)]
#[then("the same four alternatives are visible")]
#[when("the user keep Always show this message and answer No to dimensional relaxation")]
fn spline_s_step_6(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:6");
}

#[when("the user open the geometric-question message dropdown")]
#[when("the user keep Always show this message and answer Yes to geometric constraint removal")]
#[given(
    "the user opens Scale, sets both constraint policies to Prompt, and selects the dimension-governed line and its left endpoint as base"
)]
#[given("the dimensional-relaxation question is open with Always show this message selected")]
#[given("the dimensional-relaxation question is open")]
#[when("the user open the dropdown and click Prompt only once per operation")]
#[then("the menu remains open with Always still displayed")]
#[then("the menu closes retaining Always show this message")]
#[when("the user press Down")]
#[when("the user press Up")]
#[then("keyboard focus is on the session-suppression row")]
#[then("focus moves to Always, skipping once per operation")]
#[when("the user answer No to both constraint questions and press Escape before Apply")]
#[when("the user answer No to both questions and cancel before Apply")]
#[when("the user select Do not show this message again this session and answer No")]
#[then("the geometric question still appears with Always selected")]
#[when("the user answer No and cancel Scale before Apply")]
#[when("the user answer No and cancel the preview")]
#[when("the user reopen Scale and select the same line and base")]
#[when("the user return to Sketch and open Scale and select the same line and base")]
#[then("the geometric question appears directly without the dimensional question")]
#[then("no geometry is applied")]
#[when("the user open Tools Application Options Prompts and enter r then e then l in search")]
#[when(
    "the user right-click the dimensional question Prompt cell, choose Always Prompt, and click Apply and Close"
)]
#[when("the user choose Always Prompt and click Apply and Close")]
#[given(
    "the user chooses session suppression on the dimensional question, answers No to both constraint questions and cancels Scale"
)]
#[given("the dimensional question is suppressed for the running session")]
#[then("the matching dimensional question shows response No and prompt Next Session")]
#[when("the user right-click its Prompt cell")]
#[then(
    "Always Prompt and session suppression are available while once-per-operation and permanent suppression appear grayed out"
)]
#[then("the dimensional question reappears with Always show this message")]
#[given(
    "a writable copy of `fixtures/cad/sketch-line/empty-xy.opd` is open with Sketch1 being edited and Ready"
)]
#[given(
    "a writable copy of `fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 being edited and Ready"
)]
#[given(
    "a writable copy of `fixtures/cad/arc-tangent/line-start.opd` is open with Sketch1 being edited and Ready"
)]
#[when("the user starts Line and clicks a start point and a distinct endpoint")]
#[when("the user starts Two Point Rectangle and clicks two diagonally opposite corners")]
#[when(
    "the user starts Center Point Circle and clicks a center and a distinct circumference point"
)]
#[when("the user starts Ellipse and chooses a center, first-axis point and point on the ellipse")]
#[when(
    "the user starts Three Point Arc and chooses a start, end and noncollinear point on the arc"
)]
#[when("the user starts Center Point Arc and chooses a center, start point and end direction")]
fn spline_s_step_7(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:7");
}

#[then("the accepted straight segment is visible")]
#[then("the accepted rectangle is visible")]
#[then("the accepted rectangle remains visible")]
#[then("the accepted circle is visible")]
#[then("the accepted circle remains visible")]
#[then("the accepted ellipse is visible")]
#[then("the accepted ellipse remains visible")]
#[then("the accepted arc is visible")]
#[then("the accepted arc remains visible")]
#[then("the command requests the next connected endpoint")]
#[then("the command requests the first corner of another rectangle")]
#[then("the command requests the center of another circle")]
#[then("the command requests the center of another ellipse")]
#[then("the command requests the start of another arc")]
#[then("the command requests the center of another arc")]
#[when("the user starts Line and chooses a start point")]
#[when("the user starts Two Point Rectangle and chooses a first corner")]
#[when("the user starts Center Point Circle and chooses a center")]
#[when("the user starts Ellipse and chooses a center")]
#[when("the user starts Three Point Arc and chooses a start point")]
#[when("the user starts Center Point Arc and chooses a center")]
#[when("the user starts Tangent Arc and selects the existing line endpoint")]
#[when("the user presses Escape before completing the entity")]
#[then("the sketch returns to Ready without a new segment")]
#[then("the sketch returns to Ready without a new rectangle")]
#[then("the sketch returns to Ready without a new circle")]
#[then("the sketch returns to Ready without a new ellipse")]
#[given("the four-edge bow-tie is present in the sketch")]
#[when("the user accepts the five checked diagnostics")]
#[then("the first finding is Self-intersecting loop")]
#[then("the bow-tie edges and crossing are highlighted")]
#[when("the user advances through Examine and Treat")]
#[then("the explanation suggests an intersection point or construction geometry")]
#[then("Close Loop and Edit Sketch are offered")]
#[when("the user selects Edit Sketch and finish")]
#[then("an information dialog hands control back to sketch editing")]
#[given(
    "the user runs diagnosis with all five tests checked and obtains a Self-intersecting loop finding"
)]
#[given("the user returns to sketch editing")]
#[when("the user invokes Point and clicks the recorded crossing then press Escape")]
#[when("the user diagnoses again with the five tests checked")]
fn spline_s_step_8(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:8");
}
