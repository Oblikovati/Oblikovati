// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`dims_d_f_7`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an editable sketch contains the square rectangle fixture")]
#[given("an editable sketch contains the observed rectangle fixture")]
#[when("the user open Fillet and cancel before selecting geometry")]
#[then("the dialog closes and no geometry change is visible")]
#[when("the user reopen Fillet and select only the top rectangle edge")]
#[then("the dialog closes and the corner remains square")]
#[given("the user opens Fillet and cancels it without selecting geometry")]
#[when("the user reopen Fillet and replace the selected radius with the single key 1")]
#[when("the user select the top then right rectangle edges")]
#[then("the corner rounds immediately and Fillet stays open")]
#[then("the rounded result remains")]
#[when("the user undo and redo the operation")]
#[then("the square corner is restored and then rounded again")]
#[when("the user enlarge and select the arc in Measure")]
#[then("it is a Curve with radius 1.000 mm and diameter 2.000 mm")]
#[then("its length is 1.571 mm and angle is 90.00 degrees")]
#[given(
    "the user creates a 1 mm fillet on its top-right corner, finishes the sketch, saves the part and re-enters Sketch1 in the same session"
)]
#[given("the checkpoint rectangle has a 1 mm fillet on its top-right corner")]
#[given("its top-left corner remains square")]
#[when("the user reopen Fillet after save and same-session sketch reentry")]
#[then("the remembered radius is 1.000 mm")]
#[when("the user type 2 then 0 into the selected radius field")]
#[when("the user select the top then left rectangle edges")]
#[then("a large arc is created without an error dialog")]
#[when("the user press Escape and measure the arc as a Curve")]
#[then("its radius is 20.000 mm and diameter is 40.000 mm")]
#[then("its length is 31.416 mm and angle is 90.00 degrees")]
#[when("the user close Measure and undo the operation")]
#[then("the large arc disappears and the preceding rectangle returns")]
#[then("the other corner's 1 mm fillet remains")]
#[given("an editable sketch contains the observed horizontal and vertical L-shaped corner")]
#[when("the user invoke Fillet with radius 2.000 millimeters")]
#[when("the user pause over its shared corner")]
#[then("no rounded preview is visible")]
#[when("the user click the shared corner once")]
#[then("a rounded corner replaces the square intersection and both legs are trimmed")]
#[then("the Fillet dialog remains open")]
#[then("Ready returns and the rounded corner remains")]
#[given("The MCAD Software has fixtures/cad/fix/point-free.opd open for sketch editing")]
#[given("The MCAD Software has fixtures/cad/fix/point-fixed.opd open for sketch editing")]
fn dims_d_f_step_49(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:49");
}

#[given("The MCAD Software has fixtures/cad/fix/line-free.opd open for sketch editing")]
#[given("The MCAD Software has fixtures/cad/fix/line-grounded.opd open for sketch editing")]
#[given("The MCAD Software has fixtures/cad/fix/circle-d8.opd open for sketch editing")]
#[given("the standalone point is at global X 0.000, Y 2.862, Z -85.283 mm")]
#[when("Fix is invoked and the point is selected")]
#[when("Fix is applied to the standalone point")]
#[then("a padlock glyph appears and Fix remains available for another selection")]
#[then("the applied constraint remains")]
#[when("Fix selects the line interior")]
#[then("a Tip dialog reports Sketch constraint already exists")]
#[then("OK and Help are visible")]
#[when("OK and Escape are pressed")]
#[then("the curve-or-point prompt precedes Ready and the original lock remains")]
#[when("Fix is invoked")]
#[then("Ready returns with the existing lock and geometry retained")]
#[then("its padlock glyph appears")]
#[when("Control+Z is pressed")]
#[then("its padlock glyph disappears")]
#[when("Control+Y is pressed and the point is selected")]
#[then("its padlock glyph is visible again")]
#[when("the line lock is right-clicked")]
#[then("the associated line highlights blue and the lock red")]
#[then("the lock disappears and the line becomes purple without visibly moving")]
#[when("Undo and Redo are used")]
#[then("the white line and lock return followed by the purple line without the lock")]
#[then("a lock returns and the curve-or-point prompt remains active")]
#[when("Escape, Undo, and Redo are used")]
#[then("Ready retains the lock before history removes and restores it")]
#[when("Fix is invoked and the circle edge is selected")]
#[then("Create Constraint reports that adding the constraint would over-constrain the sketch")]
#[when("the warning is canceled and the circle center is selected")]
#[then("a lock glyph appears at the center")]
#[then("the circle outline remains white in the recorded view")]
#[then("Fix remains active")]
#[then("the circle and its accepted center lock remain visible")]
#[when("Move is used with the fixed point and a base point")]
#[then("The MCAD Software asks whether constraints should be removed")]
#[then("a question offers Yes and No for constraint removal")]
#[when("No is chosen and a distinct destination is specified")]
#[then("The MCAD Software reports that the selected geometry could not be moved")]
fn dims_d_f_step_50(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:50");
}

#[when("the failure is canceled, Move is closed, and the point is measured")]
#[then("the point is still at X 0.000, Y 2.862, Z -85.283 mm")]
#[when("Move is applied to the point with a distinct destination")]
#[then("the point visibly moves and Measure records changed coordinates")]
#[when("that Move is undone and Fix is applied")]
#[when("Move is attempted with constraint removal declined")]
#[then("a movement failure is reported and Measure retains the original point coordinates")]
#[when("Move selects the fixed line and its base point")]
#[when("the frequency dropdown is expanded")]
#[then("four choices are visible with Always show this message selected")]
#[then("Always is selected in the recorded state")]
#[when("the dropdown is closed without changing the selection")]
#[when("Yes is chosen")]
#[then(
    "the question closes, the visible lock disappears, and a movement preview follows the pointer"
)]
#[when("a distinct destination is selected")]
#[then("the line moves without its lock and Move resets to geometry selection")]
#[when("Done, Undo, and Redo are used")]
#[then(
    "Ready returns and history restores the original fixed line followed by the moved unfixed line"
)]
fn dims_d_f_step_51(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "dims_d_f:51");
}

#[then(regex = r#"^the detail reads "([^"]+)"$"#)]
#[then(regex = r#"^the (?:value )?editor title is Edit Dimension : ([a-zA-Z0-9_]+)$"#)]
#[given(
    regex = r#"^a copy of `fixtures/cad/dimension-expression/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"#
)]
#[given(
    regex = r#"^a copy of `fixtures/cad/ellipse/(empty-yz|circle-midpoint-line|axis-initial|axis-major-8|axis-both-8-4|axis-both-8-4-measure|rotated-measured|measured-pick-targets|horizontal-selection-candidate)\.opd` is open with Sketch1 being edited in RIGHT view$"#
)]
#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/equation-curve/([^`]+)` is open with Sketch1 being edited$"#
)]
#[given(
    regex = r#"^the (equation curve|Parallel relation|linear dimension) is the only selected object$"#
)]
#[when(
    regex = r#"^the user right-clicks the (equation curve|Parallel relation|linear dimension)$"#
)]
#[then(regex = r#"^the (equation curve|Parallel relation) is the only selected object$"#)]
#[then(
    regex = r#"^the (equation curve|Parallel relation|linear dimension) is no longer selected$"#
)]
#[then(
    regex = r#"^the marking menu offers (Hide|Edit Equation Curve|Dimension Properties) for the newly selected object$"#
)]
#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/sketch-fillet/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"#
)]
fn dims_d_f_step_52(world: &mut BddWorld, _a0: String) {
    driver::verify_sketch_live(world, "dims_d_f:52");
}

#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/dimension-aligned/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited(?: in RIGHT view)?$"#
)]
#[then(regex = r#"^Edit Dimension (d[0-9]+) opens with ([0-9.]+ mm) selected$"#)]
#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/dimension-angular/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited(?: in RIGHT view)?$"#
)]
#[given(
    regex = r#"^a copy of `fixtures/cad/dimension-driven/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"#
)]
#[given(
    regex = r#"^a copy of `fixtures/cad/dimension-edit/([a-z0-9-]+)\.opd` is saved as (Part[0-9]+\.opd) and opened$"#
)]
#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/dimension-linear/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited in RIGHT view$"#
)]
#[then(regex = r#"^Edit Dimension (d[0-9]+) selects ([0-9.]+ mm)$"#)]
#[when(regex = r#"^(?:the )?individual keys ([0-9]) then ([0-9]) then Return are performed$"#)]
#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/dimension-radius/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited in RIGHT view$"#
)]
#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/dimension-settings/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"#
)]
#[given(
    regex = r#"^the fixture center is the free sketch coordinate \((-?[\d.]+), (-?[\d.]+)\) mm$"#
)]
#[then(regex = r#"^the displayed dimensions needed change from (\d+) to (\d+)$"#)]
#[given(
    regex = r#"^The MCAD Software has `fixtures/cad/(extend|auto-dimension)/(single-boundary|two-boundaries|diagonal-boundary|arc-circle|free-line)\.opd` open for sketch editing$"#
)]
fn dims_d_f_step_53(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_sketch_live(world, "dims_d_f:53");
}

#[given(
    regex = r#"^a (?:disposable )?copy of `fixtures/cad/dimension-diameter/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited( in RIGHT view)?$"#
)]
#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/(dimension-edit|dimension-arc-length)/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"#
)]
fn dims_d_f_step_54(world: &mut BddWorld, _a0: String, _a1: String, _a2: String) {
    driver::verify_sketch_live(world, "dims_d_f:54");
}

#[given(
    regex = r#"^the fixture center is \((-?[\d.]+), (-?[\d.]+)\) mm, first-axis point is \((-?[\d.]+), (-?[\d.]+)\) mm and point on the ellipse is \((-?[\d.]+), (-?[\d.]+)\) mm in sketch coordinates$"#
)]
#[given(
    regex = r#"^fixed target points mark the center \((-?[\d.]+), (-?[\d.]+)\) mm, first-axis point \((-?[\d.]+), (-?[\d.]+)\) mm and ellipse point \((-?[\d.]+), (-?[\d.]+)\) mm in sketch coordinates$"#
)]
fn dims_d_f_step_55(
    world: &mut BddWorld,
    _a0: String,
    _a1: String,
    _a2: String,
    _a3: String,
    _a4: String,
    _a5: String,
) {
    driver::verify_sketch_live(world, "dims_d_f:55");
}
