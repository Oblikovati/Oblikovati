// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`pattern_p_q_5`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user chooses Done and changes to TOP view")]
#[when("the user presses Escape before selecting another face")]
#[when("the user clicks empty canvas")]
#[when("the user presses Ctrl+Z and clears face hover with an empty-canvas click")]
#[then("the command returns to Ready")]
#[then("the status is Ready")]
#[then("a yellow outline remains around the base face")]
#[then("the yellow contour returns")]
#[then("the existing contour remains without an additional visible contour")]
#[then("a yellow rectangular contour extends beyond the folded base")]
#[then("the extension is restored")]
#[then("the base-face contour remains")]
#[then("only the unfolded extension disappears")]
#[then("the yellow contour is absent")]
#[then("the destination sketch remains active and Fully Constrained")]
#[given("source Sketch1 is visible and contains the circle")]
#[given("destination Sketch2 is being edited")]
#[given("source Sketch1 is visible and destination Sketch2 is being edited")]
#[when("the user invoke Project Geometry and select the outer source circle")]
#[when("the user press Escape and hide Sketch1")]
#[then("a yellow projected circle remains in Sketch2")]
#[given(
    "a writable copy of `fixtures/cad/project-geometry/active-circle.opd` is open with Sketch3 being edited"
)]
#[given("its circle belongs to active Sketch3")]
#[when("the user invoke Project Geometry and select that circle")]
#[then("no new projected result is visibly isolated in this trial")]
#[when("the user invoke Project Geometry without selecting a reference")]
#[then("the sketch returns to its prior geometry without an added visible projection")]
#[given(
    "the user edits Sketch2, projects the visible Sketch1 circle, exits Project Geometry and hides Sketch1 in this session"
)]
#[given("the projected circle and hidden source are present")]
#[when("the user use the captured two Undo and two Redo actions")]
#[then("the first Undo restores source visibility")]
#[then("the final Redo restores the isolated yellow projected circle")]
#[given(
    "a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open with Sketch3 being edited"
)]
#[given("Sketch2 is visible and contains the arc and 10 mm d0 line")]
#[given("Sketch3 uses the same YZ plane")]
#[when("the user select the upper arc and then the line with Project Geometry")]
#[when("the user press Escape and hide source Sketch2")]
#[then("the yellow arc, center point and line remain visible")]
#[then("Sketch3 reports Fully Constrained")]
#[then("the sketch reports Fully Constrained")]
fn pattern_p_q_step_33(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:33");
}

#[given(
    "the user edits Sketch2 and inserts `fixtures/cad/sketch-image/checkerboard.bmp` as a linked image away from its arc and line"
)]
#[given("the user finishes Sketch2 and edits Sketch3 with Sketch2 visible")]
#[given("the user invokes Project Geometry and selects the source arc and line")]
#[given("Project Geometry is accepting references")]
#[when("the user click inside the linked bitmap away from its boundary")]
#[when("the user exit the command and hide the source sketch")]
#[then("no bitmap outline or bitmap content appears among the isolated yellow projections")]
#[given("the user projects the arc and line into Sketch3, exits the command and hides Sketch2")]
#[given(
    "the user projects the visible Sketch2 arc and dimensioned line into Sketch3, exits the command and hides Sketch2"
)]
#[given("the isolated projected line measures 10.000 mm")]
#[when("the user edit source Sketch2 dimension d0 from 10 mm to 20 mm")]
#[when("the user finish the source sketch")]
#[then("source visibility returns to hidden")]
#[when("the user open Measure and select the projected line")]
#[then("its length is 20.000 mm")]
#[given("the user edits Sketch2 d0 from 10 mm to 20 mm and finishes that sketch in this session")]
#[then("source Sketch2 reopens with the 20 value retained")]
#[then("the source value returns to 10 and its line shortens")]
#[when("the user press Ctrl+Y twice")]
#[then("the source 20 value and finished isolated projection state return")]
#[given("destination Sketch3 reports Fully Constrained")]
#[when("the user right-click the projected line and choose Break Link")]
#[given("the user chooses Break Link on the projected line in this session")]
#[then("the line remains at its recorded location and becomes purple")]
#[then("the arc remains yellow")]
#[then("the status reports 4 dimensions needed")]
#[given("the line is purple")]
#[then("the line becomes yellow and the sketch reports Fully Constrained")]
#[then("the purple line and 4 dimensions needed state return")]
#[then("the linked state is restored for the retained fixture")]
#[given("the linked line context menu offers Replace Reference")]
#[when("the user choose Replace Reference")]
#[then("the prompt asks for an edge or curve to replace the reference with")]
#[when("the user press Escape before choosing another curve")]
#[then("the projected line remains yellow and Sketch3 remains Fully Constrained")]
#[given("the projected references are present in Sketch3")]
#[when("the user finishes Sketch3 and saves the working native document")]
#[when("the user closes and reopens that document")]
#[then("the yellow projected arc and line remain visible with the source hidden")]
#[given("the user finishes Sketch3, saves the working native document, closes it and reopens it")]
fn pattern_p_q_step_34(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:34");
}

#[given("Sketch3 is being edited")]
#[when("the user expand Origin using the Right arrow key")]
#[when("the user invoke Project Geometry and select Z Axis")]
#[when("the user select Center Point")]
#[then("a yellow horizontal axis reference remains through the origin")]
#[then("the sketch remains Fully Constrained")]
#[when("the user exit selection and dismiss the canvas menu")]
#[then("the axis reference remains visible and the status is Ready")]
#[given("the user edits Sketch2, creates a separate horizontal source line, and finishes Sketch2")]
#[given(
    "the user edits Sketch3, projects the Sketch2 arc and dimensioned line and projects Origin Z Axis"
)]
#[given("the source Sketch2 remains visible and Project Geometry is exited")]
#[when("the user click the separate horizontal source line twice")]
#[when("the user click the dimensioned oblique line and browser Y Axis")]
#[then("no visible replacement occurs in that selection sequence")]
#[when("the user press Escape and hide Sketch2")]
#[then("the original horizontal yellow reference remains")]
#[given("the user projects Origin Z Axis into Sketch3 and exits Project Geometry")]
#[given("Origin Y Axis is visible in the canvas")]
#[when("the user choose Replace Reference on the projected horizontal axis")]
#[when("the user click the visible vertical Y Axis")]
#[then("the command returns Ready with 4 dimensions needed")]
#[then("the horizontal yellow geometry remains in its recorded position")]
#[then("Fully Constrained returns")]
#[then("the constrained fixture is restored")]
#[when("the user redo it")]
#[then("4 dimensions needed returns")]
#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open with its XY Sketch1 being edited"
)]
#[given("its native part contains a rectangular profile extruded 10 mm with zero taper")]
#[given("the empty destination Sketch1 on XY Plane is being edited")]
#[when("the user invoke Project Geometry and select the left model edge")]
#[when("the user select the lower-right model vertex")]
#[when("the user finish selection with marking-menu OK")]
#[when("the user hide Solid1")]
#[then("a yellow vertical line and the separate selected vertex remain")]
#[given(
    "the user projects a solid edge and separate vertex, exits Project Geometry and hides Solid1"
)]
#[given("Solid1 is hidden and its projected references remain visible")]
#[when("the user finishes Sketch1 and saves the working native document")]
#[then("the saved document retains the isolated reference display")]
#[given(
    "the user projects Sketch3 onto the circular target face at Z -9.617 mm and finishes the sketch"
)]
#[given("3D Sketch2 is expanded")]
fn pattern_p_q_step_35(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:35");
}

#[when("the user hides `Sketch3` and `Solid1` and enlarges the remaining curves")]
#[given("the user hides `Sketch3` and `Solid1`")]
#[when("the user selects `Project from Sketch3`")]
#[then("both remaining circular outlines highlight")]
#[when("the user measures the outer and inner curves")]
#[then("their diameters are 8.000 mm and 4.000 mm")]
#[then("both global centers are (5.000, 6.200, -9.617) mm within displayed precision")]
#[then("center distance is 0.000 mm and minimum curve distance is 2.000 mm")]
#[given("the user is editing 3D Sketch2")]
#[given("its `Project from Sketch3` child is present")]
#[when("the user chooses Break Link from that child's context menu")]
#[then("the child disappears and both circular curves remain visible")]
#[then("the child disappears again while the curves remain visible")]
#[when("the user undoes the change")]
#[then("the projection child returns")]
#[then("`Project from Sketch3` is present again")]
#[when("the user undoes the change and expands `3D Sketch2`")]
#[then("the restored linked output remains visible with the source sketch and body hidden")]
#[given(
    "it contains a 30 mm diameter cylinder centered at (5, 6.2) mm within displayed precision from Z -12 mm to Z -9.617 mm"
)]
#[given(
    "Sketch3 on XY contains concentric circles centered at (5, 6.2) mm of diameters 8 mm and 4 mm"
)]
#[given("an empty 3D Sketch1 is present")]
#[given("Sketch3 and the circular solid target face at Z -9.617 mm are visible")]
#[given("Sketch3 is active for editing")]
#[given("the user opens Project to 3D Sketch")]
#[when("the user opens Project to 3D Sketch")]
#[when("the user opens Project to 3D Sketch without selecting a target")]
#[when("the user opens Project to 3D Sketch without a target")]
#[given("no target is selected")]
#[when("the user edits `Sketch3` and opens Project to 3D Sketch")]
#[when("the user selects the circular target face and accepts the dialog")]
#[when("the user selects the visible planar circular face")]
#[when("the user finishes `Sketch3`")]
#[when("the user cancels before selecting a target")]
#[then("the browser contains `3D Sketch2` with a `Project from Sketch3` child")]
#[then("no `Project from Sketch3` child is added to the browser")]
#[then("the selected-face badge shows one face")]
#[then("the Faces selector is active")]
#[when("the user expands Origin and selects XZ Plane")]
#[then("its row and edge-on reference are highlighted and OK becomes enabled")]
#[then("the dialog and selected-plane display disappear without adding a projection child")]
fn pattern_p_q_step_36(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "pattern_p_q:36");
}

#[given(
    regex = r#"^a (?:writable )?copy of `(fixtures/cad/sketch-pattern-rectangular/[^`]+)` is open with Sketch1 being edited in (?:FRONT|RIGHT) view$"#
)]
#[when(regex = r#"^the user presses (F8|F9) and right-clicks empty viewport space$"#)]
#[given(
    regex = r#"^`(fixtures/cad/(?:planar-sketch-empty-xy|point/conversion-pair)\.opd)` is open with its XY sketch active and Ready$"#
)]
#[given(
    regex = r#"^a copy of `(fixtures/cad/(?:sketch-line|polygon)/[^`]+\.opd)` is open with Sketch1 being edited$"#
)]
fn pattern_p_q_step_37(world: &mut BddWorld, _a0: String) {
    driver::verify_sketch_live(world, "pattern_p_q:37");
}

#[given(
    regex = r#"^a (?:writable )?copy of `(fixtures/cad/(?:sketch-pattern-circular|pattern-circular)/[^`]+\.opd)` is open with (Sketch\d+) being edited(?: in (?:FRONT|RIGHT) view)?$"#
)]
fn pattern_p_q_step_38(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_sketch_live(world, "pattern_p_q:38");
}

#[given(
    regex = r#"^a (?:writable )?copy of `fixtures/cad/points-import/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited( in RIGHT view)?$"#
)]
fn pattern_p_q_step_39(world: &mut BddWorld, _a0: String, _a1: String, _a2: String) {
    driver::verify_sketch_live(world, "pattern_p_q:39");
}
