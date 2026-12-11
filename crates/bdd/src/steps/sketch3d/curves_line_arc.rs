// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: 3D Line, Arc, and Bend workflows (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and finishes two empty 3D sketches")]
#[given("the user creates 3D Sketch3, places one line and exits Line with its endpoint visible")]
#[given("the Line command is active after the user has clicked a first point")]
#[given(
    "the isolated measured line in planar Sketch1 and one of its endpoints are visible in the viewport"
)]
#[given("the user enters the separate saved 3D Sketch1")]
#[given("the user starts the 3D Line command")]
#[given("Sketch2 contains a point at (-20, -12.5, 20) mm on the solid top plane")]
#[given(
    "saved 3D Sketch1 and 3D Sketch2 each contain a line starting at that point and ending at (0, -12.5, 20) and (-20, 7.5, 20) mm respectively"
)]
#[given(
    "saved 3D Sketch3 contains three lines starting at that point and ending at (0, -2.5, 20), (-10, 7.5, 30), and (-30, 7.5, 20) mm respectively"
)]
#[given("Sketch2 and 3D Sketch3 are visible in Top view with 3D Sketch3 active")]
#[given("the user starts Line and opens the shared point candidate list at (-20, -12.5, 20) mm")]
#[given("Sketch1 and Sketch2 are visible on parallel station planes 100 mm apart")]
#[given("their target points at (0, 20, 30) mm and (100, 25, 50) mm are visible")]
#[given("the user edits the empty 3D Sketch1 and enables Snap Object")]
#[given("the user creates a straight 3D line and exits Line")]
#[given("the existing line is visible and no sketch command is active")]
#[given("Snap Object and Infer Constraints are enabled")]
#[given(
    "the user creates a spatial line and a second line starting at an interior location of the first"
)]
#[given("the second line's start point is coincident with the first line")]
#[given("the user exits Line and shows all geometric constraints")]
#[given("the dynamic length input is focused")]
#[given(
    "the user has created one earlier segment and then accepted a second segment with Line in this session, with no later sketch operation"
)]
#[given(
    "two connected segments have just been accepted with Line in this session, with the later segment as the latest undoable sketch operation"
)]
#[given("the user creates and enters an empty 3D Sketch1 in Front view")]
#[given("the user creates two connected 3D line segments and exits Line")]
#[given("the user creates one 3D line segment, exits Line and clears its selection")]
#[given(
    "the user creates two connected 3D line segments, exits Line, selects one segment and moves the pointer away"
)]
#[given("the user creates two connected 3D line segments, exits Line and selects one segment")]
#[given("the user starts Line and the initial triad and guide orientation is visible")]
#[given("Line is active")]
#[given("the user starts Line")]
#[given("the user starts Line and selects a first point")]
#[given("the user starts Line with Ortho guides visible")]
#[given("the user creates a three-point arc in open space and ends arc placement")]
#[given("the arc curve and its center marker are separately pickable")]
#[given("no sketch command is active and the arc center and arc body are independently pickable")]
#[given("the user selects the arc curve away from its endpoints")]
#[given("the arc endpoint is selected as a point")]
#[given("the arc curve is selected and its center marker is separately pickable")]
#[given("geometric constraint glyphs are hidden and the arc curve is selected")]
fn curves_line_arc_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the user selects the arc body and then selects its center without a modifier")]
#[given("the arc center is the only selected object")]
#[given(
    "a native part fixture contains an editable 3D sketch with an arc and a separate constrained line"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with an arc whose endpoint is not a center point"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a separately pickable arc and endpoint"
)]
#[given(
    "a native part fixture reproduces the captured arc and its separately pickable center marker"
)]
#[given("the sketch is being edited with no active command")]
#[given("the user is editing that 3D sketch")]
#[given("no displayed constraint glyph overlaps the arc endpoint at the captured pick location")]
#[given("the arc center point is selected")]
#[given("the user creates and enters 3D Sketch1")]
#[given("the user creates an ordinary line from (-40, -20, 0) to (-10, -20, 0) mm")]
#[given("a 3D sketch is active and no command is active")]
#[given("a 3D sketch is active with no command active")]
#[given("a populated 3D sketch is active and no command is active")]
#[given("Dynamic Dimension is enabled")]
#[given("Dynamic Dimension is disabled")]
#[given("the user creates a three-point arc through (10, 0, 0), (20, 10, 0), and (30, 0, 0) mm")]
#[given(
    "the user creates a center-point arc with center (20, 0, 0), start (30, 0, 0), and end (20, 10, 0) mm"
)]
#[given("the user ends arc placement and selects that arc")]
#[given("the pointer is away from the selected arc")]
#[given("the user creates two connected 3D line segments in Empty3DSketch")]
#[given("the user creates two connected 3D line segments in Empty3DSketch using axis inference")]
#[given("the user applies a 5 mm Bend at their shared corner")]
#[given("the user presses Escape to close the Bend palette")]
#[given("no sketch command is active")]
#[given("the user selects an adjoining straight segment")]
#[given("the view presents the bend and an adjoining straight segment close together")]
#[given("the user clicks an unobstructed portion of the bend radius leader")]
#[given("the user shows all geometric constraints")]
#[given("an axis-alignment glyph is visible beside an adjoining straight segment")]
#[given("the 3D Sketch ribbon is visible")]
#[given("the active sketch contains no accepted geometry")]
#[given("no command is active")]
#[given(
    "the user creates connected lines from (30, 0, 0) to (60, 0, 0) mm and from (60, 0, 0) to (60, 30, 0) mm"
)]
#[given(
    "the user creates separate lines from (30, 120, 0) to (60, 120, 0) mm and from (30, 150, 0) to (60, 150, 0) mm"
)]
fn curves_line_arc_given_a0_p2(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(expr = "the user starts Line and sets Ortho Mode guide lines to {word}")]
#[given(expr = "geometric constraint glyphs are {word}")]
#[given(expr = "no sketch command is active and geometric constraints are {word}")]
#[given(expr = "the user creates and enters an empty 3D sketch named {string}")]
#[given(expr = "the user finishes Empty3DSketch and creates a 3D sketch named {string}")]
fn curves_line_arc_given_a1_p1(world: &mut BddWorld, arg0: String) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    record_sketch3d_action(world, "line_arc", &[arg0.as_str()]);
}

#[then("the accepted straight segment ends at the visible curve endpoint")]
#[then("the line placement triad moves to that location")]
#[then("a straight segment is visible from the planar endpoint location to the second location")]
#[then("the pending 3D line preview starts at the selected 2D sketch point")]
#[then("an accepted straight segment extends from the selected 2D sketch point")]
#[then("one accepted 3D line joins the two station points")]
#[then("measuring its endpoints reports the two target coordinates")]
#[then("the placement triad appears at the clicked screen location")]
#[then("the placement triad is anchored at the junction")]
#[then("the existing line remains visible")]
#[then("the existing line remains in place")]
#[then("a new straight segment remains visible with its start at the existing line")]
#[then("the new start point has a 3D Coincident relation to the existing line")]
#[then("the captured list contains a Constraint, a Point, and two Curve candidates")]
#[then("the selected object is the 3D Coincident relation to the existing line")]
#[then("the constraint context list offers Hide")]
#[then("both lines remain visible")]
#[then("a pending line preview and dynamic length input are visible")]
#[then("the ordinary sketch-selection candidate list is not open")]
#[then("the two existing lines and their coincidence remain")]
#[then("a third accepted spatial line extends from the junction")]
#[then("the new line and the second line share the same junction sketch point")]
#[then("the shared point remains coincident with the first line")]
#[then("all three lines remain visible")]
#[then("the segment displays a length annotation of 20")]
#[then("the length input displays 20.000 mm as a locked value")]
#[then("the next dynamic input displays 45")]
#[then("the length tooltip still displays 20.000 mm")]
#[then("the recently accepted segment disappears")]
#[then("the most recently accepted segment disappears")]
#[then("the other visible sketch geometry remains")]
#[then("the earlier connected segment remains visible")]
#[then("the removed segment reappears")]
#[then("the segment is highlighted blue")]
#[then("the selected segment remains blue")]
#[then("the selected segment remains blue while the pointer is away")]
#[then("green endpoint direction markers appear")]
#[then("the status prompt reads \"Release to accept position, press ESC to cancel\"")]
#[then("the segment returns to its unselected purple appearance")]
#[then("the context menu offers Repeat Line")]
fn curves_line_arc_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_line_arc_then_a0_p1");
}

#[then(
    "the context menu offers Copy, Edit 3D Sketch, Delete Constraints, Show All Constraints, Show Constraints, Properties, Measure, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
#[then("a modal window titled \"Create Line\" opens")]
#[then("the dialog says \"Failed to create a 3D line because the end points were coincident\"")]
#[then("a Cancel button is available")]
#[then("the error message closes")]
#[then("no line is created from the coincident endpoints")]
#[then("a 3D coordinate triad appears in the viewport")]
#[then("translucent plane markers appear around the triad")]
#[then("the 3D coordinate triad and translucent plane markers appear in the viewport")]
#[then("no dynamic length input is visible before a point is clicked")]
#[then("the coordinate triad and plane markers disappear")]
#[then("the triad and plane markers disappear")]
#[then("the 3D sketch remains active")]
#[then("the status bar returns to Ready")]
#[then("the existing sketch geometry remains visible")]
#[then("the existing sketch segments remain visible")]
#[then("no new straight segment is added")]
#[then("no additional straight segment is accepted")]
#[then("no additional line is accepted")]
#[then("the guide orientation changes")]
#[then("one translucent plane marker changes to amber")]
#[then("the guide orientation changes to another configuration")]
#[then("the initial guide orientation and plane-marker appearance return")]
#[then("a dynamic length input is visible")]
#[then("the dynamic length input is displayed")]
#[then("the status hint includes Ctrl+R for Ortho Mode and Shift+Space to switch sketch plane")]
#[then("a straight segment remains visible in the sketch")]
#[then("an accepted straight segment remains visible in the sketch")]
#[then("a straight segment is accepted in the sketch")]
#[then("a straight segment is created")]
#[then("Line remains active for another placement")]
#[then("Line remains active for another segment")]
#[then("Line ends and the status returns to Ready")]
#[then("Line ends and the accepted segment remains visible")]
#[then("the Line command ends")]
#[then("the accepted straight segment remains visible")]
#[then("the accepted segment remains visible")]
#[then("no dynamic length field is visible in the captured interface state")]
#[then("the temporary straight segment is removed")]
#[then("the temporary segment is removed")]
fn curves_line_arc_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_line_arc_then_a0_p2");
}

#[then("the dynamic placement input closes")]
#[then("the pending segment is canceled")]
#[then("the Ortho guide lines disappear")]
#[then("the triad vertical axis appears dashed")]
#[then("the Ortho guide lines reappear")]
#[then("the triad returns to its initial crosshair appearance")]
#[then("two connected straight segments remain visible in the sketch")]
#[then("the whole arc is blue while its center marker remains in its ordinary color")]
#[then("the arc curve is blue and its center marker remains in its ordinary color")]
#[then("the arc context menu offers Display Curvature and the marking menu offers Construction")]
#[then("the marking menu offers Construction and the context menu offers Display Curvature")]
#[then("the curve context menu offers Display Curvature and the marking menu offers Construction")]
#[then("the center marker is blue and the arc curve returns to its ordinary color")]
#[then("the endpoint marker is blue while the arc curve remains in its ordinary color")]
#[then("the endpoint is selected in blue and the arc curve returns to its ordinary color")]
#[then("the endpoint is selected and the arc curve remains in its ordinary color")]
#[then("the marking menu offers Center Point and 3D Transform")]
#[then("the point marking menu offers Center Point and 3D Transform")]
#[then("the compact pick cue identifies a Point in the active 3D sketch")]
#[then("the chooser lists a Point followed by a Curve in the active 3D sketch")]
#[then("the captured list contains a Point entry followed by a Curve entry for the active sketch")]
#[then("the arc remains selected in blue")]
#[then("the point-specific 3D Transform action is absent")]
#[then("the context menu offers Select Other for the overlapping endpoint and curve")]
#[then("the arc center remains the only selected object")]
#[then("the arc body appears in the hover color under the pointer")]
#[then("the arc curve is highlighted green under the pointer")]
#[then("Center Point is not checked")]
#[then("the endpoint remains selected")]
#[then("the arc curve is selected instead of the endpoint")]
#[then("the center point remains selected")]
#[then("the flyout offers \"Arc Three Point\" and \"Arc Center Point\"")]
#[then("the status prompt reads \"Select center\"")]
#[then("the status prompt still reads \"Select center\"")]
#[then("the status prompt reads \"Select start of arc\"")]
#[then("the status prompt reads \"Select end of arc\"")]
#[then("the status prompt reads \"Select point on arc\"")]
#[then("the status prompt reads \"Select start point\"")]
#[then("the status prompt reads \"Select end point\"")]
#[then("the coordinate triad disappears")]
fn curves_line_arc_then_a0_p3(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_line_arc_then_a0_p3");
}

#[then("no arc is created")]
#[then("no arc has been accepted from this placement")]
#[then("no arc from the pending placement remains")]
#[then("the accepted arc remains visible in the sketch")]
#[then("the accepted center-point arc remains visible in the sketch")]
#[then("a dynamic dimension is displayed beside the pointer")]
#[then("a dynamic angle is displayed beside the pointer")]
#[then("no dynamic dimension input is displayed beside the pointer")]
#[then("no dynamic angle input is displayed beside the pointer")]
#[then("the point pick cue clears")]
#[then("arc placement ends")]
#[then("arc placement ends and the status returns to Ready")]
#[then("the existing sketch geometry remains unchanged")]
#[then("the context menu offers Repeat Three Point Arc")]
#[then("the context menu offers Repeat Center Arc")]
#[then("the context menu offers Display Curvature")]
#[then("the rounded bend appears blue as the selected curve")]
#[then("the adjoining straight portions remain in their unselected color")]
#[then("the radius annotation remains visible in its unselected color")]
#[then("the marking menu offers Construction and Delete")]
#[then("the context list offers Copy and Display Curvature")]
#[then("the clicked straight segment appears blue")]
#[then("the straight segment appears in the selection color")]
#[then("the straight segment remains blue as the selected curve")]
#[then("the rounded bend returns to its unselected color")]
#[then("the bend returns to its unselected color")]
#[then("the rounded bend remains in its unselected color")]
#[then("the rounded bend and adjoining segments remain in place")]
#[then("the rounded bend and adjoining lines remain in place")]
#[then("the annotation leader is highlighted in the selection color")]
#[then("the radius leader and value appear in the selection color")]
#[then("the radius leader remains in the selection color")]
#[then("the rounded bend and adjoining lines remain in their unselected color")]
#[then("the rounded bend and adjoining straight portions remain unselected")]
#[then("the list contains two Curve entries for Empty3DSketch")]
#[then("the bend is highlighted in the selection color for the first candidate")]
#[then("the bend appears green under the pointer")]
#[then("the rounded bend appears in the preselection color under the pointer")]
#[then("the context list offers Delete Constraints")]
#[then("the context list offers Dimension Properties and Delete")]
fn curves_line_arc_then_a0_p4(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_line_arc_then_a0_p4");
}

#[then("the radius leader and value remain visible in their unselected color")]
#[then(
    "the adjoining straight segment and the constraint reference line appear in the selection color"
)]
#[then("the bend radius annotation remains visible")]
#[then("the constraint context list offers Hide and Delete")]
#[then("the help says Bend places tangent corner fillets on 3D lines")]
#[then("the help says Equal constrains radii of successively placed bends of the same radius")]
#[then("a compact palette titled \"Bend\" appears")]
#[then("its numeric distance field displays \"5.000 mm\"")]
#[then("the Bend palette shows a distance of 5.000 mm")]
#[then("a small equals-marked button appears beside the field")]
#[then("the palette shows a close control")]
#[then("the palette closes")]
#[then("the Bend palette closes")]
#[then("the 3D sketch remains active with no geometry added")]
#[then("a purple rounded curve replaces the sharp corner")]
#[then("the adjoining straight portions end at the rounded curve")]
#[then("a green radius callout displays 5")]
#[then("the rounded corner remains in the sketch")]
#[then("the rounded corner returns")]
#[then("the rounded corner is removed")]
#[then("the original connected straight segments return")]
#[then("the active sketch contains the resulting two right-angle corners")]
#[then("a rounded curve appears at the first corner")]
#[then("the first rounded corner remains")]
#[then("the Bend palette remains open")]
#[then("a second rounded curve appears at the second corner")]
#[then("both rounded curves remain in the sketch")]
#[then("a green radius callout for the second corner displays \"fx:5\"")]
#[then("the second rounded corner is removed")]
#[then("the first rounded corner is removed")]
#[then("the straight connector remains between the original segments")]
fn curves_line_arc_then_a0_p5(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_line_arc_then_a0_p5");
}

#[then(expr = "the guide lines are {word}")]
#[then(expr = "the guide lines return to {word}")]
#[then(expr = "the geometric constraint glyphs are {word}")]
fn curves_line_arc_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "line_arc", &[arg0.as_str()]);
    assert_live_sketch3d(world, "curves_line_arc_then_a1_p1");
}

#[when("the user clicks the visible curve endpoint as the second point")]
#[when("the user clicks the visible planar line endpoint location")]
#[when("the user clicks \"Point (Sketch2)\" in the candidate list")]
#[when("the user starts Line and selects the target point in Sketch1")]
#[when("the user selects the target point in Sketch2 and presses Escape")]
#[when("the user clicks an unobstructed interior location of the existing line in the viewport")]
#[when("the user starts Line and chooses an unobstructed interior location of the existing line")]
#[when("the user chooses a distinct second location and presses Escape")]
#[when("the user clicks a distinct second location and presses Escape")]
#[when("the user shows geometric constraints and clicks the junction")]
#[when("the user opens the selection candidate list")]
#[when("the user selects the Constraint candidate and right-clicks empty viewport space")]
#[when("the user starts Line and clicks the existing junction")]
#[when("the user starts Line and clicks that existing junction")]
#[when("the user enters 20 and presses Return")]
#[when("the user enters 20 and presses Tab")]
#[when("the user enters 45 in the next dynamic input")]
#[when("the user presses Return")]
#[when("the user clicks the segment")]
#[when("the user clicks Repeat Line in the context menu")]
#[when("the user clicks the same point again")]
#[when("the user starts Line")]
#[when("the user clicks Line in the 3D Sketch ribbon's Draw panel")]
#[when("the user presses Escape before clicking a first point")]
#[when("the user presses Escape before choosing a second point")]
#[when("the user presses Shift+Space")]
#[when("the user presses Shift+Space again")]
#[when("the user presses Shift+Space twice more")]
#[when("the user presses Ctrl+R")]
#[when("the user presses Ctrl+R again")]
#[when("the user clicks a first point in the viewport")]
#[when("the user clicks a second point")]
#[when("the user clicks a distinct second point")]
#[when("the user clicks a distinct second location")]
#[when("the user clicks a third point")]
#[when("the user clicks the arc away from its endpoints")]
#[when("the user clicks the arc curve away from its endpoints without a modifier")]
#[when("the user dismisses the menu and clicks the arc center marker without a modifier")]
#[when("the user clicks an arc endpoint")]
#[when("the user clicks an isolated arc endpoint")]
fn curves_line_arc_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "line_arc");
}

#[when("the user selects the arc endpoint as a point")]
#[when("the user opens the selection chooser")]
#[when("the user chooses the Curve candidate")]
#[when("the user right-clicks the arc center marker")]
#[when("the user right-clicks the arc endpoint")]
#[when("the user chooses Select Other and expands its candidate list")]
#[when("the user chooses the Point candidate and right-clicks empty viewport space")]
#[when("the user right-clicks the arc body away from its endpoints")]
#[when("the user right-clicks the arc curve away from its endpoints")]
#[when("the user right-clicks the arc body at the captured pick location away from its endpoints")]
#[when("the user clicks the arc endpoint and opens the selection candidate list")]
#[when("the user clicks the Arc flyout arrow in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks \"Arc Center Point\" in the flyout")]
#[when("the user clicks \"Arc Three Point\" in the flyout")]
#[when("the user presses Escape before choosing a center")]
#[when("the user presses Escape once")]
#[when("the user clicks an end point")]
#[when("the user clicks a point on the arc")]
#[when("the user clicks a center point in the viewport")]
#[when("the user clicks an arc start point")]
#[when("the user clicks an arc end point")]
#[when("the user right-clicks an unobstructed interior portion of the rounded bend")]
#[when(
    "the user clicks an unobstructed interior portion of an adjoining straight segment without a modifier"
)]
#[when("the user right-clicks the radius annotation text")]
#[when("the user clicks near their visible junction and opens the candidate list")]
#[when("the user chooses the candidate for the adjoining straight segment")]
#[when("the user clicks an unobstructed portion of the bend radius leader")]
#[when("the user presses F9 to hide geometric constraints")]
#[when("the user right-clicks that axis-alignment glyph")]
#[when("the user dismisses the context menu with Escape")]
#[when("the user hovers over Bend in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks Bend in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks the Bend palette's close control")]
#[when("the user clicks the shared corner")]
#[when(
    "the user connects the right endpoints of the two horizontal segments with a straight segment"
)]
#[when("the user clicks the first shared corner")]
#[when("the user clicks the second shared corner")]
fn curves_line_arc_when_a0_p2(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "line_arc");
}
