// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`tools_t_z_2`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks the dimension text and right-clicks empty sketch space")]
#[when("the user clicks the length dimension line and right-clicks empty sketch space")]
#[then("the rectangle edges remain purple")]
#[then("the context controls include Driven Dimension and Dimension Properties")]
#[then("the dimension context controls include Driven Dimension and Dimension Properties")]
#[then("its marking menu offers Driven Dimension and Dimension Properties")]
#[then("the dimension marking menu offers Driven Dimension and Dimension Properties")]
#[then("the marking menu offers Dimension Properties and Driven Dimension")]
#[then("the dimension marking menu offers Dimension Properties and Driven Dimension")]
#[then("the context controls close and the dimension remains selected")]
#[then("the marking menu closes and the dimension remains selected in blue")]
#[when("the user double-clicks the dimension text")]
#[when("the user double-clicks the radius value")]
#[then("an Edit Dimension window opens for the dimension parameter")]
#[then("an Edit Dimension control opens near the annotation")]
#[then("the current value and unit are selected in the input field")]
#[then("the existing unit-bearing parameter value is selected for editing")]
#[then("the window provides a confirmation control")]
#[then("the control offers confirmation and close actions")]
#[when(
    "the user clicks the rectangle's right edge without a modifier and right-clicks empty sketch space"
)]
#[then("the right edge appears blue and the dimension returns to green")]
#[then("the right edge is highlighted blue and the dimension returns to its unselected color")]
#[then("the other rectangle edges remain purple")]
#[then("the edge context controls include Construction and Centerline")]
#[then("the marking menu offers Construction and Centerline")]
#[when(
    "the user presses Escape, clicks the dimension line without a modifier, and right-clicks empty sketch space"
)]
#[then("the dimension annotation appears blue and the right edge returns to purple")]
#[when("the user clicks the parallel glyph on the top edge and right-clicks empty sketch space")]
#[then("the top and bottom edges appear blue and the parallel glyphs appear red")]
#[then("both parallel edges are highlighted blue and both relation glyphs are highlighted red")]
#[then("both parallel edges are highlighted blue and the relation glyphs are highlighted red")]
#[then("the dimension remains green")]
#[then("the dimension returns to green")]
#[then("the dimension returns to its ordinary color")]
#[then("the relation context controls include Hide")]
#[then("the dimension appears blue and the rectangle edges return to purple")]
#[then("the parallel glyphs remain visible without the red selection highlight")]
#[then("the parallel constraint glyphs remain visible without their selection highlight")]
#[when(
    "the user presses Escape, clicks the top parallel glyph, and right-clicks empty sketch space"
)]
#[given("no command is active and geometric constraint glyphs are hidden")]
fn tools_t_z_step_9(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:9");
}

#[given("the user clicks the dimensioned edge away from its endpoints")]
#[then("the rectangle remains visible and its edge is in the unselected color")]
#[then("the length dimension remains visible")]
#[then("the empty-space marking menu offers Create Line and Finish 2D Sketch")]
#[then("the edge-specific Construction choice is absent")]
#[then("the dimension-specific Driven Dimension and Dimension Properties choices are absent")]
#[then("the entire dimension annotation is selected in blue")]
#[then("the dimension and rectangle remain visible in their original positions")]
#[then("the rectangle and its dimension remain in place")]
#[when("the user right-clicks the dimension text")]
#[when("the user right-clicks the rectangle's right edge away from its endpoints")]
#[given(
    "`fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd` is open with Sketch1 being edited in Right view"
)]
#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate rectangle whose opposite sides have a Parallel relation"
)]
#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate rectangle with a Parallel relation"
)]
#[given(
    "a writable copy of \"fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd\" is open"
)]
#[given("the user edits Sketch1 with no sketch command active and geometric constraints shown")]
#[given("the circle perimeter is selected")]
#[given("the circle perimeter is selected and appears in the selection color")]
#[given("the rectangle's Parallel relation is selected")]
#[when("the user right-clicks the rectangle's Parallel constraint glyph")]
#[when("the user clicks the separate rectangle's Parallel constraint glyph without a modifier")]
#[then("the Parallel relation is selected instead of the circle")]
#[then("the current selection contains the Parallel relation only")]
#[then("its associated rectangle sides are blue and the glyph is red")]
#[then("the two related rectangle sides are blue and the relation glyphs are red")]
#[then("the circle returns to its unselected color")]
#[then("the circle perimeter remains blue")]
#[when("the user right-clicks the circle perimeter away from its center and other curves")]
#[when(
    "the user clicks the circle perimeter away from its center and other curves without a modifier"
)]
#[then("the circle is selected instead of the Parallel relation")]
#[then("the circle is selected instead of the ellipse's Horizontal relation")]
#[then("the current selection contains the circle only")]
#[then("the complete circle is blue and the rectangle sides return to their unselected color")]
#[then("the circle context list offers Display Curvature")]
#[then("the menu closes and the selection is empty")]
#[then("the circle and rectangle sides return to their unselected colors")]
#[then("the rectangle sides return to their unselected colors")]
#[then("the constraint glyphs remain visible")]
#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate ellipse"
)]
#[given(
    "a native part fixture contains an editable 2D sketch with an ellipse and a separate dimensioned arc"
)]
fn tools_t_z_step_10(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:10");
}

#[then("the ellipse's Horizontal relation is selected instead of the circle")]
#[then("the ellipse relation is selected instead of the radius dimension")]
#[then("the ellipse perimeter is blue and the circle returns to its unselected color")]
#[then("the circle perimeter is blue and the ellipse returns to its unselected color")]
#[when("the user right-clicks the separate arc's radius dimension leader")]
#[then("the radius dimension is selected instead of the ellipse relation")]
#[then("the dimension annotation is highlighted and the ellipse returns to its unselected color")]
#[given("the arc's radius dimension is selected")]
#[then(
    "the relation glyph is red, the ellipse is blue, and the dimension returns to its ordinary color"
)]
#[given(
    "`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited and the isolated measured line visible"
)]
#[given("`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited")]
#[given(
    "`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited and its isolated measured line visible and unselected"
)]
#[given("General Dimension is active and requesting geometry")]
#[when("the pointer rests over the candidate line without clicking")]
#[when("the pointer rests over the line without drawing")]
#[then("the candidate line receives pointer highlight feedback before it is selected")]
#[then("the line appears bright green")]
#[then("the line appears green under the pointer")]
#[given("the pointer is away from its isolated measured line")]
#[given("the sketch status is Ready and the pointer is away from the measured line endpoint")]
#[when("the pointer moves away from the line")]
#[then("the line returns to its purple resting appearance")]
#[when("the pointer rests over the endpoint")]
#[then("a nearby pick cue identifies 1 Point in Sketch1")]
#[given("the sketch is ready for input")]
#[then("the line appears blue while the context menu is open")]
#[when("the user presses Escape and clicks empty sketch space")]
#[given("the user creates a separate Two Point Rectangle in-session and exits the command")]
#[given("the user creates a separate Two Point Rectangle and exits the command")]
#[given("that rectangle is visible and no command is active")]
#[when("the user clicks the middle of one rectangle edge")]
#[when("the user clicks the middle of its top edge away from endpoints and constraint glyphs")]
#[then("the picked edge is highlighted blue")]
#[then("a nearby pick cue identifies a constraint target")]
#[then("the marking menu includes Finish 2D Sketch and Construction")]
#[then("the context menu includes Repeat Two Point Rectangle and Measure")]
#[then("the menus close and the selected edge remains blue")]
#[when("the user left-clicks empty sketch space")]
#[then("the edge returns to purple")]
#[when("the user clicks the middle of its right edge without a modifier key")]
fn tools_t_z_step_11(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:11");
}

#[then("the right edge appears blue while the context menu is open")]
#[then("the top edge appears purple rather than selected blue")]
#[then("the rectangle geometry remains unchanged")]
#[then("the rectangle geometry remains in place")]
#[given("the user hides all constraint glyphs")]
#[given("the user shows all constraint glyphs")]
#[given("all constraint glyphs are hidden and no edge is selected")]
#[when("the user clicks the rectangle's upper-left corner and opens the nearby pick chooser")]
#[then(
    "the chooser lists \"1. Point (Sketch1)\", \"2. Constraint\", \"3. Curve (Sketch1)\", and \"4. Curve (Sketch1)\""
)]
#[then("the chooser closes and the rectangle remains visible")]
#[then("the marking menu includes Hide and the context list includes Show All Constraints")]
#[then("the chooser closes and the top edge is blue")]
#[then("the chooser closes and the left edge is blue")]
#[then("the left edge remains purple")]
#[then("the top edge remains purple")]
#[then("constraint glyphs associated with the selected edge become visible")]
#[then("the chooser closes and the corner point appears blue")]
#[then("the top and left edges remain purple")]
#[given("Sketch2 is being edited with the saved 3D Sketch1 line visible")]
#[given("the 3D line endpoint and planar sketch point overlap at (-20, -12.5, 20) mm")]
#[when("the user clicks their overlapping viewport location")]
#[given("the user edits Sketch1")]
#[given(
    "the sketch contains a rectangle and a branch line from an interior point of one rectangle edge"
)]
#[given("the branch start point is coincident with that edge")]
#[then("the shared point remains coincident with the rectangle edge")]
#[given("no sketch command is active and geometric constraints are hidden with F9")]
#[given("geometric constraints are hidden with F9")]
#[when("the user clicks the shared junction and opens the selection candidate list")]
#[then("the captured list contains Point, Constraint, Curve and Curve entries")]
#[then("the captured list contains one Point, one Constraint and three Curve entries")]
#[when("the user chooses the Curve candidate for the rectangle edge")]
#[when("the user chooses the Curve candidate for the branch line")]
#[then("the other line remains in its unselected color")]
#[then(
    "the selected object is the Coincident relation between the branch line and its start point"
)]
#[then(
    "the selected object is the Coincident relation between the first branch line and its start point"
)]
#[then("the branch line's start-point Coincident relation remains selected")]
#[given("the selected target is the first branch line's start-point Coincident relation")]
#[then("the first branch line's start-point Coincident relation remains selected")]
#[then("the rectangle edge and branch line remain in place")]
#[then("the rectangle edge and both branch lines remain in place")]
fn tools_t_z_step_12(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:12");
}

#[when("the user clicks the junction and chooses Point from the selection candidate list")]
#[given("the user selects the shared junction Point through the candidate list")]
#[given("the user chooses the Point entry at the junction")]
#[given("the user chooses the shared junction Point from the candidate list")]
#[given("the user clicks the junction and chooses its Constraint candidate")]
#[given(
    "the user selects the first branch's start-point Coincident relation through the junction candidate list"
)]
#[given("the user chooses the Constraint entry at the junction")]
#[then("the rectangle edge and branch line remain unselected")]
#[then("the marking menu displays Hide and a disabled Delete action")]
#[then("the selected constraint is cleared from the selection")]
#[then("the branch line is no longer selected")]
#[then("the junction point is no longer selected")]
#[then("the Coincident relation is no longer selected")]
#[given("the user selects the second branch line away from its endpoints")]
#[given("the selected target is the shared junction point")]
#[then("the shared junction point remains selected")]
#[then("the shared point is the only selected item")]
#[then("context actions for the selected target are shown")]
#[then("the context actions close")]
#[then("the branch line is the only selected item and appears in the selection color")]
#[then("the second branch line is the only selected item and appears in the selection color")]
#[when("the user right-clicks the shared junction point")]
#[given("an editable sketch contains a curve and a selectable point at the same screen location")]
#[when("the user clicks the overlapping location")]
#[then("the MCAD Software identifies the picked entity type")]
#[then("any available pick-choice control identifies the alternatives")]
#[given("a sketch modification tool is requesting existing geometry")]
#[given("the tool has not committed its result")]
#[when("the user picks the required sketch entities")]
#[then("the tool displays a pending preview of the modification")]
#[when("the user cancels before committing the result")]
#[then("the original sketch geometry remains unchanged")]
#[given("a sketch geometry tool is active and requesting viewport input")]
#[when("the user selects the positions required by that tool")]
#[then("accepted geometry appears in the sketch")]
#[then("the tool advances to its next input or returns to Ready")]
#[when("the user presses Escape while a later placement preview is pending")]
#[then("the pending preview is removed")]
#[then("previously accepted geometry remains in the sketch")]
#[given(
    "a copy of `fixtures/cad/viewport-entity-interaction/horizontal-line-circle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn tools_t_z_step_13(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:13");
}

#[given("the separate line has its Horizontal constraint glyph visible")]
#[given("the circle center is selected in blue")]
#[given("no sketch command is active and the circle center is selected")]
#[when("the user clicks the separate line's visible constraint glyph")]
#[given("the line's geometric constraint glyph is selected")]
#[then("the center marker remains blue")]
#[then("the circle center remains blue")]
#[then("the constrained line is blue and its selected glyph is red")]
#[then("the menu closes while the center, line, and glyph retain their highlights")]
#[then(
    "the center and line return to their unselected colors and the glyph loses its selection highlight"
)]
#[then("the line, circle, and visible glyph remain in place")]
#[then("the line, visible glyph, and circle remain in place")]
#[when("the user clicks the separate circle center without a modifier")]
#[when("the user right-clicks the separate circle center")]
#[when("the user right-clicks the circle center marker")]
#[then("the center marker is blue")]
#[then("the circle center is highlighted blue")]
#[then("the line returns to its unselected color and its glyph loses its selection highlight")]
#[given(
    "the user creates a Two Point Rectangle and a separate circle, then exits the creation command"
)]
#[given("the rectangle's parallel constraint glyphs are visible")]
#[given("the user selects a parallel glyph on a vertical rectangle edge")]
#[when("the user clicks a parallel glyph on a vertical rectangle edge")]
#[when("the user right-clicks a parallel glyph on a vertical rectangle edge")]
#[then("both vertical rectangle edges are blue and their parallel glyphs are red")]
#[then("both vertical rectangle edges appear blue and their parallel glyphs appear red")]
#[then("the vertical rectangle edges return to their unselected color")]
#[then("their parallel glyphs lose their red highlight")]
#[then("their Parallel glyphs lose their selection highlight")]
#[when("the user presses Escape and right-clicks empty sketch space")]
#[then("the circle center returns to its unselected color")]
#[then("the circle center returns to its ordinary color")]
#[then("the rectangle and circle remain in place")]
#[then("the rectangle, its visible glyphs, and the circle remain in place")]
#[then("the rectangle, visible glyphs, and circle remain in place")]
#[then("the circle and rectangle remain in place")]
#[given(
    "a writable copy of `fixtures/cad/viewport-entity-interaction/dimension-circle-candidate.opd` is open for sketch editing"
)]
#[given(
    "its rectangle has a visible linear dimension and the separate circle has an individually pickable center"
)]
#[given("no sketch command is active and the rectangle's linear dimension is selected")]
#[then("the marking menu does not offer Dimension Properties")]
#[then("the circle center is selected in blue and the point marking menu is shown")]
fn tools_t_z_step_14(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:14");
}

#[when("the user right-clicks the rectangle's dimension text")]
#[given("an editable sketch contains an unselected line and the sketch is ready for input")]
#[when("the user clicks the line away from its endpoints and constraint glyphs")]
#[then("the line becomes the selected sketch entity")]
#[then("the viewport displays a distinct selected state")]
#[when("the user clicks empty sketch space")]
#[then("the line is no longer selected")]
#[given("the sketch contains a curve and a sketch tool is requesting a curve selection")]
#[when("the user hovers over a candidate curve segment")]
#[then("the candidate segment receives pointer highlight feedback before it is selected")]
#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with `Sketch1` being edited and Ready"
)]
#[given("Line is active and requesting its first point")]
#[when("the user clicks a start point and a distinct endpoint")]
#[then("the accepted segment appears in the sketch")]
#[then("Line continues from its accepted endpoint with a later segment pending")]
#[when("the user ends Line placement with Escape")]
#[given("`fixtures/cad/sketch-line/viewport-source.opd` is open with Sketch1 being edited")]
#[given("its isolated source line is visible")]
#[when("the user starts Line and clicks a new start point and a distinct endpoint")]
#[then("a new segment appears and Line continues from its accepted endpoint")]
#[then("Ready returns and the accepted segment remains visible")]
#[given("the user opens Chamfer and chooses two-distance mode with distances 1 mm and 2 mm")]
#[when("the user selects only the top edge and presses Escape")]
#[when("the user reopens Chamfer")]
#[then("two-distance mode and the values 1 mm and 2 mm are retained")]
#[given("the user opens Offset with Loop Select and Constrain Offset enabled")]
#[when("the user presses Escape to dismiss the menu and then presses Escape again")]
#[then("the source circle remains visible")]
#[given("the user creates an outward 1 mm offset of the ellipse and exits Offset")]
#[given("the viewport is framed so the source and offset perimeters are close together")]
#[when("the user clicks between the nearby perimeters and opens the pick chooser")]
#[then("the chooser lists \"1. Ellipse (Sketch1)\" and \"2. Ellipse (Sketch1)\"")]
#[then("the outer offset ellipse is the only selected object and appears blue")]
#[then("the inner source ellipse remains unselected")]
#[then("the selection is cleared and both curves return to their resting colors")]
fn tools_t_z_step_15(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "tools_t_z:15");
}

#[given(
    regex = r#"^The MCAD Software has `fixtures/cad/trim/(crossed-circle|controlled-line|measured-circle|isolated-line)\.opd` open(?: in an editable sketch)?$"#
)]
fn tools_t_z_step_16(world: &mut BddWorld, _a0: String) {
    driver::verify_sketch_live(world, "tools_t_z:16");
}
