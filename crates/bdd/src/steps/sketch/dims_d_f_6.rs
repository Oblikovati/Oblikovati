// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`dims_d_f_6`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the minimum-angle field is red")]
#[then("acceptance is disabled")]
#[then("the existing curve remains visible")]
#[then("the radius is 5 mm")]
#[then("the minimum angle is 0 deg")]
#[then("the maximum angle is 360 deg")]
#[then("149 dimensions are still needed")]
#[then("149 dimensions are needed")]
#[given("Equation Curve3 is open in the equation editor")]
#[when("the user check Show transform")]
#[then("X and Y display 0,000 mm")]
#[then("Rotation displays 0,00 deg")]
#[when("the user click the displayed X value")]
#[then("the radius expression remains selected")]
#[when("the user uncheck Show transform")]
#[then("the transform row is hidden")]
#[given("Equation Curve3 has radius 5 mm and angle bounds 0 deg to 360 deg")]
#[when("the user press 6 and accept the edit")]
#[then("the curve is visibly larger")]
#[then("the larger curve returns")]
#[then("Equation Curve3 remains in the browser")]
#[then("the prior smaller curve returns")]
#[when("the user reopen its equation definition")]
#[then("its radius expression is 6")]
#[then("its angle bounds remain 0 deg to 360 deg")]
#[given("polygon dimension d37 is 1 mm")]
#[when(
    "the user create a Parametric Polar curve with radius d37 and angle 90*t over t zero to one"
)]
#[then("the curve is retained at the recorded overlapping radius-1 fixture")]
#[when("the user activate Dimension and click the existing d37 annotation")]
#[then("Edit Dimension d37 shows selected 1 mm")]
#[when("the user replace it with 2 and press Enter")]
#[then("the source polygon enlarges and its annotation displays 2")]
#[when("the user finish and re-enter Sketch1 and edit Equation Curve4")]
#[then("its stored radius is d37 and its angle is 90*t")]
#[then("its parameter bounds display 0 ul and 1 ul")]
#[when("the user accept the unchanged definition")]
#[then("the larger segment shown in that editor is retained")]
#[given(
    "the user created a fourth Parametric Polar curve with radius d37 and angle 90*t, changed d37 to 2 mm and reopened the fourth curve"
)]
#[given("retained Curve4 has minimum zero and maximum one")]
#[when("the user replace the minimum with two")]
fn dims_d_f_step_41(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:41");
}

#[then("the maximum field is red and acceptance is disabled")]
#[when("the user replace the minimum with zero")]
#[then("the bound error clears and acceptance becomes enabled")]
#[then("Ready returns with Curve4 retained")]
#[when("the user select Polar")]
#[then("the panel shows r(a), amin zero, and amax 360deg")]
#[when("the user enter 5 and enable Show units")]
#[then("the radius expression displays 5 mm and a closed circular preview is visible")]
#[then("Equation Curve3 appears in the browser and 149 dimensions are needed")]
#[then("that curve and entry disappear and 146 dimensions are needed")]
#[then("they return and 149 dimensions are needed")]
#[given("the user zooms into the origin and opens Equation Curve")]
#[given("the user opens Equation Curve")]
#[given("the user opens a fresh Equation Curve panel")]
#[given("Equation Curve is newly opened in the recorded enlarged Sketch1")]
#[given("the recorded Equation Curve panel is open")]
#[given("the fresh Equation Curve panel is open")]
#[when("the user select Explicit and enter x")]
#[then("a straight preview appears and acceptance is enabled")]
#[when("the user append multiplication and another x")]
#[when("the user dismiss those details and append /1 to the expression")]
#[then("the warning clears and a bowed preview appears")]
#[then("Ready appears with the curved segment retained")]
#[then("that segment disappears")]
#[then("the applied segment disappears")]
#[then("that segment returns")]
#[when("the user select Parametric and Polar")]
#[then("separate radius and angle equation fields and t bounds appear")]
#[when("the user enter radius 1 and angle t")]
#[then("radius displays 1 mm and angle displays 1 deg * t")]
#[when("the user replace the angle with 90*t and check Show units again")]
#[then("the angle displays 90 deg * t")]
#[then("the panel closes and a quarter-turn-shaped segment is retained")]
#[given(
    "the user opens Equation Curve, chooses Parametric and Polar, and enters radius 1 with t bounds 0 to 1"
)]
#[given("radius is 1 and the parameter range is 0 to 1")]
#[when("the user enter a constant angle 90")]
#[then("acceptance is disabled and a warning is visible")]
#[then("the incomplete 90* expression is red")]
#[when("the user append t")]
#[then("acceptance is enabled and the round preview is shown")]
fn dims_d_f_step_42(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:42");
}

#[when("the user open its mini-toolbar options dropdown")]
#[then("Pin Mini-Toolbar Position and Auto Fade are listed")]
#[then("both the options menu and creation panel close and Ready returns")]
#[given("the user opens Equation Curve and chooses Parametric and Polar with t bounds 0 to 1")]
#[given("a fresh Parametric Polar panel has t bounds 0 to 1")]
#[when("the user enter radius t with angle zero")]
#[when("the user hover the green plus")]
#[then("its tooltip says Apply")]
#[then("the segment is committed and the panel stays open")]
#[then("both expressions reset to zero with acceptance disabled")]
#[when("the user cancel that reset panel")]
#[when("the user click the red X")]
#[when("the user cancel the inspection")]
#[then("Ready returns and the applied segment is retained")]
#[given(
    "the user opens Equation Curve, selects Parametric and Polar, and selects the radius equation"
)]
#[given("a fresh Parametric Polar invocation has both expressions reset to zero")]
#[given("the radius equation is selected")]
#[given("its radius expression is selected")]
#[when("the user click the recorded polygon dimension annotation")]
#[then("d37 is inserted into the radius equation and the dimension is highlighted")]
#[when("the user tab to the angle equation and enter t")]
#[then("Ready returns and the previous accepted geometry remains visible")]
#[then("the rectangle's geometric constraint glyphs are visible")]
#[then("the curve, rectangle and relation remain in place")]
#[then("the curve and rectangle remain in place")]
#[then("the curve, dimension and rectangle remain in place")]
#[then("the curve remains in place")]
#[when(
    "the user clicks the unobstructed t=1 endpoint and chooses Point from the selection candidate list"
)]
#[given("the user selects its unobstructed t=1 endpoint using the Point candidate")]
#[then(
    "the endpoint is shown in the selection color while the curve body retains its unselected color"
)]
#[then("the curve body returns to its unselected color and the endpoint is selected")]
#[then("the context marking menu offers Center Point")]
#[then("the context menu offers Copy")]
#[then("Edit Equation Curve is not offered in that point context")]
#[then("the context marking menu offers Edit Equation Curve and Construction")]
#[when("the user right-clicks the unobstructed t=1 endpoint")]
#[then("the context marking menu offers Center Point instead of Edit Equation Curve")]
#[then("the context menu offers Select Other")]
#[given("the equation curve body and relation glyph are separately pickable")]
#[when("the user clicks the Parallel glyph without a modifier")]
fn dims_d_f_step_43(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:43");
}

#[then(
    "the equation curve still appears blue while the relation's sides are highlighted and its glyphs appear red"
)]
#[then("the equation curve remains blue")]
#[then("the relation marking menu offers Hide")]
#[when("the user presses Escape to dismiss the menu")]
#[when("the user clicks the equation curve body without a modifier")]
#[then("the rectangle's relation highlights clear")]
#[when("the user clicks the dimension annotation without a modifier")]
#[then("the equation curve returns to its unselected color")]
#[then("the dimension annotation appears blue")]
#[when("the user selects the curve and chooses Construction from its marking menu")]
#[then("the equation curve changes to construction format without moving")]
#[when("the user clicks empty sketch space and then clicks the construction curve body")]
#[given("the user changes the equation curve to construction format and clears the selection")]
#[then(
    "the point is the only selected object and the pick cue identifies Point in the active sketch"
)]
#[given(
    "the user creates a Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
#[given(
    "the user creates a separate Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
#[given("no sketch creation tool is active")]
#[given("no sketch command is active and the Parallel glyph is visible")]
#[given("no sketch command is active and the equation curve and dimension are separately pickable")]
#[given(
    "no sketch command is active and the curve body and dimension annotation are separately pickable"
)]
#[given("no sketch command is active and the ordinary equation curve body is separately pickable")]
#[given("its t=1 endpoint is unobstructed and no sketch command is active")]
#[when("the user points at an unobstructed interior portion of the equation curve")]
#[then("the entire equation curve is highlighted in the preselection color")]
#[when("the user right-clicks the highlighted curve to open its context menu")]
#[then("the entire equation curve is shown in the selection color")]
#[then("the equation curve is shown in the selection color")]
#[then("the context commands include Edit Equation Curve, Construction, and Display Curvature")]
#[then("the context commands include Delete and Copy")]
#[when("the user clicks the unobstructed t=1 endpoint of the equation curve")]
#[when("the user clicks that endpoint")]
#[when("opens the selection candidate list")]
#[then("the candidate list contains Point and Curve for the active sketch")]
#[then("the list offers Point followed by Curve in the active sketch")]
#[given("a separate sketch line crosses an interior portion of that equation curve")]
#[when("the user clicks the crossing and opens the selection candidate list")]
#[then("the candidate list contains two Curve entries for the active sketch")]
#[when("the user chooses the candidate corresponding to the equation curve")]
#[then("the crossing sketch line is not selected")]
#[given(
    "the user creates and edits a planar sketch containing a rectangle with geometric constraints"
)]
fn dims_d_f_step_44(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:44");
}

#[given(
    "the user creates and edits a planar sketch containing a rectangle with a Parallel relation between opposite sides"
)]
#[given(
    "the user creates and edits a planar sketch containing a rectangle with a visible linear dimension"
)]
#[given(
    "the user creates and edits a planar sketch containing a Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
#[given("no sketch command is active and geometric constraint glyphs are visible")]
#[given(
    "the user selects the equation curve using the Curve candidate at its unobstructed endpoint"
)]
#[given("the isolated Block1:1 Curve measures 206.514 mm before explosion")]
#[given("its definition color is Cyan while its instance color is Default")]
#[when("the user choose Explode on that instance")]
#[then("Block1:1 disappears and definition Block1 remains")]
#[when("the user measure the exploded Curve")]
#[then("its displayed length is 206.514 mm")]
#[then("Block1:1 and its insertion-point cross return")]
#[then("the instance disappears again and the line remains")]
#[given("Block1:1 contains the rectangle and inner circle")]
#[when("the user choose Explode")]
#[then("the instance disappears immediately without another dialog")]
#[then("the rectangle is purple and the inner circle is Red in this fixture")]
#[when("the user click the lower portion of the rectangle's left edge")]
#[then("only that edge is highlighted among the rectangle edges and inner circle")]
#[given("Block1:1 references definition Block1")]
#[when("the user explode the instance")]
#[then("Block1:1 is absent from Sketch3")]
#[then("definition Block1 remains in the document Blocks folder")]
#[given("the user explodes Block1:1 and commits the result")]
#[when("the user undo and clear selection")]
#[then("Block1:1 and the grouped Cyan appearance return")]
#[then("the instance disappears and the purple rectangle and Red inner circle return")]
#[given(
    "Block1:1 and Block1:2 reference the same definition containing a rectangle and two circles"
)]
#[when("the user explode one instance")]
#[then("the other instance remains in the browser")]
#[when("the user select the other instance")]
#[then("its rectangle and circles highlight together")]
#[then("the exploded first instance is excluded from that highlight")]
#[given("the horizontal line measures 8.511 mm before extension")]
#[given(
    "the fixture contains an isolated 206.514 mm line and a diagonal crossing its continuation"
)]
#[when("Extend is invoked and the horizontal segment is selected near its right endpoint")]
#[when("Extend is invoked and the line is selected near its right endpoint")]
#[when("Extend is invoked and the line is extended to the nearer boundary")]
#[when("Extend is invoked and the isolated line is selected near each endpoint in turn")]
#[when("Extend is invoked and its context menu is opened")]
fn dims_d_f_step_45(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:45");
}

#[when("Cancel is chosen before selecting a curve")]
#[when("Measure is opened and the line is selected")]
#[when("the line is measured")]
#[when(
    "Measure is closed, Extend is invoked again, and the line is selected near its new endpoint"
)]
#[when("Escape is pressed and the line is measured")]
#[when("Escape is pressed to commit the first extension")]
#[when("Extend is invoked again and the line is extended to the farther boundary")]
#[when("Measure is closed and Undo is performed once")]
#[when("Undo is performed again")]
#[when("the extension is undone once more")]
#[when("Redo is performed once")]
#[when("Redo is performed again and the line is measured")]
#[when("Extend is invoked and the closed circle is selected")]
#[when("the open arc is selected near its forward endpoint")]
#[when("Measure is opened and the arc is selected")]
#[when("Measure is closed, the extension is undone, and the arc is measured again")]
#[when("Measure is closed and the extension is redone")]
#[then("the segment reaches the vertical boundary")]
#[then("the endpoint returns to the boundary")]
#[then("the line reaches the nearer boundary at 12.767 mm")]
#[then("the endpoint returns to the nearer boundary")]
#[then("the command ends and the extension remains")]
#[then("the original gap returns")]
#[then("the endpoint returns to its original position")]
#[then("neither endpoint visibly moves")]
#[then("the Extend selection prompt remains active")]
#[then("the command ends and the line remains visible")]
#[then("Extend is checked and the selection prompt is visible")]
#[then("the sketch returns to Ready without a visible geometry change")]
#[then("a continuation toward the farther boundary is visible while Extend remains active")]
#[then("the continuation disappears and the nearer extension remains")]
#[then("Measure reports a length of 12.767 mm")]
#[then("the endpoint reaches the farther boundary")]
#[then("the endpoint returns to the farther boundary")]
#[then("Measure reports a length of 17.022 mm")]
#[then("its current length is 17.022 mm")]
#[then("the circle does not visibly change")]
#[then("the arc endpoint advances to the circular boundary")]
#[then("the advanced endpoint returns")]
#[then("Measure reports a radius of 4.751 mm and a diameter of 9.501 mm")]
fn dims_d_f_step_46(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:46");
}

#[then("its length is 18.087 mm within 0.001 mm and sweep is 218.15 degrees")]
#[then("its length is 15.657 mm within 0.001 mm and sweep is 188.83 degrees")]
#[then("its displayed radius and center match the extended state")]
#[then("the original endpoint returns")]
#[then("the line reaches the diagonal")]
#[then("the extension remains and the opposite-side preview disappears")]
#[then("the original shorter line returns")]
#[given("the isolated L-corner fillet has a radius dimension of 2 mm")]
#[when("the user invoke General Dimension and click its radius leader")]
#[then("Edit Dimension opens with selected 2.0000000 millimeters")]
#[then("Edit Dimension shows 2.0000000 millimeters")]
#[when("the user enter 1 and press Return")]
#[then("the arc becomes smaller and the underconstrained horizontal leg relocates")]
#[when("the user reopen the radius leader")]
#[when("the user reopen its radius leader")]
#[then("the radius editor shows 1 millimeter")]
#[then("the radius editor still shows 1 millimeter")]
#[given("the user edits d0 from 2 mm to 1 mm and accepts it in this session")]
#[given("the user reopens d0 through General Dimension")]
#[given("the radius edit dialog shows selected 1 millimeter")]
#[when("the user enter 3 and press Escape")]
#[when("the user dismiss the dialog and General Dimension with separate Escape inputs")]
#[then("the prior larger arc and earlier horizontal-leg placement return")]
#[then("the smaller arc and relocated horizontal leg return")]
#[when("the user click its top-left and top-right corners without exiting the command")]
#[then("both corners are rounded and equal-shaped constraint glyphs are visible")]
#[when("the user exit Fillet and open the first radius leader through General Dimension")]
#[then("both arcs become smaller and the underconstrained rectangle envelope changes")]
#[when("the user exit General Dimension and press Ctrl+Z")]
#[then("both larger arcs and the earlier envelope return")]
#[then("both smaller arcs and the changed envelope return")]
#[given("an editable sketch contains the rectangle fixture with both bottom corners square")]
#[when("the user invoke Fillet and enter 0.5 using separate keys")]
#[when("the user click the equals-marked control before selecting both bottom corners")]
#[then("each new fillet has its own radius leader")]
#[when("the user exit Fillet and open the bottom-left radius with General Dimension")]
#[then("the editor shows 0.5 millimeters")]
#[then("the distinct opposite radius dimension still shows 0.5 millimeters")]
#[when("the user change that radius to 1 and accept")]
#[when("the user open the opposite bottom-right radius")]
fn dims_d_f_step_47(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:47");
}

#[given(
    "the user creates a 2 mm fillet on the separate L corner, then creates two independent 0.5 mm fillets on the rectangle with the equals-marked control selected, and exits Fillet in this session"
)]
#[given("two independent fillets were created with a 0.5 mm radius")]
#[given("the equals-marked control was selected in that Fillet session")]
#[when("the user reopen Fillet in the same session")]
#[then("the field shows 0.500 millimeters and the equals button is highlighted")]
#[when("the user open the radius dropdown")]
#[then("Parameters and recent radius entries are visible")]
#[when("the user choose the recent 2.000 millimeter entry")]
#[then("the radius field changes to 2.000 millimeters")]
#[then("Fillet closes and the existing outline remains")]
#[given("the user opens Fillet and enters a 2 mm radius")]
#[given("Fillet has radius 2.000 millimeters")]
#[when("the user open the radius dropdown and choose Parameters")]
#[then("the Parameters window opens with its model parameter table and controls visible")]
#[when("the user click Done without editing values")]
#[then("Fillet returns with radius 2.000 millimeters")]
#[then("Fillet closes")]
#[given("an editable sketch contains the observed arc and adjoining horizontal line")]
#[when("the user invoke Fillet and enter radius 1")]
#[when("the user select the arc near its right end followed by the adjoining line")]
#[then("a rounded transition is committed immediately and both sources are trimmed")]
#[then("Ready returns and the transition remains")]
#[then("the earlier sharp source junction returns")]
#[then("the rounded transition and trimmed sources return")]
#[given("the user creates a 2 mm fillet on the separate L corner and exits Fillet in this session")]
#[given("an editable sketch contains the observed T-junction fixture")]
#[given("the recorded session radius is 2 mm")]
#[when("the user invoke Fillet")]
#[then("the radius field displays 2 mm")]
#[when("the user select the horizontal segment and then the upper vertical segment")]
#[then("a rounded corner appears immediately and the dialog stays open")]
#[then("the dialog closes and the rounded result remains")]
#[given("the user opens Fillet, enters a 2 mm radius and selects the shared L-corner point")]
#[given("the isolated L corner has been rounded by point selection while Fillet remains open")]
#[then("the square corner returns")]
#[given(
    "the user creates a 2 mm fillet on the L corner, edits its radius to 1 mm, exits Dimension, and creates a separate rectangle in this session"
)]
#[given("an L-corner radius has been edited to 1 millimeter")]
#[given("another rectangle has been created in the same sketch")]
#[then("the command radius field shows 2.000 millimeters")]
#[given("an editable sketch contains a square rectangle")]
fn dims_d_f_step_48(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:48");
}
