// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`constrain_g_k_1`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/geometry-format/line-circles-71dof.opd` is open with Sketch1 being edited"
)]
#[given("the user sets selection priority to Select Face and Edges")]
#[given("Select Face and Edges permits selecting the circle")]
#[when("the user select that circle, choose Red in Format and click empty canvas")]
#[then("the unselected circle outline is red")]
#[then("neighboring geometry retains their existing colors")]
#[then("the references show no visible circle displacement")]
#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies BORDER, Red and 3.99 mm to the lower circle"
)]
#[given("the user clears the selection")]
#[given("Format shows BORDER, Red and 3.99 mm")]
#[when("the user choose Blue and create a line with two canvas clicks")]
#[when("the user press Escape to leave Line")]
#[then("the new line remains with a blue interrupted outline")]
#[when("the user select that line and expand Format")]
#[then("its fields display BORDER, Blue and 3.99 mm")]
#[when("the user select the earlier red circle and inspect Format")]
#[then("its fields still display BORDER, Red and 3.99 mm")]
#[given("the user opens Format, selects the custom-color entry and expands Define Custom Colors")]
#[given("the expanded custom Color dialog has been opened from Select")]
#[then("the Color dialog closes and the sketch is visible")]
#[then("no new color assignment is established by this sequence")]
#[given("the user assigns Red to the upper circle in this session")]
#[given("the upper circle has an assigned Red appearance")]
#[then("the upper circle outline is purple")]
#[then("the upper circle outline is red again")]
#[given("the user assigns Red to the upper circle and enables Show Format")]
#[given("the circle has an assigned Red color and Show Format displays it")]
#[when("the user toggle Show Format off and on")]
#[then("the circle uses its default purple appearance while formatting is hidden")]
#[then("its assigned red appearance returns when formatting is shown")]
#[given("the user selects the lower circle, assigns Red, and reselects its perimeter")]
#[given("the lower circle is selected by its perimeter")]
#[when("the user expand Format and select Dashed from the line type dropdown")]
#[when("the user click empty canvas to clear selection")]
#[then("the circle displays a red dashed outline")]
#[then("adjacent continuous curves remain continuous")]
#[given("the user assigns Red and Dashed to the lower circle, then selects its perimeter")]
#[given("the dashed circle is selected")]
#[when("the user choose 0.51 mm from the line weight dropdown")]
#[when("the user reopen the Format panel")]
fn constrain_g_k_step_1(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:1");
}

#[then("the fields display Dashed, Red and 0.51 mm")]
#[when("the user issue the Undo twice and reselect the circle")]
#[then("the fields show Dashed, Red and Default weight")]
#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies it with Red and Default weight to the lower circle"
)]
#[given("that circle is selected")]
#[when("the user open the weight dropdown and scroll its bounded popup to the bottom")]
#[then("the final displayed choice is 3.99 mm")]
#[when("the user click that choice and reopen Format")]
#[then("the selected circle shows a thicker outline")]
#[then("the fields display BORDER, Red and 3.99 mm")]
#[then("no error dialog is visible")]
#[given(
    "the user clears the selection, changes the current color to Blue and creates a separate line"
)]
#[given("the new line has BORDER, Blue and 3.99 mm formatting")]
#[when("the user toggle Show Format off")]
#[then("the lower circle displays a complete thin continuous purple outline")]
#[then("the new line displays a thin continuous purple segment")]
#[when("the user toggle Show Format on and observe the settled view")]
#[then("the circle returns to its thick red interrupted BORDER display")]
#[then("the line returns to its Blue interrupted display")]
#[given("the upper line has Default type, color and weight")]
#[when("the user assign Dashed and clear selection")]
#[then("the upper line displays a dashed outline")]
#[when("the user undo, reselect the line and inspect Format")]
#[then("its line type is Default")]
#[when("the user redo, reselect and inspect Format")]
#[then("its line type is Dashed with Default color and weight")]
#[given(
    "the user selects the upper line, assigns Dashed and leaves its color and weight at Default"
)]
#[given("the selected upper line has Dashed type and Default weight")]
#[when("the user assign 0.61 mm and inspect Format")]
#[then("the weight field displays 0.61 mm")]
#[when("the user undo the weight change")]
#[then("the no-selection ribbon still displays 0.61 mm")]
#[when("the user reselect the line and inspect Format")]
#[then("the weight is Default and the type remains Dashed")]
#[when("the user redo and finally reselect and inspect the line")]
#[then("the weight is 0.61 mm and the type remains Dashed")]
#[given("the user uses Measure to verify the upper line and then closes Measure")]
#[given("Measure reports the upper line length as 43.670 mm")]
#[given("the status reports 71 dimensions needed")]
#[then("the status still reports 71 dimensions needed")]
fn constrain_g_k_step_2(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:2");
}

#[when("the user assign Dashed and 0.61 mm and use Undo and Redo")]
#[when("the user measure the same line")]
#[then("its displayed length is 43.670 mm at precision 3.123")]
#[given(
    "the user assigns Dashed and 0.61 mm to the upper line while leaving its color at Default, then clears selection"
)]
#[when("the user reselects that same upper line and expands Format")]
#[then("the fields show Dashed, Default color and 0.61 mm weight")]
#[when("empty canvas is clicked")]
#[then("the panel closes and selection clears")]
#[then("no property assignment is made")]
#[given("the user expands the Format panel")]
#[given("an editable sketch with the Format panel expanded")]
#[when("the user open the color dropdown")]
#[then("Default, Black, Red, Yellow, Green, Cyan, Blue, Magenta, White and Select are offered")]
#[then("the Color dialog shows Basic colors, Custom colors, OK, Cancel and Define Custom Colors")]
#[when("the user expand Define Custom Colors")]
#[then("a color spectrum and luminance slider are displayed")]
#[then("Hue, Sat, Lum, Red, Green and Blue fields and Add to Custom Colors are available")]
#[then("the Color dialog closes without a new color choice")]
#[when("the user open and scroll the line-weight dropdown through its full captured range")]
#[then("Default and 0.00, 0.05, 0.10, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30 and 0.36 mm are offered")]
#[then("0.41, 0.51, 0.53, 0.61, 0.71, 0.79, 0.89, 0.99, 1.07 and 1.19 mm are offered")]
#[then("1.40, 1.57, 2.01, 2.79 and 3.99 mm are offered")]
#[then("the list is dismissed without selecting a weight")]
#[given("the user selects the lower circle and applies Dashed and Red")]
#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as the line type definition file"
)]
#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a candidate definition file"
)]
#[when("the user open Format line type Other and click Load")]
#[then("Load Line Types shows a definition file and available line types")]
#[then("OK is disabled until a line type is selected")]
#[when("the user browses to `fixtures/cad/geometry-format/scenario-lines.lin` and opens it")]
#[when("the user selects BORDER and accepts Load")]
#[then("Select Line Type contains the highlighted BORDER definition")]
#[when("the user accept that selection and later reselect the circle after Undo and Redo")]
#[then("the ribbon displays BORDER with Red color and Default weight")]
#[given(
    "the user selects the lower circle and loads and applies BORDER from `fixtures/cad/geometry-format/scenario-lines.lin`"
)]
#[given("the just-accepted loaded line type is represented as Other in the ribbon")]
#[when("the user reopen the line type menu and choose the current Other entry")]
#[then("the menu closes without opening Select Line Type")]
#[then("a settled observation confirms no line type dialog is visible")]
#[given("the user selects the upper line, applies Dashed and opens Select Line Type through Other")]
fn constrain_g_k_step_3(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:3");
}

#[given(
    "the line type browser starts in a disposable copy of `fixtures/cad/geometry-format/browser-environment`"
)]
#[given("a disposable copy of `fixtures/cad/geometry-format/browser-environment` is available")]
#[when("the user click Load and then Browse")]
#[when("the user clicks Load and then Browse")]
#[then("the line type definition selector shows the available LIN files")]
#[then("the filename field initially shows acadiso")]
#[then("Load Line Types returns with no available row selected and OK disabled")]
#[when("the user navigates the definition selector to the disposable folder")]
#[then("the selector shows `acadiso.lin` and `scenario-lines.lin`")]
#[when("the user clicks Cancel without opening a definition file")]
#[given(
    "the user selects the upper line, applies Dashed and 0.61 mm, and leaves its color at Default"
)]
#[given("the user opens Format line type Other, clicks Load and then Browse")]
#[when("the user select the candidate definition file and click Open")]
#[then("Load Line Types shows the available definitions with OK disabled")]
#[when("the user select CENTER")]
#[when("the user cancel Load Line Types and cancel Select Line Type")]
#[when("the user cancel both dialogs")]
#[when("the user expand Format for the still-selected upper line")]
#[then("its properties remain Dashed, Default color and 0.61 mm")]
#[given(
    "`fixtures/cad/geometry-format/inventory-candidate.lin` is available as the definition file"
)]
#[given("the user selects the upper line and opens Format line type Other")]
#[given("Select Line Type is open with By Layer at the top")]
#[when("the user page its scrollbar through the middle to the bottom")]
#[then("its last row is Double Dash Triple Dot")]
#[then("the current fixture list has no BORDER row")]
#[when("the user clicks Load, browses to the candidate definition file and opens it")]
#[when("the user pages the available list to its end")]
#[then("the definition inventory extends through ACAD_ISO15W100")]
#[then("OK remains disabled because no definition is selected")]
#[then("the sketch returns without a new line type assignment")]
#[when("the user open Format color Select and expand Define Custom Colors")]
#[when(
    "the user clicks the spectrum at 33/176 of its width from the left and 55/193 of its height from the top"
)]
#[then("Hue is 43 and Sat is 174 while Lum is 0 and RGB remains black")]
#[when("the user clicks the luminance track at 95/193 of its height from the top")]
#[then("Lum is 123 and RGB is 207, 221, 40")]
#[then("the settled reference shows the top edge yellow-green and other edges purple")]
#[given("the first Custom Colors swatch is blank in this application session")]
#[when("the user select the upper horizontal segment")]
#[when("the user enter Red 12, Green 234 and Blue 56 using separate inputs")]
#[then("the preview is green and Hue 88, Sat 217, Lum 118 are displayed")]
fn constrain_g_k_step_4(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:4");
}

#[when("the user click Add to Custom Colors")]
#[then("the first previously blank custom swatch becomes green and the dialog remains open")]
#[when("the user click OK and clear selection")]
#[then("the upper segment is green while the lower segment remains purple")]
#[when("the user Undo then Redo")]
#[then("the upper segment returns to purple then green respectively")]
#[when("the user reselect the upper segment and expand Format")]
#[then("its color shows (12)(234)(56) with pattern and weight Default")]
#[when(
    "the user select the upper segment, expand Format, open Color Select and Define Custom Colors"
)]
#[when("the user select the upper segment, open Color Select and expand Define Custom Colors")]
#[when("the user enter RGB 12, 234, 56 and click Add to Custom Colors")]
#[when("the user click OK to accept the color")]
#[then("the upper segment has the accepted custom color")]
#[then("the accepted segment color is RGB 12, 234, 56")]
#[then("the segment has accepted custom color (12)(234)(56)")]
#[when("the user reopen the color dropdown")]
#[then("a custom (12)(234)(56) entry is shown")]
#[when("the user open Select again")]
#[then(
    "the first Custom colors swatch is green while the basic black swatch is initially highlighted"
)]
#[when("the user select the first custom swatch and expand Define Custom Colors")]
#[then("RGB 12, 234, 56 and Hue 88, Sat 217, Lum 118 are recalled")]
#[when("the user enter RGB 12, 234, 56, add it to Custom Colors and click OK")]
#[when("the user reopen Color Select and Define Custom Colors")]
#[when("the user press 0 to insert a leading zero in Hue")]
#[then("Hue displays 088 and the preview remains green")]
#[when("Ctrl+A selects Hue and 0 replaces it")]
#[then("Hue is 0 and RGB displays 235, 12, 12 with a red preview")]
#[when("the user click Cancel and expand Format")]
#[then("the selected segment still shows its accepted color (12)(234)(56)")]
#[when("the user expand Format and choose Default from the color dropdown")]
#[then("the color selector displays Default")]
#[then("the segment has the purple default appearance")]
#[then("the Ready status remains unchanged from the fixture's initial state")]
#[given("`fixtures/cad/geometry-properties/start.opd` is open with Sketch1 being edited")]
#[when("the user expand Format and open the first Default selector")]
#[then("a scrollable list shows line-pattern names and samples")]
#[when("the user press Escape and open the bottom Default selector")]
#[then("a scrollable list shows line weights in millimeters")]
#[then("the selector still displays Default")]
#[when("the user expand Format and open the color selector")]
fn constrain_g_k_step_5(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:5");
}

#[when("the user choose Select")]
#[then("the owned Color dialog shows basic and custom color palettes")]
#[when("the user click Define Custom Colors")]
#[then("the dialog expands to show the spectrum and HSL and RGB fields")]
#[then("the Color dialog closes without accepting a color")]
#[when("the user select the top edge of the first rectangle away from constraint glyphs")]
#[when("the user select the top edge of the first rectangle")]
#[when("the user expand Format and choose Red from the color selector")]
#[when("the user clear selection with an empty-canvas click")]
#[when("the user clear selection")]
#[when("the user click OK and clear the edge selection")]
#[then("only that top edge is visibly red among the rectangle edges")]
#[then("the top edge is purple again and both rectangles remain")]
#[then("the top edge returns to purple and both rectangles remain")]
#[when("the user expand Format and choose Dashed in its first selector")]
#[then("the top edge is visibly dashed and its other edges are continuous")]
#[then("the top edge is continuous again")]
#[when("the user choose 0.61 mm in the Format line-weight selector")]
#[when("the user reopen Format after applying the weight")]
#[then("the selected edge's weight selector displays 0.61 mm")]
#[when("the user clear selection and press Control Z")]
#[when("the user reselect the same edge and expand Format")]
#[then("the weight selector displays Default")]
#[then("both rectangles remain")]
#[given("an editable sketch with an eligible line or arc path")]
#[given(
    "the user starts Geometry Text on the upper arc, enters REA, applies it with Update, selects the second Direction, and applies it with Update"
)]
#[given("REA follows the selected arc after Update")]
#[given("the second Direction has been applied with Update")]
#[when("the user select the first Direction and click OK")]
#[then("the first Direction is applied and the dialog closes to Ready")]
#[given(
    "the user creates red Geometry Text on the oblique line, accepts it, and starts Geometry Text again so it requests an alignment path"
)]
#[given("Geometry Text is waiting for alignment geometry")]
#[when("the user double-click the existing red text glyph")]
#[then("no Geometry Text dialog opens and path selection remains active")]
#[when("the user click the upper arc")]
#[then("an empty Geometry Text dialog opens for that arc")]
#[given("the user starts Geometry Text and selects the upper horizontal line")]
#[given("the upper horizontal path is selected for new Geometry Text")]
#[when("the user enter y and click Cancel before Update")]
#[then("the dialog closes without retaining the new y")]
fn constrain_g_k_step_6(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:6");
}

#[given(
    "the user starts Geometry Text on the upper arc, enters REA and clicks Update, selects the second Direction and clicks Update, then selects the first Direction and accepts with OK in this session"
)]
#[given("the arc workflow has initial and reversed Update states and a final accepted direction")]
#[when("the user press Ctrl+Z three times with a reference after each key")]
#[then("the reversed state and initial state and absence of arc text appear in order")]
#[when("the user press Ctrl+Y three times with a reference after each key")]
#[then("those applied states are restored in order")]
#[given(
    "the user creates Geometry Text ab followed by a degree symbol on the oblique line, selects Fit Text, applies red formatting and accepts it"
)]
#[given("red fitted ab-degree text exists on the oblique line")]
#[when("the user start Geometry Text and select the new upper arc")]
#[then("the editor is empty with OK and Update disabled")]
#[then("it shows Tahoma size 3.05 mm and purple color")]
#[then("it shows offset zero and Stretch 100 and first Direction and first Position")]
#[then("Start Angle zero is enabled")]
#[given("an editable sketch and an oblique line without Geometry Text")]
#[when("the user start Geometry Text and select the fixture oblique line")]
#[then("Geometry-Text opens with an empty editor and disabled OK and Update controls")]
#[then("Start Angle is disabled for this line path")]
#[when("the user focus the editor and type x")]
#[then("OK and Update become enabled")]
#[when("the user click Update")]
#[then("x appears along the line while the dialog stays open")]
#[then("the dialog closes and x remains on the path at Ready")]
#[then("the applied x is removed")]
#[then("x returns to the same visible line-path position")]
#[given(
    "the user creates Geometry Text x on the oblique line, applies it with Update and closes the dialog"
)]
#[given("a sketch with x already applied to a separate oblique line")]
#[when("the user invoke Geometry Text and select the fixture horizontal line")]
#[then("Geometry-Text opens with an empty editor")]
#[when("the user focus the editor and type y")]
#[then("y appears in the editor and OK and Update become enabled")]
#[then("y is not yet displayed on the line")]
#[when("the user click Cancel without Update or OK")]
#[then("the sketch returns Ready with no visible y text")]
#[then("the previously applied x remains")]
#[given(
    "the user starts Geometry Text on the upper arc, enters a, and clicks Update with Start Angle 0 while leaving the editor open"
)]
#[given("a follows the upper arc at Start Angle zero")]
#[when("the user replace Start Angle with 30 using separate digit keys")]
#[then("the canvas remains at its previous placement")]
#[then("a moves along the arc toward its top")]
#[when("the user select second Position and click Update")]
fn constrain_g_k_step_7(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:7");
}

#[then("the glyph appears inside the arc with changed orientation")]
#[given(
    "the user starts Geometry Text on the upper arc, enters a, sets Start Angle to 30, leaves Stretch at 100, and clicks Update"
)]
#[given("the arc text is applied with angle 30 and Stretch 100")]
#[when("the user replace Stretch with zero and press Tab")]
#[then("a warning states that the expression evaluates out of the expected range")]
#[when("the user acknowledge the warning and correct the selected zero to 1")]
#[when("the user Cancel without Update")]
#[when("the user reopen the arc text")]
#[then("Start Angle displays 30.00 degrees and Stretch displays 100")]
#[then("the second Position remains selected")]
#[given(
    "the user creates ab Geometry Text on the horizontal line, selects Fit Text, clicks Update, accepts it and reopens the text for editing"
)]
#[given("the existing fitted ab content is open in Geometry-Text")]
#[when("the user focus the editor and select both characters")]
#[when("the user select Bold, Italic and Underline separately")]
#[then("the selected editor text changes while the applied canvas remains unchanged")]
#[when("the user select the observed 6.10 mm size row")]
#[when("the user open Color, select a red swatch, and accept Color")]
#[then("the editor is enlarged and the color swatch is red")]
#[then("the canvas displays the combined larger red emphasized and underlined glyphs")]
#[given(
    "the user creates purple fitted ab text on the horizontal line, then applies Bold, Italic, Underline, 6.10 mm size and red color with Update while leaving the editor open"
)]
#[given("the combined red formatting was applied with Update")]
#[then("the formatted Geometry Text remains at Ready")]
#[then("the prior smaller purple glyphs return")]
#[then("the red formatted glyphs return")]
#[then("the solver count remains 47 dimensions needed")]
#[given(
    "the user creates ab Geometry Text on the horizontal line, accepts it, reopens it and places the caret at the end"
)]
#[given("the reopened editor contains ab with the caret at its end")]
#[when("the user open the font list and choose Times New Roman")]
#[when("the user open the symbol palette and choose degree")]
#[then("the editor contains ab followed by degree")]
#[then("the canvas retains its prior text until Update")]
#[then("the degree is included in the on-path rendering")]
#[given(
    "the user starts Geometry Text on the horizontal line, enters ab and applies it with Update while leaving the editor open"
)]
#[given("applied Geometry Text follows the upper horizontal line")]
#[when("the user activate Geometry and select the separate oblique line")]
#[then("the new line is highlighted and the text remains on the old path")]
#[then("the existing text relocates to the oblique line")]
#[given("the sketch reports 47 dimensions needed")]
#[when("the user select Geometry Text and its upper horizontal line")]
#[then("the empty Geometry-Text editor disables OK and Update")]
fn constrain_g_k_step_8(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:8");
}
