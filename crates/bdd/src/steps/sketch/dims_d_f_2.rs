// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`dims_d_f_2`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("General Dimension requests geometry again")]
#[when("the user invoke General Dimension and click the d45 annotation")]
#[when("the user type 8 in place of its selected expression")]
#[then("the editor closes and General Dimension requests geometry")]
#[then("the editor shows 6 mm")]
#[then("the editor and General Dimension close and the MCAD Software is Ready")]
#[given(
    "the user opens Application Options, selects Sketch, enables Auto scale sketch geometries on initial dimension, and applies the setting"
)]
#[given("the sketch contains a center-point circle and other geometry")]
#[when("General Dimension selects the circle edge and places a diameter annotation")]
#[then("Edit Dimension d0 opens with its value selected")]
#[when("8 then Enter are pressed")]
#[then("the 8 mm diameter is accepted")]
#[then("existing sketch geometry visibly changes scale and placement")]
#[given("the circle radius has been converted to driven (15)")]
#[given("the converted radius displays (15)")]
#[given("the circle radius annotation is driven and displays (15)")]
#[when("the user select it while General Dimension is active")]
#[when("the user start General Dimension and select the annotation")]
#[then("Driven Dimension d74 displays selected 15.000 mm in a gray field")]
#[then("Driven Dimension d74 shows selected 15.000 mm")]
#[then("the displayed value remains 15.000 mm")]
#[when("the user press Escape and then Escape as separate actions")]
#[then("the dialog closes and the command returns to Ready")]
#[given("diameter 40 controls the circle and its radius displays (20)")]
#[given("diameter 40 controls the circle and the radius displays (20)")]
#[given("the circle radius is driven (20) and diameter 40 is present")]
#[when("the user clear checked Driven Dimension from the radius menu")]
#[when("the user right-click the radius and clear checked Driven Dimension")]
#[when("clear checked Driven Dimension in the radius annotation menu")]
#[then("Change Style of Multiple Sketch Objects opens with an error tree")]
#[when("expand the resulting error tree")]
#[when("the user expand the tree")]
#[then("the diagnostic says changing this dimension to Normal would over-constrain the sketch")]
#[then("the error says changing this dimension to Normal would over-constrain the sketch")]
#[then("diameter 40 and driven radius (20) remain visible")]
#[then("diameter 40 and radius (20) remain visible")]
#[given("the circle has a driving radius of 15")]
#[when("the user choose Driven Dimension in its annotation menu")]
#[then("the annotation becomes (15) without visible circle movement")]
#[then("the displayed value changes to (15) without visible circle movement")]
fn dims_d_f_step_9(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:9");
}

#[when("the user place its diameter dimension and enter 4 then 0 then Return")]
#[then("the circle enlarges and the driven radius updates to (20)")]
#[when("the user exit General Dimension, open Measure and select the circle")]
#[then("Measure reports diameter 40.000 mm and radius 20.000 mm")]
#[when("the user close Measure and undo the diameter value edit")]
#[then("the smaller circle, diameter 30 and radius (15) return")]
#[then("the larger circle, diameter 40 and radius (20) return")]
#[when("the user delete diameter 40 through its dimension-line marking menu")]
#[then("radius 20 is displayed without parentheses or a warning")]
#[then("the circle does not visibly move")]
#[when("the user undo and then redo as separate actions")]
#[then("the annotation changes to (20) and then 20 respectively")]
#[given(
    "the user deletes the diameter, converts the radius to driving, then undoes the conversion in this session"
)]
#[when("the user right-click its annotation and choose Delete")]
#[then("its annotation and leader disappear while the circle remains visible")]
#[then("they disappear again while the circle remains visible")]
#[then("(20) and the leader return")]
#[given("the line has driving component dimensions 20 and 50")]
#[when("the user start General Dimension, select its curve and explicitly choose Aligned")]
#[when("place the length annotation")]
#[then("Create Linear Dimension warns that adding this dimension will over-constrain the sketch")]
#[then("the dialog offers Cancel and Accept to create a Driven Dimension")]
#[when("the user click Accept")]
#[then("the annotation displays (53.852) while 20 and 50 remain visible")]
#[given("the user converts the driving 8 mm aligned annotation to driven in this session")]
#[when("the user undo its conversion")]
#[then("its parentheses disappear")]
#[when("the user redo its conversion")]
#[then("(8) returns without visible line movement")]
#[given(
    "the user creates the redundant aligned dimension by accepting the driven option and exits General Dimension in this session"
)]
#[then("the new annotation disappears while the line and component dimensions 20 and 50 remain")]
#[then("the (53.852) annotation returns")]
#[given("the sloping line already has a driving aligned annotation of 8 mm")]
#[given("the sloping line retains its driving aligned annotation of 8 mm")]
#[when("General Dimension places another dimension without explicitly choosing Aligned")]
#[then("the editor opens for a horizontal dimension at 6.5750132 mm")]
#[when("Escape closes the editor and a second Escape exits General Dimension")]
#[then("the new annotation remains visible")]
#[when("Undo is pressed")]
#[then("the new annotation disappears")]
fn dims_d_f_step_10(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:10");
}

#[when(
    "General Dimension selects the same line, explicitly chooses Aligned and places another dimension"
)]
#[then("Create Linear Dimension reports Sketch dimension already exists and offers Cancel")]
#[when("Cancel is clicked and Escape is pressed twice")]
#[when("Shift+F10 opens selection priority choices")]
#[when("Annotation Priority is selected")]
#[when("the annotation is selected and its right-click marking menu is opened")]
#[then("Driven Dimension is offered")]
#[when("Driven Dimension is chosen")]
#[then("the annotation changes from 8 to (8) without visible line movement")]
#[given(
    "Document Settings is open with Show Tolerance selected and Use Standard Tolerancing Values checked"
)]
#[when("an Angular row with precision 0.12 and tolerance 2 deg is confirmed with OK")]
#[when("two oblique curves are selected in a cleared General Dimension command")]
#[when("the angular d79 annotation is placed and its initial value is accepted with Return")]
#[then("the annotation displays 149.35 plus/minus 2.00")]
#[given("d79 displays 149.35 plus/minus 2.00")]
#[then("the annotation again displays 149.35 plus/minus 2.00")]
#[when("d79 Dimension Properties is opened")]
#[then("precision is 0.12 and Tolerance Type is Default")]
#[then("the disabled Upper and Lower magnitude fields display 2.00 deg")]
#[then("the immediate disabled tolerance fields still display 2.00 deg")]
#[then("Document Settings retains Angular precision 0.12 and tolerance 2 deg")]
#[given(
    "the user enables Show Tolerance, Use and Export and applies an Angular 0.12 row with tolerance 2 degrees"
)]
#[given("the user applies an Angular 0.12 standard tolerance row with magnitude 2 degrees")]
#[then("the annotation displays 149.35 without the tolerance suffix")]
#[then("Export remains checked and the Angular table row remains present")]
#[then("the dialog closes and the annotation again displays 149.35 plus/minus 2.00")]
#[given("Dimension Properties is open for angular d79 and parameter d63 is already used")]
#[when("its selected Name is replaced with d63 using individual key presses")]
#[then("Set Dimension and Tolerance Settings reports a command failure")]
#[when("the failure tree is expanded")]
#[when("Cancel dismisses the error")]
#[then("Dimension Properties remains open with d63 selected in Name")]
#[given("a failed attempt to rename d79 to the existing d63 has returned to Dimension Properties")]
#[when("the selected Name is replaced with slash and Apply is clicked")]
#[when("the error is dismissed and Dimension Properties is canceled")]
#[when("the angular annotation properties are reopened")]
#[then("Name is d79 and the annotation retains 149.35 plus/minus 2.00")]
#[given(
    "Dimension Properties is open for d79 at precision 0.12, displaying 149.35 plus/minus 2.00"
)]
#[when("per-dimension precision 0.123 is selected and Apply is clicked")]
#[then("the annotation displays 149.350 without a tolerance suffix")]
fn dims_d_f_step_11(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:11");
}

#[then("precision remains 0.123 and Default Upper and Lower display 0.00 deg")]
#[then("nominal Value remains 149.349828 deg")]
#[when("precision 0.12 is selected and OK is clicked")]
#[given("Show Tolerance, Use and Export are checked")]
#[when("Export is cleared and Apply clicked")]
#[then("Use remains checked and the rows remain present")]
#[then("the visible angular and linear tolerance annotations remain")]
#[when("Cancel closes the applied dialog and d96 Properties is reopened")]
#[then("d96 remains Default with disabled Upper and Lower magnitudes 1.000 mm")]
#[then("Use is checked and Export is unchecked")]
#[then("Linear 0.123 with 1 mm and Angular 0.12 with 2 deg remain")]
#[when("Export is checked and OK clicked")]
#[then("the dialog closes with the initial checkbox combination restored")]
#[given(
    "the user enables Export Standard Tolerance Values and disables Use Standard Tolerancing Values in Document Settings"
)]
#[when("Manage > Parameters is opened")]
#[then(
    "model rows and reference rows are shown with their equations, nominal values and model values"
)]
#[when("the vertical scrollbar is dragged to the bottom")]
#[then("Reference Parameters includes d78 with nominal and model value 67.082039 mm")]
#[then("the displayed User Parameters section is empty")]
#[given("Use and Export standard tolerances are checked")]
#[given(
    "Use and Export are checked and the user generates a baseline All Parameters XML file in this session"
)]
#[when("Parameters Export to XML and Options are opened")]
#[then("All Parameters is selected and Key Parameters Only is also offered")]
#[when("OK and Save are performed")]
#[then("Part1-params.xml is generated with 82 parameter records")]
#[then("Document Settings confirms Use and Export checked")]
#[when("Export is cleared and OK commits it")]
#[when("Parameters XML is generated again")]
#[then("the generated file is byte-identical to the retained baseline")]
#[given("Use is on and Export is off")]
#[given("Use is checked and Export is clear")]
#[when("Sketch1 is finished and Document Properties is opened")]
#[when("Custom is selected")]
#[then("the Custom properties list is empty")]
#[when("Close is clicked")]
#[then("the document remains available without a Custom property edit")]
#[when("Document Properties and Custom are opened")]
#[then("PartAngTol2 is Text with value 2 deg")]
#[then("PartLinTol3 is Text with value 1 mm")]
#[when("Close then Control+S are performed")]
fn dims_d_f_step_12(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:12");
}

#[then("the document returns Ready and the saved native checkpoint is retained")]
#[when("the user choose Limits/Fits-Show Tolerance")]
#[then("manual upper and lower fields are disabled and Hole and Shaft selectors are available")]
#[then("the initial H7 Hole with Shaft N/A shows upper 0.012 mm and lower 0.000 mm")]
#[when("the user change Hole to H8")]
#[then("upper changes to 0.018 mm and lower remains 0.000 mm")]
#[when("the user click Cancel without Apply")]
#[then("the fit trial closes without committing it")]
#[given("Dimension Properties is open for the d63 component at nominal 30 mm")]
#[given("Dimension Properties is open for d63 at nominal 30 mm with Default tolerance")]
#[given("the user opens Dimension Properties for d63")]
#[when("Limits/Fits-Show Tolerance is selected and Shaft zc7 is applied")]
#[then("the annotation displays 30 zc7 with stacked positive 0.239 and 0.218")]
#[then("the annotation retains 30 zc7 with the two positive tolerance numbers")]
#[then("30 zc7 and positive 0.239 and 0.218 return")]
#[then("the annotation retains nominal 30 with the shaft-fit deviations")]
#[when("Cancel closes Properties and Properties is reopened")]
#[then("the applied shaft choice and calculated tolerance magnitudes remain")]
#[then("the selected type, shaft and tolerance numbers persist")]
#[then("Hole H7 and Shaft N/A show upper 0.021 mm and lower 0.000 mm")]
#[when("the user select shaft zc7 from its visible choices")]
#[then(
    "Hole changes to N/A and the displayed magnitudes are upper 0.239 mm and lower 0.218 mm with positive signs"
)]
#[when("the user click Apply and then Cancel")]
#[given(
    "the user applies shaft fit zc7 to d63, closes Properties, then reopens and closes Properties without changes"
)]
#[given("the shaft-fit annotation remains")]
#[then("the annotation displays plain 30")]
#[given("d63 has nominal 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal value 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal 30 mm and shaft zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 uses Nominal evaluated size and shaft zc7 at nominal 30 mm")]
#[given("d63 has nominal 30 mm with Hole N/A and Shaft zc7")]
#[when("Upper is selected in Dimension Properties")]
#[then("Value remains 30 mm before Apply")]
#[then("the disabled Value field shows 30.239 mm")]
#[then("Value shows 30.239 mm before Apply")]
#[then("Upper remains selected and Value shows 30.239 mm")]
#[given("the line endpoints have nominal component separations 30 mm and 60 mm")]
#[given("the user opens Dimension Properties, selects Upper, clicks Apply and closes the dialog")]
#[when("the two component-controlled line endpoints are measured")]
#[then("their distance is 67.082 mm with Delta Y 30 mm and Delta Z 60 mm")]
fn dims_d_f_step_13(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:13");
}

#[then("their displayed positions match the nominal fixture measurement")]
#[given("Dimension Properties shows the applied Upper value 30.239 mm")]
#[when("Lower is selected")]
#[then("Value still shows 30.239 mm before Apply")]
#[then("Value shows 30.218 mm")]
#[given("Lower has been applied with Value 30.218 mm")]
#[then("Value remains 30.218 mm before Apply")]
#[when("Median is selected")]
#[then("the disabled Value field shows 30.2285 mm")]
#[given("Dimension Properties shows Median applied with Value 30.2285 mm")]
#[then("Value remains 30.2285 mm before Apply")]
#[when("the yellow circle identified by the Nominal tooltip is selected")]
#[when("Limits/Fits-Show Size Limits is selected")]
#[then("the disabled upper and lower fields show 30.239 mm and 30.218 mm")]
#[then("the annotation shows 30 zc7 with stacked size limits 30.239 and 30.218")]
#[when("Limits/Fits-Stacked is selected and applied")]
#[then("the annotation shows 30 zc7 without the numeric size-limit stack")]
#[then("the annotation again shows 30 zc7")]
#[when("Limits/Fits-Linear is selected and applied")]
#[given("Dimension Properties is open for d63 at nominal 30 mm")]
#[given("Dimension Properties is open for d63 with applied deviations +0.200 and -0.100 mm")]
#[when("Basic is selected and Apply is clicked")]
#[then("the annotation shows 30 inside a rectangular box")]
#[then("Upper and Lower numeric fields and fit selectors are disabled")]
#[then(regex = r#"^Value shows 30\.000 mm(?: after each Apply| after Apply)?$"#)]
#[then("nominal Value remains 30.000 mm")]
#[when("MAX is selected and applied")]
#[then("its annotation shows 30 MAX")]
#[when("MIN is selected and applied")]
#[then("its annotation shows 30 MIN")]
#[when("Deviation is selected")]
#[when("Upper is replaced with 0.2 and Lower with 0.1")]
#[when("the Lower sign is toggled from plus to minus")]
#[then("the annotation shows nominal 30 with +0.2 above -0.1")]
#[then("the dialog shows Upper plus 0.200 mm and Lower minus 0.100 mm")]
#[when("Limits-Stacked is selected")]
#[then("Upper displays 30.200 mm and Lower displays 29.900 mm")]
#[then("the annotation shows 30.2 above 29.9")]
#[when("Limits-Linear is selected and applied")]
#[then("the annotation shows 29.9 - 30.2 on one line")]
fn dims_d_f_step_14(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:14");
}

#[given("the user opens d63 Dimension Properties, selects Limits-Linear and applies it")]
#[given("Upper is 30.200 mm and Lower is 29.900 mm")]
#[when("the complete Upper text is replaced with 31 and Apply is clicked")]
#[then("Upper shows 31.000 mm and the annotation shows 29.9 - 31")]
#[then("Limits-Linear retains Upper 31.000 mm and Lower 29.900 mm")]
#[given("Limits-Linear shows Upper 31.000 mm and Lower 29.900 mm")]
#[given(
    "the user opens d63 Dimension Properties, applies Limits-Linear and changes Upper to 31 mm"
)]
#[when("Upper is replaced with 28 and Apply is clicked")]
#[then("the dialog shows Upper 28.000 mm and Lower 29.900 mm without a warning")]
#[then("the annotation shows 29.9 - 28")]
#[then("the annotation returns to 29.9 - 28")]
#[given(
    "the user opens d63 Dimension Properties and applies Limits-Linear with Upper 31 mm and Lower 29.9 mm"
)]
#[given("the user changes Upper to 28 mm and applies it in this session")]
#[when("Cancel closes the dialog and Undo is invoked")]
#[then("the annotation returns to 29.9 - 31")]
#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear, applies Upper 28 mm and Lower 29.9 mm, and reopens Properties"
)]
#[given("Limits-Linear retains Upper 28.000 mm and Lower 29.900 mm")]
#[when("Lower is replaced with 27 and Apply is clicked")]
#[then("Lower shows 27.000 mm and the annotation shows 27 - 28")]
#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear and applies Upper 28 mm and Lower 27 mm"
)]
#[when("the Lower text is replaced with a lone slash")]
#[then("the slash is red")]
#[then("the dialog retains the slash and the annotation remains 27 - 28")]
#[when("OK is clicked and Dimension Properties is reopened")]
#[then("Lower is 27.000 mm and Upper is 28.000 mm")]
#[then("the malformed replacement has not been retained")]
#[given("the user sets d63 to Limits-Linear with Upper 28 mm and Lower 27 mm")]
#[given(
    "the user enables Show Tolerance and clears both standard tolerance tables in Document Settings"
)]
#[given("Export Standard Tolerance Values is unchecked")]
#[then("Export Standard Tolerance Values remains unchecked")]
#[when("Use Standard Tolerancing Values is checked")]
#[when("Use is checked")]
#[when("Use is checked again and OK is clicked")]
#[when("a Linear row is added with precision 0.123 and tolerance 1")]
#[then("the visible default linear annotations gain plus-or-minus 1")]
#[given("the visible default linear annotations display plus-or-minus 1")]
#[then("the explicit 27 - 28 annotation remains")]
#[when("Cancel closes the dialog and Document Settings is reopened")]
#[then("Use Standard Tolerancing Values remains checked")]
#[then("the Linear row retains precision 0.123 and tolerance 1 mm")]
fn dims_d_f_step_15(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:15");
}

#[then("Linear precision 0.123 with tolerance 1 mm remains")]
#[then("Linear precision 0.123 and tolerance 1 mm remains")]
#[then("the Angular table remains empty")]
#[given("the Angular table is empty")]
#[then("Angular remains empty")]
#[given(
    "the user opens Document Settings, enables Use Standard Tolerancing Values and applies a Linear row with precision 0.123 and tolerance 1 mm"
)]
#[when("an Angular row is added")]
#[when("precision 0.12 is selected and magnitude 2 is entered")]
#[when("Tab leaves the cell and Apply is clicked")]
#[then("the dialog retains the Angular row 0.12 with magnitude 2")]
#[then("the Angular row is restored with precision 0.12 and tolerance 2 deg")]
#[then("the Angular row is present again with precision 0.12 and tolerance 2 deg")]
#[then("Angular precision 0.12 with tolerance 2 deg remains")]
#[then("Apply is disabled after applying")]
#[given(
    "the user enables standard tolerances and applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees in Document Settings"
)]
#[given(
    "the user enables Show Tolerance and applies standard Linear 0.123 tolerance 1 mm and Angular 0.12 tolerance 2 degrees"
)]
#[given(
    "the user applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees in Document Settings"
)]
#[given(
    "the user applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees"
)]
#[when("its row header is selected and Delete is pressed")]
#[when("the Angular row header is selected and Delete is pressed")]
#[then("the Angular row disappears and the add prompt remains")]
#[then("the row disappears from the current table and Apply remains disabled")]
#[when("OK closes the dialog and Document Settings is reopened")]
#[given("Use Standard Tolerancing Values is checked with Linear 0.123 and tolerance 1 mm")]
#[when("Use Standard Tolerancing Values is unchecked and Apply is clicked")]
#[when("Use Standard Tolerancing Values is cleared and Apply is clicked")]
#[then("the visible default linear annotations lose plus-or-minus 1")]
#[then("the Linear and Angular row contents remain in the dialog")]
#[given("Use Standard Tolerancing Values is off")]
#[when("Export Standard Tolerance Values is checked and Apply is clicked")]
#[then("Export Standard Tolerance Values remains checked and Use remains unchecked")]
#[given("Export is on and Use is off")]
#[then("Angular is empty and Use and Export are checked")]
#[then("Use and Export remain checked")]
#[given("d28 has Default tolerance with disabled zero tolerance fields")]
#[given("circle dimension d28 has nominal value 6 mm and Default tolerance")]
#[given("d28 has nominal value 6 mm and Default tolerance")]
#[given("the separate circle has dimension d28 with nominal value 6 mm")]
#[when("the user select Deviation in Dimension Properties")]
#[then("both upper and lower tolerance inputs become available")]
fn dims_d_f_step_16(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:16");
}
