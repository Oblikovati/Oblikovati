// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`draw_a_b_2`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select a point below that row")]
#[then("a lower-bowed arc commits and Select start of arc returns")]
#[then("Ready returns with the new arc retained")]
#[given("Three Point Arc is requesting a point on the arc after both endpoints were selected")]
#[then("the sketch returns to Ready without a new arc")]
#[given("the user have committed one valid change through this feature")]
#[given("the user has committed one valid arc through this feature")]
#[given("the user have exited the creation or edit command")]
#[given("the user has exited the creation or edit command")]
#[then("the last feature transaction is undone")]
#[when("I press Ctrl+Y once")]
#[when("the user press Ctrl+Y once")]
#[then("that transaction is restored")]
#[then("the arc and surrounding geometry are visible again")]
#[given("the three-point arc has been restored by Redo")]
#[given("the three-point arc has been restored")]
#[when("the user open Measure and select its curve")]
#[when("the user open Measure and select its upper curve")]
#[then("radius is 4.751 mm, diameter 9.501 mm, length 15.657 mm and sweep 188.83 degrees")]
#[then("its displayed radius is 4,751 mm and diameter is 9,501 mm")]
#[then("its length is 15,657 mm and angle is 188,83 deg")]
#[then("its center is X 0,000 mm, Y 22,838 mm, Z 33,371 mm")]
#[when("the user choose Arc Three Point and click start 350,250")]
#[then("the prompt requests the end of the arc")]
#[then("156 dimensions are still needed")]
#[when("the user invoke Three Point Arc")]
#[when("the user click start 350,250 and end 350,350")]
#[then("the prompt requests a point on the arc")]
#[when("the user press Escape before selecting the third point")]
#[when("the user click start 350,250, end 350,350, and point on arc 300,300")]
#[then("an arc opening to the right appears")]
#[then("the arc remains and 161 dimensions are needed")]
#[then("the arc returns and 161 dimensions are needed")]
#[then("the arc disappears and 156 dimensions are needed")]
#[when("the user invoke Three Point Arc and click start 1530,600")]
#[when("the user click 1530,600 again for the end")]
#[then("Select end of arc remains active without an error dialog")]
#[when("the user click the distinct endpoint 1530,660")]
#[then("Select point on arc becomes active")]
#[then("the MCAD Software returns to Ready without adding an arc")]
fn draw_a_b_step_9(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_a_b:9");
}

#[then("161 dimensions are still needed")]
#[given("no sketch curve is selected")]
#[given("the user opens Auto Dimension and applies it to the isolated line")]
#[given(
    "the 206.514 dimension is displayed and the dialog remains open with Dimensions Required displaying 2"
)]
#[when("The MCAD Software opens Auto Dimension")]
#[when("The MCAD Software opens Auto Dimension using the small command beside Dimension")]
#[when("The MCAD Software opens Auto Dimension and clicks Apply")]
#[when("The MCAD Software opens Auto Dimension and clears Constraints")]
#[when("The MCAD Software opens Auto Dimension and clears Dimensions")]
#[when("The MCAD Software opens Auto Dimension and clears Dimensions and Constraints")]
#[when("The MCAD Software clicks Apply")]
#[when("The MCAD Software clicks Remove")]
#[when("The MCAD Software clicks Done")]
#[when("The MCAD Software clicks Done and presses Ctrl+Z")]
#[when("The MCAD Software clicks Done and presses Ctrl+Z twice")]
#[when("The MCAD Software clicks Done and reopens Auto Dimension")]
#[when("The MCAD Software presses Ctrl+Z again")]
#[when("The MCAD Software selects the circle")]
#[then("Dimensions and Constraints are checked")]
#[then("Dimensions and Constraints are both checked")]
#[then("Dimensions is checked and Constraints is cleared")]
#[then("Dimensions is cleared and Constraints is checked")]
#[then("a green line dimension labelled 206.514 appears")]
#[then("the dialog is closed and the annotation is removed")]
#[then("the line dimension disappears")]
#[then("no dimension annotation appears")]
#[then("the sketch has no diameter annotation")]
#[then("the line dimension reappears")]
#[then("the circle has no diameter annotation and Dimensions Required returns to 3")]
#[then("the circle remains visible without a dimension annotation")]
#[then("the circle perimeter is highlighted blue")]
#[then("the circle highlight clears")]
#[then("the settled dialog shows a Curves selector")]
#[then("Apply, Remove and Done are displayed")]
#[then("the dialog closes and the empty sketch remains unchanged")]
#[given("a sketch whose status reports a count of dimensions needed above 0")]
#[when("the user opens Auto Dimension with Dimensions and Constraints checked and chooses Apply")]
#[then("the required count decreases to 0")]
#[then("the status reads Fully Constrained without reapplying")]
#[given("Auto Dimension has made a sketch Fully Constrained")]
fn draw_a_b_step_10(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_a_b:10");
}

#[when("the user chooses Remove in the Auto Dimension panel")]
#[then("the created dimensions and constraints are removed and the needed count returns")]
#[given("Geometry Properties is open for Block1:2 and shows Red with Apply disabled")]
#[given("Geometry Properties is open for Block1:2 and shows Red")]
#[when("the user open Geometry Properties for Block1:2")]
#[when("the user choose Select from Line Color")]
#[then("the Color window shows Basic colors and Custom colors slots")]
#[then("spectrum, luminance, RGB and Hue/Sat/Lum controls appear")]
#[when("the user select an orange basic swatch")]
#[then("RGB displays 255, 128, 64 and Hue/Sat/Lum displays 13, 240, 150")]
#[when("the user cancel the Color window")]
#[then("outer Line Color is Red and Apply is disabled")]
#[then("Default line type and weight and Scale off remain")]
#[when("the user cancel Geometry Properties")]
#[then("the dialog closes without applying a custom color")]
#[when("the user choose Line Color Select and select an orange basic swatch")]
#[when("the user choose Line Color Select and select the orange basic swatch")]
#[when("the user clicks OK in the Color window")]
#[when("the user click OK in the Color window and click Apply in Geometry Properties")]
#[then("Geometry Properties shows an orange swatch labeled (255)(128)(64)")]
#[then("Apply is disabled and the parent dialog remains open")]
#[then("the block rectangle and both circles display orange")]
#[then("the unselected rectangle and both inner circles display orange")]
#[then("surrounding independent red curves remain red")]
#[when("the user close with Cancel and reopen Properties for the same block instance")]
#[then("Line Color displays (255)(128)(64)")]
#[then("Line Type and Line Weight display Default")]
#[then("Line Type and Line Weight are Default")]
#[when("the user click Cancel and clear selection")]
#[then("Geometry Properties is closed")]
#[then("Geometry Properties closes without a further change")]
#[when("the user close Geometry Properties with Cancel")]
#[then("the block outlines display Red")]
#[when("the user press Ctrl+Y and click an empty canvas area")]
#[when("the user press Ctrl+Z again and reopen the same instance Properties")]
#[then("Line Color is Red")]
#[then("Scale is unchecked with disabled 1,00 and Apply is disabled")]
#[given("Block1:1 has Red geometry and contains a rectangle and inner circle")]
#[given("the recorded block instance has Red appearance")]
#[given("Geometry Properties is open for Block1:1 and shows Red in Line Color")]
fn draw_a_b_step_11(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_a_b:11");
}

#[given(
    "Geometry Properties is open for Block1:2 and shows Default line type, Red color and Default line weight"
)]
#[given(
    "Geometry Properties is open for Block1:2 and shows Red, Default line type and Default line weight"
)]
#[given("Geometry Properties is open for Block1:2 and shows Default line weight and line type")]
#[given("Block1:2 has Red color, Default line type and Default line weight")]
#[given("the user sets Block1:2 line type to Dashed")]
#[given("Block1:2 uses applied Dashed with Scale off")]
#[given(
    "Block1:1 contains an isolated 206.514 mm line and is placed 50 mm above the sketch origin"
)]
#[given("the line in definition Block1 has a saved Dashed type and 0.61 mm weight")]
#[given("Block1:1 has Default color")]
#[when("the user open Properties, select Cyan in Line Color, and choose OK")]
#[when("the user open Geometry Properties for Block1:1, select Cyan in Line Color and choose OK")]
#[when("the user select Cyan and choose Cancel")]
#[then("clearing selection shows the rectangle and inner circle in Cyan")]
#[then("clearing selection shows the block geometry in Cyan")]
#[then("the separate circle remains purple")]
#[then("reopening Geometry Properties shows Cyan")]
#[then("reopening Geometry Properties shows Red")]
#[when("the user undo and redo the accepted color change")]
#[then("undo displays Red and redo displays Cyan after clearing selection")]
#[when("the user select Dashed line type")]
#[then("the dialog stays open with Dashed displayed and Apply disabled")]
#[when("the user click Cancel and reopen properties for the same block instance")]
#[then("Dashed is retained with Red and Default line weight")]
#[when("the user activate Show Format")]
#[then("the block rectangle and its circles display interrupted red outlines")]
#[then("the interrupted appearance returns")]
#[when("the user reopen properties")]
#[then("Dashed and unchecked Scale with disabled 1,00 are retained")]
#[when("the user select Default Line Type, click OK and clear selection")]
#[then("the block outlines display continuous red lines")]
#[then("the continuous appearance returns")]
#[when("the user focus Line Weight and press Alt+Down")]
#[then("line-weight choices and scrollbar are visible")]
#[when("the user select 1,19 mm and click Apply")]
#[then("1,19 mm is displayed with Apply disabled and the dialog stays open")]
#[when("the user close with Cancel and clear selection")]
#[when("the user undo and reopen properties for the same block")]
#[then("Line Weight is Default")]
#[then("Line Type is Default, color is Red and Scale remains off")]
#[when("the user inspect the instance Properties and then definition Properties")]
fn draw_a_b_step_12(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_a_b:12");
}

#[then("both show Default color, Dashed, 0.61 mm and Scale off")]
#[when("the user select Cyan in definition Properties and click Apply")]
#[then("the line becomes cyan and the dialog stays open with Apply disabled")]
#[when("the user cancel and reopen instance Properties")]
#[then("its color field still shows Default")]
#[then("Dashed, 0.61 mm and Scale off remain displayed")]
#[when("the user cancel and click empty canvas")]
#[then("the line remains visibly cyan")]
#[when("the user open Properties from its context menu")]
#[then("Geometry Properties shows Red Line Color and Default Line Type and Line Weight")]
#[then("Scale is unchecked with its 1.00 value disabled")]
#[when("the user open the Line Color list")]
#[given("Scale is unchecked with disabled 1,00 value")]
#[then("Scale remains unchecked with disabled 1,00 value")]
#[then("Scale is unchecked with disabled 1,00 value")]
#[when("the user select Dashed line type and check Scale")]
#[when("the user enter 0 and click Apply")]
#[then("no validation message appears and Scale remains checked with 0,00")]
#[when("the user focus Scale and select its entire value")]
#[when("the user presses minus and 1 as separate keys")]
#[then("-1 is displayed in red")]
#[when("the user dismiss the warning with OK")]
#[then("-1 is selected for correction and Apply remains enabled")]
#[when("the user type 1, uncheck Scale and click Apply")]
#[then("Scale is unchecked with disabled value 1 and Apply is disabled")]
#[then("the dialog stays open with Dashed, Red and Default line weight")]
#[when("the user open Geometry Properties for Block1:2, select Dashed line type and check Scale")]
#[then("the value input and Apply become enabled")]
#[when("the user focus Scale, select the full value and type 0")]
#[then("no validation message appears and Apply becomes disabled")]
#[then("the dialog remains open with 0 displayed")]
#[when("the user close with Cancel and reopen the same instance properties")]
#[then("Scale remains checked and displays 0,00")]
#[then("Dashed, Red and Default line weight remain displayed")]
#[then("the prompt is Select first curve")]
#[then("Select second curve appears")]
#[then("the prompt is Select second curve")]
#[then("the prompt becomes Select second curve")]
#[then("Select second curve remains")]
#[then("Select second curve remains and no connector is committed")]
fn draw_a_b_step_13(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_a_b:13");
}

#[then("the arc is highlighted and Select second curve appears")]
#[then("Select second curve appears and its right endpoint is highlighted")]
#[then("no connector or error dialog is visible")]
#[then("a connector is committed and Ready returns")]
#[then("a connector is committed and Ready appears")]
#[then("Ready appears and the long connecting curve is retained")]
#[then("the interpolation spline changes shape while 41 dimensions are still needed")]
#[then("Ready returns with the original spline shapes visible")]
#[then("no new connector is visible and 112 dimensions are still needed")]
#[then("the original spline shapes remain with no visible new connector")]
#[then("the indicator remains 112 dimensions needed")]
#[then("the connector disappears and the earlier interpolation shape returns")]
#[then("the connector and changed interpolation shape return")]
#[then("the MCAD Software returns to Ready and a straight-looking connector spans the gap")]
#[then("the original line extents remain visible")]
#[then("the gap connector disappears")]
#[then("the connecting curve disappears")]
#[then("the gap connector returns")]
#[then("the connecting curve returns")]
#[then("the connector returns")]
#[then("Ready appears with a second connector at the opposite endpoints")]
#[then("the earlier connector remains visible")]
#[then("only the second connector disappears")]
#[then("the second connector returns")]
#[then("generic constraint controls are available")]
#[given(
    "the user enables Display Curvature, previews changes to both sliders and cancels the settings"
)]
#[when("the user open its context menu and select Display Curvature")]
#[when("the user reopen its context menu")]
#[when("the user click the recorded upper and lower slider tracks separately")]
#[when("the user cancel")]
#[when("the user cancel this unchanged inspection and uncheck Display Curvature")]
#[then("green display lines appear")]
#[then("Display Curvature is checked and Setup Curvature Display is available")]
#[then("a separate Curvature Settings dialog shows two Minimum-to-Maximum sliders")]
#[then("OK, Cancel, and Apply controls are visible")]
#[then("each thumb moves and the green display changes before Apply")]
#[then("the dialog closes and the expanded display extent recedes")]
#[then("both thumbs match their initial near-minimum positions")]
#[then("OK and Apply are disabled until a change is made")]
#[then("the extra green display lines disappear and the bridge remains")]
fn draw_a_b_step_14(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_a_b:14");
}

#[given(
    "the user creates a bridge between the facing line endpoints, undoes it and redoes it in this session"
)]
#[when("the user open Measure and select the connector span away from the source lines")]
#[then("Selection 1 is Curve and length is 63.058 millimeters")]
#[when("the user add the recorded left source line")]
#[then("minimum distance is 0.000 millimeters and source length is 19.597 millimeters")]
#[when("the user close Measure")]
#[then("the connector remains")]
#[given("the user projects the arc and interpolation spline from Sketch1 into Sketch2")]
#[given("Sketch1 visibility is off so the projected sources are isolated")]
#[when(
    "the user invoke Bridge Curve and select the projected arc near its left endpoint at (-40, 0) mm"
)]
#[when("the user select the projected spline near its upper endpoint at (40, 20) mm")]
#[then("Ready returns with a new connector and both projected sources remain visible")]
#[then("the new connector disappears and both projected sources remain")]
#[given("the reconstructed interpolation and control-vertex splines are visible")]
#[given("the two horizontal lines have a visible gap between their facing endpoints")]
#[given("Bridge Curve requests its first curve")]
#[given("Bridge Curve has accepted the lower-left arc near its left end as its first source")]
#[given("the user selects the lower arc near its left end and selects it again")]
#[given("Bridge Curve still requests a second curve")]
#[given(
    "the user creates and accepts a bridge from the fit-point spline near its right end to the control-point spline near its left end in this session"
)]
#[given("the user creates a bridge between the left ends of the two arcs in this session")]
#[given(
    "the user creates a bridge between the left ends of the lower and upper arcs in this session"
)]
#[when("the user open the Create curve dropdown and choose Bridge Curve")]
#[when("the user invoke Bridge Curve and select the interpolation spline near its right end")]
#[when("the user invoke Bridge Curve and select the left interpolation spline")]
#[when("the user click the spline near its right end")]
#[when("the user select the control-vertex spline near its left end")]
#[when("the user select the left line near its right endpoint")]
#[when("the user select the right line near its left endpoint")]
#[when("the user click the lower-left arc near its left end")]
#[when("the user click the opposite side of that same arc")]
#[when("the user select the distinct upper-right arc")]
#[when("the user click the distinct upper-right arc near its left end")]
#[when("the user invoke Bridge Curve and select the lower arc near its right end")]
#[when("the user select the upper arc near its right end")]
#[when("the user dismiss the constraint chooser and press Ctrl+Z")]
#[when("the user press Ctrl+Z after the recorded chooser dismissal")]
#[when("the user inspect the first join glyph context menu")]
fn draw_a_b_step_15(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "draw_a_b:15");
}

#[given(
    regex = r#"^`fixtures/cad/arc-tangent/(line-start|line-measurement|major-start|major-radius)\.opd` is open$"#
)]
#[when(regex = r#"^the user chooses candidate ([12])$"#)]
#[given(
    regex = r#"^(?:a copy of )?`fixtures/cad/auto-dimension/([a-z0-9-]+)\.opd` is open in an editable sketch$"#
)]
#[then(regex = r#"^the dialog displays ([0-9]+) Dimensions Required$"#)]
#[then(regex = r#"^Dimensions Required (?:displays|becomes|returns to|remains) ([0-9]+)$"#)]
#[then(regex = r#"^a green diagonal diameter annotation labelled ([0-9.]+) appears$"#)]
#[given(
    expr = "a disposable copy of the native fixture {string} is open with Sketch3 being edited"
)]
#[given(
    regex = r#"^the sketch has (\d+) dimensions needed(?: and contains a left interpolation spline)?$"#
)]
fn draw_a_b_step_16(world: &mut BddWorld, _a0: String) {
    driver::verify_sketch_live(world, "draw_a_b:16");
}

#[given(
    regex = r#"^the sketch contains one undimensioned (circle|line) and displays ([0-9]+) Dimensions Required$"#
)]
#[given(
    regex = r#"^a (?:writable )?copy of `(fixtures/cad/bridge-curve/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited$"#
)]
fn draw_a_b_step_17(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_sketch_live(world, "draw_a_b:17");
}
