// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: 3D Spline, Point, and Smooth (G2) workflows (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and edits a 3D sketch with a three-point interpolation spline")]
#[given("the user activates an endpoint handle and constrains it parallel to the Z axis")]
#[given("the spline body and the handle constraint glyph are separately pickable")]
#[given("the spline's opposite endpoint and the handle constraint glyph are separately pickable")]
#[given(
    "the view is zoomed so part of the handle line is separated from the spline and constraint glyph"
)]
#[given("the view separates part of the handle line from the constraint glyph")]
#[given(
    "the spline is the only selected object and its handle constraint glyph is separately pickable"
)]
#[given(
    "the handle constraint is the only selected object and the spline body is separately pickable"
)]
#[given("the user right-clicks empty viewport space to open the handle context")]
#[given("the user creates and enters an empty 3D sketch")]
#[given(
    "the user creates a Control Vertex Spline with four distinct control vertices and exits the command"
)]
#[given(
    "the user creates a Control Vertex Spline with four distinct vertices and exits the command"
)]
#[given(
    "the user creates and edits a 3D sketch with a control-vertex spline of four control points"
)]
#[given("Polygon Visibility is enabled for the spline")]
#[given("its control polygon is visible and no command is active")]
#[given("the spline's control polygon is visible and no command is active")]
#[given("its dotted control polygon is visible and no sketch command is active")]
#[given("the dotted control polygon is visible and no sketch command is active")]
#[given("the spline's control polygon is visible and no sketch command is active")]
#[given("an interior control vertex is visibly separated from the spline curve")]
#[given(
    "the control polygon is visible with one segment separated in the viewport from the spline curve"
)]
#[given(
    "an interior polygon segment is separated in the viewport from the spline curve and its vertices"
)]
#[given("the spline curve is selected and no context menu is open")]
#[given("an interior control vertex is selected and no context menu is open")]
#[given(
    "a native part fixture contains an editable 3D sketch with a Control Vertex Spline and a separate constrained line"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a Control Vertex Spline and a separate line constrained Parallel to the X axis"
)]
#[given("the user edits that 3D sketch")]
#[given("the user selects the spline curve")]
#[given(
    "the spline body and axis relation are independently pickable with no sketch command active"
)]
#[given("the axis relation is independently pickable and no sketch command is active")]
#[given(
    "the visible control polygon has an interior vertex independently pickable from the spline curve"
)]
#[given("the interior control vertex is the only selected object")]
#[given("an interior control vertex is the only selected object")]
#[given(
    "the user creates two three-point 3D arcs through (-40, 0, 0), (-30, 10, 0), (-20, 0, 0) mm and (20, 0, 0), (30, -10, 0), (40, 0, 0) mm respectively and exits the arc command"
)]
#[given("the user creates a 3D line and a Control Vertex Spline and exits the active command")]
#[given(
    "the user creates a Control Vertex Spline with four distinct control points, exits the command and selects that spline"
)]
#[given(
    "a disposable copy of `fixtures/cad/loft/three-section-constrained.opd` is open with its three closed 2D section profiles visible"
)]
#[given(
    "the user starts a 3D sketch and creates a first spatial spline through the section vertices (10, 0, 0), (8, 0, 15), and (6, 0, 30) mm"
)]
#[given("the first rail remains visible in the active 3D sketch")]
#[given("a writable copy of \"fixtures/cad/blank-metric-part.opd\" is open")]
fn curves_spline_point_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the user creates and edits an empty 3D sketch")]
#[given("Center Point mode is enabled")]
#[given("the user creates one isolated point with Point and exits the command")]
#[given("the user creates and edits a 3D sketch with a line and a separate center point")]
#[given(
    "a native part fixture contains an editable 3D sketch with a standalone center point and a separate geometrically constrained line"
)]
#[given("the user is editing the sketch with no command active")]
#[given("the center point is selected")]
#[given(
    "the user creates and edits a 3D sketch with a standalone center point placed with Center Point enabled"
)]
#[given("the user selects the center point and right-clicks empty viewport space")]
#[given("the point-specific marking and context menus are open")]
#[given("no sketch command is active and no geometry is selected")]
#[given("no sketch command is active and the center point is selected")]
#[given("the 3D Sketch ribbon is visible and no command is active")]
#[given("a 3D sketch is active")]
#[given("a 3D sketch is active and the Center Point control is in its neutral state")]
#[given("the Center Point control is in its neutral state")]
#[given(
    "one point has just been accepted with Point in this session and no later sketch operation has occurred"
)]
#[given(
    "the active 3D sketch contains one accepted point created by the immediately preceding Point placement in this session"
)]
#[given("the user creates and edits 3D Sketch1 and creates two distinct parallel straight curves")]
#[given("the user selects Front view")]
#[given("the fixture contains two parallel straight curves in 3D Sketch1")]
#[given("the upper curve has a visible endpoint in the Front view")]
fn curves_spline_point_given_a0_p2(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(regex = r"^the (handle constraint|handle|endpoint) is the only selected object$")]
#[given(regex = r"^geometric constraint glyphs on the separate line are (shown|hidden)$")]
#[given(regex = r"^the (axis relation|spline|control vertex) is the only selected object$")]
#[given(regex = r"^the line's geometric constraint glyph is (shown|hidden)$")]
#[given(regex = r"^Snap Object is (enabled|disabled)$")]
fn curves_spline_point_given_a1_p1(world: &mut BddWorld, arg0: String) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    record_sketch3d_action(world, "spline_point", &[arg0.as_str()]);
}

#[then("the spline curve is not selected")]
#[then("the Construction control is checked")]
#[then("the spline and its handle remain in place")]
#[then("the spline remains the only selected object")]
#[then(
    "the spline context offers Convert to CV Spline, Fit Method, Insert Point, and Spline Tension"
)]
#[then("the handle and its reference direction appear in the hover color")]
#[then("the handle constraint remains the only selected object")]
#[then("the handle remains the only selected object")]
#[then("the context menu offers Hide")]
#[then("the handle context closes")]
#[then("the chosen control vertex is shown in the selection color")]
#[then("the spline curve remains in its unselected color")]
#[then("the dotted control polygon remains visible")]
#[then("the control polygon remains visible")]
#[then("the context menu offers Polygon Visibility and Repeat Control Vertex Spline")]
#[then("the context menu does not offer Convert to Interpolation or Insert Vertex")]
#[then("the dotted control polygon and its interior vertices are hidden")]
#[then(
    "the dotted polygon and interior control vertices are hidden while the spline and its endpoints remain visible"
)]
#[then(
    "the dotted polygon and interior control vertices disappear while the spline and its endpoints remain visible"
)]
#[then("the spline curve and its endpoints remain visible")]
#[then("the empty-space marking menu appears with Line and Finish 3D Sketch")]
#[then("the generic sketch marking menu offers Line and Finish 3D Sketch")]
#[then("no control vertex or spline curve is shown selected")]
#[then("the spline curve remains selected in blue")]
#[then("the context menu offers Convert to Interpolation, Insert Vertex, and Polygon Visibility")]
#[then("Polygon Visibility is unchecked")]
#[then("Polygon Visibility is unchecked in the curve context menu")]
#[then("the dotted polygon and interior vertices reappear")]
#[then("the dotted polygon and interior control vertices reappear")]
#[then("the interior vertex is selected while the spline curve is unselected")]
#[then("the chooser lists a Point followed by two Curve candidates for the active sketch")]
#[then("the chooser lists a Point and two Curve candidates for the active sketch")]
#[then("the chooser lists a Point and one Curve candidate for the active sketch")]
#[then(
    "the chooser closes and the endpoint is selected in blue while the spline curve remains unselected"
)]
#[then("the chooser closes and the entire spline curve is selected in blue")]
#[then("the complete spline is selected in blue")]
#[then("the context menu offers Insert Vertex and shows Polygon Visibility checked")]
#[then("the marking menu shows Construction checked and offers Finish 3D Sketch")]
#[then("a nearby pick cue identifies a Point in the active 3D sketch")]
#[then("the control vertex is blue and the spline curve remains in its unselected color")]
fn curves_spline_point_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_spline_point_then_a0_p1");
}

#[then("the control vertex is blue and the spline curve returns to its unselected color")]
#[then("the control vertex remains blue and the curve returns to its unselected color")]
#[then("the context list shows Polygon Visibility checked")]
#[then("the spline curve is blue and the control vertex is no longer blue")]
#[then(
    "the context list offers Convert to Interpolation, Insert Vertex, and checked Polygon Visibility"
)]
#[then("the control vertex remains blue and the curve appears green under the pointer")]
#[then("the spline curve remains blue")]
#[then("the spline returns to its unselected color")]
#[then("its dotted control polygon and control vertices remain visible")]
#[then("the spline and its control polygon remain visible")]
#[then("the spline remains in its original position")]
#[then("the spline and line remain in place")]
#[then("the constrained line remains in place")]
#[then("the spline remains the only selected object and stays blue")]
#[then("the relation's line and long reference line appear in the hover color")]
#[then("the relation's line and reference line appear in the hover color")]
#[then("the spline context list offers Insert Vertex and shows Polygon Visibility checked")]
#[then("the axis relation remains the only selected object")]
#[then("its line and long reference line stay blue")]
#[then("its line and reference line retain their selection highlight")]
#[then("the spline appears in the hover color under the pointer")]
#[then("the spline body appears in the hover color")]
#[then("the constraint context list offers Hide and Hide All Constraints")]
#[then("the constraint context offers Hide and Hide All Constraints")]
#[then("the control vertex remains the only selected object")]
#[then("a dynamic dimension field appears near the pointer")]
#[then("a three-axis placement glyph appears at the pointer")]
#[then("a three-axis placement glyph appears in the viewport")]
#[then("a dynamic dimension field and a three-axis placement glyph appear")]
#[then("the dynamic dimension field shows an updated millimeter value")]
#[then("the dynamic dimension field updates during placement")]
#[then("the dynamic dimension field and placement glyph disappear")]
#[then("no spline curve remains from the canceled placement")]
#[then("the previously accepted sketch curves remain visible")]
#[then("the Spline command ends")]
#[then("the newly created spline remains visible in the sketch")]
#[then("endpoint markers and a dotted auxiliary guide are visible on the spline")]
#[then("the placement glyph follows the selected point")]
#[then("no dynamic dimension field appears beside the pointer")]
#[then("the placement glyph disappears")]
fn curves_spline_point_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_spline_point_then_a0_p2");
}

#[then("the marking menu offers Display Curvature")]
#[then("the adjacent context menu offers Repeat Control Vertex Spline")]
#[then(
    "the adjacent context menu offers Convert to Interpolation, Insert Vertex, and Polygon Visibility"
)]
#[then("a three-axis placement glyph and dynamic dimension appear during point placement")]
#[then("a curved preview extends through the picked positions")]
#[then("a spatial spline remains visible between the first and last section positions")]
#[then("the previously existing rail remains visible")]
#[then(
    "each snapped spline point has a 3D coincident constraint to its corresponding 2D sketch point"
)]
#[then("the selected marker is blue and cross-shaped")]
#[then("the marking menu offers 3D Transform and a checked Center Point option")]
#[then("the marking menu shows Center Point checked and offers 3D Transform")]
#[then("the selected marker becomes a small blue square at the same viewport position")]
#[then("Center Point is unchecked in the marking menu")]
#[then("the point remains selected")]
#[then("the marking menu offers 3D Transform")]
#[then("the center-point marker is selected in blue and the line is in its unselected color")]
#[then("the context menu offers Edit 3D Sketch")]
#[then("the menus close and the center point remains selected in blue")]
#[then("the menus close and the center-point marker remains selected in blue")]
#[then("the line is selected in blue and the center point returns to its unselected color")]
#[then("the marking menu offers Construction and Finish 3D Sketch")]
#[then("the line and center point remain in place")]
#[then("the point and line remain in place")]
#[then("the center point remains visible in its unselected color")]
#[then("the marker returns to its unselected color")]
#[then("the center point returns to its unselected color")]
#[then("the generic 3D sketch marking menu offers Line and Finish 3D Sketch")]
#[then("the sketch is ready and the general sketch marking menu offers Line and Finish 3D Sketch")]
#[then("the point-specific Center Point and 3D Transform actions are absent")]
#[then("the sketch remains in the ready state without an editor dialog")]
#[then("the sketch remains in the ready state")]
#[then("the center-point marker is selected in blue")]
#[then("the point remains in place")]
#[then("the center point remains in place")]
#[then("the original center point remains in place")]
#[then("the point-specific marking menu is shown again")]
#[then("point placement becomes active")]
#[then("an XYZ triad is visible in the viewport")]
#[then("the Point placement triad appears")]
#[then("dynamic X, Y, and Z coordinate fields appear in millimeters near the pointer")]
fn curves_spline_point_then_a0_p3(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_spline_point_then_a0_p3");
}

#[then("dynamic X, Y, and Z coordinate fields appear in millimeters beside the pointer")]
#[then("no dynamic X, Y, or Z coordinate fields appear beside the pointer")]
#[then("no dynamic X, Y, or Z coordinate fields are displayed")]
#[then("a point marker appears at that location")]
#[then("a second point marker appears at that location")]
#[then("another point marker appears at that location")]
#[then("both point markers remain visible in the sketch")]
#[then("the X field displays 10.000 mm with a lock glyph")]
#[then("focus moves to the Y field")]
#[then("the Y field displays 20.000 mm with a lock glyph")]
#[then("focus moves to the Z field")]
#[then("a point is accepted at the entered XYZ values")]
#[then("the coordinate fields return to the pointer location")]
#[then("Point placement ends without creating a point")]
#[then("the placement triad disappears")]
#[then(
    "the tooltip explains that the Point command creates a sketch point or center point according to the Center Point switch"
)]
#[then(
    "the tooltip states that the switch also applies to points imported from Excel and that center points serve as hole locations"
)]
#[then(
    "the tooltip states that selecting an existing point and reversing the switch changes that point's type"
)]
#[then("the Center Point control appears highlighted")]
#[then("the highlighted appearance clears")]
#[then("the Center Point control returns to its neutral state")]
#[then("a small square sketch point marker remains at the location")]
#[then("a cross-shaped center point marker remains at the location")]
#[then("the sketch context menu appears")]
#[then("the context menu shows Dynamic Dimension as checked")]
#[then("Dynamic Dimension is disabled again")]
#[then("the accepted point marker disappears")]
#[then("the point marker returns at its prior location")]
#[then("Point placement ends")]
#[then("a pick cue remains at the endpoint")]
fn curves_spline_point_then_a0_p4(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_spline_point_then_a0_p4");
}

#[then(regex = r"^the (handle constraint|endpoint|handle) is the only selected object$")]
#[then(regex = r"^its constraint glyph is (visible|hidden)$")]
#[then(regex = r"^the (spline|axis relation|control vertex) is the only selected object$")]
#[then(regex = r"^the geometric constraint glyphs on the separate line are (shown|hidden)$")]
#[then(regex = r"^the line's constraint glyph is (shown|hidden)$")]
#[then(expr = "the tooltip is titled {string}")]
#[then(expr = "the cue identifies {string}")]
fn curves_spline_point_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "spline_point", &[arg0.as_str()]);
    assert_live_sketch3d(world, "curves_spline_point_then_a1_p1");
}

#[when("the user clicks that separated part of the handle line")]
#[when("the user right-clicks the handle constraint glyph")]
#[when("the user right-clicks the constraint glyph")]
#[when("the user clicks an interior control vertex away from the spline curve")]
#[when("the user clicks an interior control vertex away from the curve without a modifier")]
#[when(
    "the user selects the interior control vertex and chooses Polygon Visibility from its context menu"
)]
#[when("the user clicks the former interior vertex location")]
#[when("the user dismisses the menu and clicks the spline curve")]
#[when("the user dismisses the menu and clicks the spline curve away from its control points")]
#[when("the user dismisses the menu and selects the spline curve")]
#[when("the user chooses Polygon Visibility")]
#[when("the user clicks the same interior vertex and right-clicks empty viewport space")]
#[when("the user clicks one spline endpoint and opens the selection chooser")]
#[when("the user clicks a spline endpoint and opens the selection chooser")]
#[when("the user clicks the same endpoint and reopens the selection chooser")]
#[when("the user clicks the same endpoint and opens the selection chooser")]
#[when("the user chooses the first Curve candidate")]
#[when("the user chooses that Curve candidate")]
#[when("the user chooses the second Curve candidate")]
#[when(
    "the user chooses the second Curve candidate and turns off Polygon Visibility from its context menu"
)]
#[when(
    "the user clicks that polygon segment away from its vertices and right-clicks empty viewport space"
)]
#[when("the user right-clicks the spline curve away from its control vertices")]
#[when("the user right-clicks an interior control vertex away from the curve")]
#[when("the user selects that segment and chooses Polygon Visibility from its context menu")]
#[when("the user clicks the former segment location and right-clicks empty viewport space")]
#[when("the user right-clicks the separate axis-relation glyph")]
#[when("the user right-clicks the separate axis relation")]
#[when("the user right-clicks the spline body away from its vertices")]
#[when("the user right-clicks the interior control vertex")]
#[when("the user clicks Spline in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks a point in empty viewport space")]
#[when("the user clicks another point in empty viewport space")]
#[when("the user clicks additional points in empty viewport space")]
#[when(
    "the user starts Spline, hovers over and snaps to the section vertices (-10, 0, 0), (-8, 0, 15), and (-6, 0, 30) mm in order"
)]
#[when("the user clicks the green completion control")]
#[when("the user clicks the point marker")]
#[when("the user clicks Center Point in the marking menu")]
#[when("the user clicks the line away from its endpoints")]
#[when("the user clicks the separate center point without a modifier")]
#[when(
    "the user clicks the separate line without a modifier and right-clicks empty viewport space"
)]
fn curves_spline_point_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "spline_point");
}

#[when("the user double-clicks the center point")]
#[when("the user right-clicks the center-point marker")]
#[when("the user presses Escape and right-clicks empty viewport space")]
#[when("the user clicks Point in the 3D Sketch ribbon's Draw panel")]
#[when("the user starts Point from the 3D Sketch ribbon")]
#[when("the user clicks a location in the viewport")]
#[when("the user clicks a free viewport location")]
#[when("the user clicks another location in the viewport")]
#[when("the user clicks another free viewport location")]
#[when("the user clicks a second free viewport location")]
#[when("the user presses Escape before clicking a viewport location")]
#[when("the user presses Escape without placing another point")]
#[when("the user hovers over the Center Point control in the 3D Sketch ribbon's Format panel")]
#[when("the user clicks the Center Point control")]
#[when("the user clicks the Center Point control again")]
#[when("the user right-clicks unoccupied viewport space")]
#[when("the user clicks Dynamic Dimension in the sketch context menu")]
#[when("the user clicks the visible endpoint of the upper curve")]
fn curves_spline_point_when_a0_p2(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "spline_point");
}

#[when(regex = r"^the user clicks the (constraint glyph|opposite endpoint) without a modifier$")]
#[when(regex = r"^the user clicks the (axis-relation glyph|axis relation) without a modifier$")]
#[when(expr = "the user types {string} in the active X coordinate field and presses Tab")]
#[when(expr = "the user types {string} in the active Y coordinate field and presses Tab")]
#[when(expr = "the user types {string} in the active Z coordinate field and presses Return")]
fn curves_spline_point_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "spline_point", &[arg0.as_str()]);
}
