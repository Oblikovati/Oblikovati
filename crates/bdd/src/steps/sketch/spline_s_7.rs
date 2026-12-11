// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`spline_s_7`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Stretch, enables Precise Input, selects a diagonal endpoint and chooses it as base"
)]
#[given("the selected endpoint has reached precise endpoint entry")]
#[given("X and Y coordinate mode and Relative have been explicitly selected")]
#[when("the user selects X and Y coordinate mode and Relative reference")]
#[when("X is focused and selected and q is entered")]
#[then("X is displayed red")]
#[then("Stretch stays at endpoint entry with red q and the toolbar open")]
#[then("no acceptance transition or error dialog appears")]
#[when("Measure selects the horizontal edge")]
#[when("Measure closes")]
#[when(
    "the user opens Stretch, enables Precise Input, selects the right endpoint of the horizontal edge and uses it as Base Point"
)]
#[when("the user enters q into X and presses Return, leaving the rejected value active")]
#[when("X is replaced with 0")]
#[when("Tab selects Y and minus then 5 enter -5")]
#[when("Return accepts the endpoint")]
#[then("the toolbar closes and Stretch returns to selection")]
#[then("the toolbar closes and Stretch returns to geometry selection")]
#[when("Escape closes Stretch and Measure selects the horizontal curve")]
#[then("its displayed length is 172.610 mm")]
#[then("the saved visible result returns")]
#[when("Stretch opens and Escape is pressed before selecting geometry")]
#[when("Stretch reopens and optimization is enabled")]
#[when("the isolated diagonal is selected")]
#[then("Base Point becomes active and the precise toolbar appears")]
#[when("Escape is pressed before accepting a base")]
#[then("Stretch and its toolbar close")]
#[given(
    "the viewport shows both curves, the rectangle and an empty target 50 pixels right of the diagonal lower endpoint"
)]
#[given(
    "the user opens Stretch, turns off Optimize for Single Selection and Precise Input, and sets the geometric constraint policy to Prompt"
)]
#[when("the diagonal and horizontal curves are clicked in succession")]
#[then("both are selected and geometry selection remains active")]
#[when("Base Point and the diagonal lower endpoint are chosen")]
#[when("the user answers No to the geometric-constraint question")]
#[when("the target 50 screen pixels to the right of the base is clicked")]
#[then("geometry selection returns with both curves displaced right")]
#[then("the rectangle right boundary moves right while its left stays visibly fixed")]
#[when("Done, Undo, Redo and Undo are invoked")]
#[then("accepted and baseline states alternate")]
#[given("precise input is off and both constraint policies are Never")]
#[when("the rectangle upper edge and its upper-left base are selected")]
#[when("the rectangle upper edge and upper-left base are selected")]
fn spline_s_step_49(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:49");
}

#[when("a point 5 mm above the base is clicked")]
#[then("endpoint-entry remains active without an error dialog")]
#[when("dimensional Always is selected during that pending stage and the target is clicked")]
#[when("then If No Equation is selected and the target is clicked")]
#[then("no accepted transition or changed edge position is established")]
#[when("both policies are restored to Prompt and Escape is pressed")]
#[then("Stretch closes with the prior visible geometry")]
#[given("fresh Stretch has precise input off and optimization on")]
#[when("dimensional Always and geometric Never are selected before the edge")]
#[then("Stretch returns to geometry selection without a question or error")]
#[then("the rectangle upper edge is retained at the higher visible row")]
#[then("its sides extend upward while its bottom stays at the prior visible row")]
#[when("Done and Undo are invoked")]
#[then("the prior visible rectangle returns")]
#[then("the earlier connected rectangle returns")]
#[given(
    "the user opens Stretch with Precise Input off and optimization on, selects dimensional Always and geometric Never, stretches the upper edge 5 mm upward, finishes and undoes the edit"
)]
#[given("the preceding accepted Always/Never result has been undone")]
#[when("Stretch reopens and its options expand")]
#[then("Always and Never remain selected")]
#[when("If No Equation is selected before fresh edge and base selection")]
#[then("Stretch returns to geometry selection with the taller visible rectangle")]
#[when("both Prompt choices are restored and Done and Undo are invoked")]
#[given("fresh Stretch has both policies set to Prompt and optimization enabled")]
#[then("the geometric constraint removal question appears")]
#[when("its preference list is opened and Always show this message retained")]
#[when("No is selected and a point 5 mm above the base is clicked")]
#[then("geometry selection resumes with the upper edge higher and side boundaries extended")]
#[then("no dimensional constraint question appears in this path")]
#[given("fresh Stretch options show both policies as Prompt")]
#[when("geometric Always is selected before the upper edge and its base")]
#[then("endpoint entry begins without a constraint question")]
#[then("Stretch returns to geometry selection")]
#[then("the upper edge is visibly above the unchanged side endpoints")]
#[when("geometric Prompt is restored and Done and Undo are invoked")]
#[given(
    "the user opens Stretch with geometric constraint policy Prompt, selects the upper edge and chooses its upper-left endpoint as base"
)]
#[given("the geometric question is open")]
#[when("No and then Escape are supplied")]
#[then("Stretch closes and its unaccepted preview disappears")]
#[given("the user opens Stretch, enables Precise Input and selects the diagonal")]
#[given("the user opens Stretch, enables Precise Input and selects the standalone diagonal")]
fn spline_s_step_50(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:50");
}

#[given("the standalone diagonal is selected with Precise Input enabled")]
#[given("its lower endpoint is the base")]
#[given("its lower endpoint has been chosen as base")]
#[when("Distance and X axis angle mode is selected")]
#[when("Distance is replaced with 5")]
#[when("Tab selects Angle and 0 is entered")]
#[then("a nearby parallel preview is visible")]
#[when("Escape exits Stretch")]
#[then("the displaced line remains")]
#[then("the displacement remains")]
#[then("the diagonal returns to its original displayed position")]
#[then("the diagonal returns to its baseline displayed position")]
#[then("the diagonal returns to its baseline position")]
#[then("the baseline diagonal position returns")]
#[given("Precise Input is enabled")]
#[when("X coordinate and X axis angle mode is selected")]
#[when("5 is entered for X")]
#[when("Tab then 4 then 5 enter Angle 45")]
#[then("the diagonal has no clearly visible displacement in this view")]
#[then("Stretch closes")]
#[when("Y coordinate and X axis angle mode is selected")]
#[when("Y is focused and its complete value selected")]
#[when("5 then Tab then 4 then 5 enter Y 5 and Angle 45")]
#[then("Stretch returns to geometry selection with the line visibly up and left")]
#[given("Stretch is at base selection with the precise toolbar visible")]
#[given("neither toolbar preference is checked")]
#[given("Pin Mini-Toolbar Position and Auto Fade are initially unchecked")]
#[when("Pin Mini-Toolbar Position is clicked and settings reopened")]
#[when("Auto Fade has been restored off and Pin is clicked again")]
#[when("settings is reopened")]
#[when("settings is opened")]
#[when("settings are opened")]
#[then("both preferences are unchecked")]
#[then("Pin and Auto Fade are unchecked")]
#[given("the user opens toolbar settings and enables Pin Mini-Toolbar Position")]
#[given("the toolbar settings menu is open with Pin checked")]
#[when("Auto Fade is clicked")]
#[then("the Y and Angle field strip remains visible after the delay")]
#[then("the mode selector and lower controls fade")]
#[when("the visible Y input is clicked")]
fn spline_s_step_51(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:51");
}

#[then("Auto Fade is checked")]
#[when("Auto Fade is clicked again and settings reopened")]
#[given("Stretch is at base selection with its toolbar settings menu open")]
#[given("both toolbar preferences have been restored unchecked")]
#[then("the settings menu and precise toolbar close")]
#[then("Stretch also closes and the application returns to Ready")]
#[then("no new geometry displacement is accepted")]
#[given("the isolated pair retains its baseline spacing dimension")]
#[given("the isolated pair has the baseline external spacing dimension")]
#[given("Stretch has precise input and optimization off")]
#[when("only the upper line and its left base are selected")]
#[then("the dimensional-relaxation question appears")]
#[then("both the selected upper line and unselected lower line move upward")]
#[then("the displayed spacing remains 98.766")]
#[then("the original fixture rows return")]
#[then("the original fixture rows and spacing return")]
#[given("a fixed point marks the upward target at 129.034 mm from the lower line")]
#[given(
    "the user opens Stretch with dimensional constraint policy Prompt and selects the upper line and its left endpoint"
)]
#[given(
    "the user opens Stretch with dimensional policy Prompt, selects the upper line and chooses its left endpoint as base"
)]
#[given(
    "the user chooses No at the dimensional-relaxation question, clicks the marked target, closes Stretch and undoes the result"
)]
#[when("the same upper line and base are selected in fresh Stretch")]
#[when("Yes permits dimensional relaxation and the same upward target is clicked")]
#[then("the upper line moves upward while the lower remains at its prior visible row")]
#[then("the accepted spacing annotation displays 129.034 without preview parentheses")]
#[when("Done and annotation inspection are invoked")]
#[then("Edit Dimension d150 displays 129.034 mm")]
#[when("Escape and Undo are invoked")]
#[when("its preference dropdown is opened")]
#[then("Always, once per operation, this session and ever choices are listed")]
#[then("once per operation and ever appear gray")]
#[when("Always show this message is retained and the first operation answered and undone")]
#[when("a fresh operation selects the same line and base")]
#[then("the dimensional question appears again")]
#[given("the dimensional relaxation question is visible")]
#[when("Do not show this message again this session is selected")]
#[when("No is clicked and the pending operation canceled")]
#[when("a fresh Stretch selects the same upper line and base")]
#[then("endpoint entry appears without the dimensional question")]
#[then("the unaccepted preview is canceled")]
#[given(
    "the user chooses to suppress the dimensional question for this session, answers No and cancels the pending operation"
)]
fn spline_s_step_52(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:52");
}

#[given("the dimensional question is suppressed for this session")]
#[when("Tools Application Options Prompts is opened")]
#[when("r then e then l are entered separately in the search")]
#[then("the relaxation row shows response No and frequency Next Session")]
#[when("Always Prompt is selected from its Prompt-column menu")]
#[when("Alt+A applies the setting")]
#[then("OK changes to Close and Apply is disabled")]
#[when("Alt+F4 closes Options and a fresh Stretch selects the same line and base")]
#[then("the dimensional question returns with Always show this message")]
#[when("No is clicked and Escape is pressed")]
#[then("the original pair and displayed 98.766 spacing remain")]
#[then("no endpoint is accepted in this verification")]
#[given("the triad origin is reset to the sketch origin, away from both diagonal endpoints")]
#[when("the diagonal's lower endpoint is clicked")]
#[when("the triad origin is dragged to that endpoint")]
#[then("the settled view still shows the triad at its earlier location")]
#[then("Stretch and its toolbar close without a visible geometry displacement")]
#[then("the command closes without visible geometry displacement")]
#[given("the diagonal is selected and its lower-left endpoint is set as base")]
#[when("the triad origin is clicked")]
#[when("the opposite endpoint is clicked")]
#[then("the triad appears at the opposite endpoint")]
#[then("Stretch requests a base point while the diagonal remains in place")]
#[then("the triad appears at the sketch origin")]
#[when("X is explicitly focused and replaced with 50")]
#[when("Tab selects Angle and 45 is typed")]
#[then("a clearly displaced upper-left preview is visible")]
#[when("Enter is pressed")]
#[then("Stretch returns to selection and the displaced line remains")]
#[then("the command closes with the displacement retained")]
#[given("Stretch is open with Precise Input disabled")]
#[when("a right-to-left box is dragged around only the diagonal's lower endpoint")]
#[then("no selected curve highlight is visible")]
#[when("Base Point is clicked")]
#[then("the prompt permits a base point")]
#[when("the endpoint is clicked")]
#[then("Stretch returns to geometry selection without an endpoint preview")]
#[when("the user clicks two opposite empty-canvas corners as a selection-window alternative")]
#[then("Stretch closes without a visible geometry change")]
#[given("Stretch is open in selection mode")]
fn spline_s_step_53(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:53");
}

#[when("empty canvas is right-clicked")]
#[then("the marking menu and Select All entry are visible")]
#[when("Select All is clicked")]
#[then("visible sketch curves are highlighted blue")]
#[then("the status requests Click to continue")]
#[then("Stretch closes and selection highlights clear")]
#[then("the baseline geometry remains visibly in place")]
#[when("the whole curve is enclosed by a right-to-left drag")]
#[then("no blue selected highlight is visible")]
#[when("Stretch is opened")]
#[then("geometry selection is active")]
#[given("the isolated fx80 dependency pair")]
#[when("both constraint policies are set to Never before geometry selection")]
#[when("the upper line and its left endpoint base are selected")]
#[then("endpoint input is active without a constraint question")]
#[when("the upward target is clicked")]
#[then("no visible displacement is accepted")]
#[then("endpoint input remains active")]
#[when("both policies are restored to Prompt")]
#[then("Stretch closes with both line rows and fx80 visibly unchanged")]
#[given("the user applies Equal to the two circles")]
#[given("the user applies Equal to the circles")]
#[given("the two circles have an Equal relation")]
#[given("the two 12 mm diameter circles have an Equal relation")]
#[when("the user invokes the tooltip-identified Symmetric command and select the first circle")]
#[then("the prompt requests the second sketch element")]
#[then("the sketch returns to Ready without visible circle movement")]
#[when("the user invokes Symmetric again and select the first circle then the second circle")]
#[then("the prompt requests a symmetry line")]
#[when("the user presses Escape before selecting an axis")]
#[then("both circles retain their previous visible positions")]
#[when("the user invokes Symmetric and select the left circle then the right circle")]
#[when("the user selects a separate rectangle's vertical edge as the symmetry line")]
#[then("the first circle moves to the opposite side of that line")]
#[then("symmetry glyphs appear and the command requests the first sketch element again")]
#[then("both diameters are 12.000 mm")]
#[then("center distance is 54.923 mm at displayed precision")]
#[then("minimum and maximum distances are 42.923 mm and 66.923 mm")]
#[when("the user measures each circle center and both endpoints of the selected symmetry axis")]
#[then("the circle centers share global X 0.000 mm and Y -7.023 mm")]
fn spline_s_step_54(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:54");
}

#[then("their global Z coordinates are -12.949 mm and -67.873 mm")]
#[then("both axis endpoints have global X 0.000 mm and Z -40.411 mm")]
#[then("the displayed circle-center midpoint lies on the supporting symmetry line")]
#[then("the circles return to their prior visible positions")]
#[then("the symmetric circle placement returns")]
#[given(
    "the user applies Symmetric to the first circle, second circle and separate axis, then exits the command"
)]
#[given("the circle pair retains symmetry about that axis")]
#[when("the user invokes Symmetric and select the reflected first circle then the right circle")]
#[when("the settled prompt requests a symmetry line")]
#[when("the user selects the same symmetry line")]
#[then("the command requests the first sketch element")]
#[then("Ready returns with the prior circle placement retained")]
#[when("Undo is used")]
#[when("Redo is used")]
#[when("the user clicks Cancel and press Escape")]
#[when("the user presses Escape and zoom out")]
#[given(
    "the sketch contains a lower horizontal line, a separate descending line and an upper axis with a Vertical relation"
)]
#[when("Symmetric selects lower line then separate oblique line")]
#[then("the prompts advance from second sketch element to symmetry line")]
#[when("the upper line is selected as axis")]
#[then("the lower line rotates and relocates and three relation glyphs appear")]
#[then("the command resets to first sketch element")]
#[then("the earlier line arrangement returns")]
#[then("the accepted line arrangement returns")]
#[given(
    "the user applies Symmetric to the lower line, the other oblique line and the upper axis in this session"
)]
#[given("the independent lines retain the accepted Symmetric relation")]
#[when("the isolated glyph is right-clicked")]
#[then("all three involved lines highlight blue and three Symmetric glyphs red")]
#[then("the three relation glyphs disappear while geometry stays visibly in place")]
#[then("the axis line retains its earlier Vertical glyph")]
#[then("the three Symmetric glyphs return and then disappear again")]
#[given("the user invokes Symmetric and it requests its first sketch element")]
#[when("the user right-clicks to open the first-selection context menu")]
#[when("the user right-clicks to open the second-selection context menu")]
#[then("Restart, Show Constraints and a Create Constraint submenu are visible")]
#[then("the first-selection stage remains active")]
#[when("the user selects the recorded exposed endpoint")]
#[then("Symmetric requests its second sketch element")]
#[then("Restart, Show Constraints, Create Constraint and Find In Browser are visible")]
#[then("the selected point remains highlighted and second-element selection remains active")]
fn spline_s_step_55(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:55");
}

#[given(
    "the user applies Symmetric to the lower horizontal line and separate descending line about the upper axis, then deletes that relation while retaining the relocated geometry"
)]
#[given(
    "the user starts Symmetric again and selects the exposed endpoint of the relocated line as the first element"
)]
#[when("the user clicks near the descending line's exposed right endpoint")]
#[then("Symmetric requests a symmetry line")]
#[then("the first point remains blue while the descending line is highlighted green")]
#[when("the user selects the upper axis line")]
#[then("relation glyphs appear and the command requests its first sketch element")]
#[then("the relocated oblique segment is no longer visible in its preceding location")]
#[when("the user presses Escape and undo")]
#[then("the preceding visible segment returns and the new glyphs disappear")]
#[given("P is free, Q is fixed and the endpoints of the upper symmetry line are fixed")]
#[when("Symmetric selects P then Q then the upper line")]
#[when("Symmetric selects P then Q then the upper axis")]
#[then("the command returns to first element and symmetry glyphs appear")]
#[then("both points are visible on opposite sides of the supporting axis")]
#[when("the user measures P and Q")]
#[then("P is at global 0.000 70.731 62.106 mm")]
#[then("Q is at global 0.000 -26.784 62.106 mm")]
#[when("the user measures the two axis endpoints")]
#[then("both axis endpoints have global Y 21.973 mm")]
#[then("their global Z coordinates are 47.277 mm and 19.726 mm")]
#[then("the arithmetic midpoint of P and Q agrees with the supporting axis within 0.001 mm")]
#[given("the user applies Fix separately to points P and Q")]
#[given("the user applies Fix separately to P and Q")]
#[given("the upper symmetry line is present")]
#[then("Ready returns with the point locks and visible positions retained")]
#[then("no new Symmetric glyph appears")]
#[given(
    "the user applies Symmetric to P, Q and the separate axis in this session and exits the command"
)]
#[then("P returns to its preceding location and symmetry glyphs disappear")]
#[then("the accepted point positions and relation glyphs return")]
#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes that relation"
)]
#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes the relation"
)]
#[given(
    "the user attempts Symmetric on P, Q and the axis, cancels its fixed-geometry warning and exits the command"
)]
#[given("the rejected fixed-point attempt has returned Ready")]
#[when("two Undo actions remove the locks")]
#[then("the earlier symmetric point arrangement and glyphs return visibly")]
#[then("the command requests the first element for another operation")]
#[given("the user reapplies Symmetric to P, Q and the axis and the command remains active")]
#[when("P then Q are selected again")]
#[then("the duplicate warning appears before another axis click")]
fn spline_s_step_56(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:56");
}

#[then("Always show this message is selected among four displayed choices")]
#[then("Ready retains the accepted point relation")]
fn spline_s_step_57(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:57");
}
