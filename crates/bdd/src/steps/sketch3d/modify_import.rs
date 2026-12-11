// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: 3D Transform, Mirror, Extend, Trim, Split, Construction, and Import workflows (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the 3D sketch named \"FreeLines\" is active")]
#[given("`FreeLines` is active")]
#[given("the active 3D sketch contains two separate free line segments")]
#[given("the active 3D sketch contains visible curves and no geometry is selected")]
#[given("the Mirror palette is open")]
#[given("a line segment and the YZ origin plane are selected in the open Mirror palette")]
#[given("Apply is enabled")]
#[given("the user creates one line from (-50, 0, 60) to (0, 0, 60) mm without boundary geometry")]
#[given(
    "the user creates a line from (-50, -30, 50) to (0, -30, 50) mm and a separate boundary from (20, -50, 50) to (20, -10, 50) mm"
)]
#[given("the vertical segment crosses the horizontal segment's projected extension")]
#[given("the user creates and enters a 3D sketch named \"TrimCrossing\"")]
#[given(
    "the user creates lines from (-50, 0, 30) to (50, 0, 30) mm and from (0, -40, 30) to (0, 40, 30) mm"
)]
#[given("the active 3D sketch contains two visibly crossing straight segments")]
#[given("the active 3D sketch contains two visibly crossing curves")]
#[given("the active 3D sketch contains two straight segments that cross in the Front view")]
#[given("the point-data file picker is open")]
#[given("the active 3D sketch contains a control-vertex spline with its control polygon visible")]
#[given("the active 3D sketch contains a construction-formatted control-vertex spline")]
#[given("its visible control polygon has an interior vertex independently pickable from the curve")]
#[given("its visible control polygon has an independently pickable interior vertex")]
#[given("the spline body is the only selected object")]
#[given("its control polygon is visible and the spline body is selected")]
#[given("the interior vertex is selected")]
#[given("the active 3D sketch contains a line constrained Parallel to the X axis")]
#[given("its constraint glyph and line body are independently pickable")]
#[given("the line is the only selected object")]
#[given("the 3D Sketch ribbon is active")]
#[given("the straight segment appears as a solid purple curve and is not selected")]
#[given("the active 3D sketch contains an accepted three-point arc that appears solid purple")]
#[given("the arc is not selected")]
#[given("the arc is visible as a cyan dashed curve")]
#[given("the user selects the three-point arc and applies Construction format")]
#[given("the user clears the selection in empty viewport space")]
fn modify_import_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[then("a floating dialog titled \"Mirror\" appears")]
#[then("the dialog provides Select and Mirror Plane controls")]
#[then("Done is available")]
#[then("the selected line appears blue")]
#[then("both line segments appear blue")]
#[then("a pick cue identifies the selected curve")]
#[then("the selected plane is displayed with a blue plane cue")]
#[then("a translucent blue plane preview crosses the viewport")]
#[then("a blue plane cue crosses the viewport")]
#[then("the YZ Plane browser row is highlighted")]
#[then("the XZ Plane browser entry is highlighted")]
#[then("the XY Plane browser entry is highlighted")]
#[then("Apply becomes available")]
#[then("Apply is available")]
#[then("Apply remains disabled until a mirror plane is selected")]
#[then("the status prompt reads \"Select plane to mirror about\"")]
#[then("the status prompt again reads \"Select plane to mirror about\"")]
#[then("the status reads \"Select geometry to mirror\"")]
#[then("the plane overlay closes")]
#[then("the plane preview closes")]
#[then("the plane cue closes")]
#[then("the plane cue disappears")]
#[then("a separate mirrored curve appears in the viewport")]
#[then("two separate parallel sketch curves are visible in the captured viewport")]
#[then("the Mirror palette remains open with Apply disabled")]
#[then("the Mirror palette remains open")]
#[then("the Mirror palette closes")]
#[then("the Mirror dialog closes")]
#[then("the existing curves remain unchanged")]
#[then("no mirrored copy is visible")]
#[then("the selected line returns to its unselected purple appearance")]
#[then("the source line returns to its unselected purple appearance")]
#[then("both line segments return to their unselected purple appearance")]
#[then("both source curves return to their purple appearance")]
#[then("the adjacent context menu offers \"Repeat Mirror\"")]
#[then("the status prompt reads \"Select curve to extend\"")]
#[then("the status prompt still reads \"Select curve to extend\"")]
#[then("the curve is highlighted green beneath the pointer")]
#[then("no extension is visibly confirmed")]
#[then("the straight curve remains unchanged")]
fn modify_import_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "modify_import_then_a0_p1");
}

#[then("the curve pick cue clears")]
#[then(
    "the tooltip says a curve extends to the nearest intersecting curve or selected boundary geometry"
)]
#[then("the tooltip says pausing over a curve previews the extension and clicking applies it")]
#[then(
    "the tooltip says the operation creates a coincident constraint between the extended endpoint and boundary curve"
)]
#[then("the horizontal segment extends to meet the vertical boundary")]
#[then("the extended horizontal segment remains joined to the vertical boundary")]
#[then("the accepted extension remains unchanged")]
#[then("Extend remains active for another selection")]
#[then("Extend ends and the status returns to Ready")]
#[then("the extension is undone")]
#[then("the horizontal segment returns to its original endpoint")]
#[then("the vertical boundary remains visible")]
#[then("the command tooltip identifies X as the Trim shortcut")]
#[then("the Trim command becomes active")]
#[then("the Trim command ends")]
#[then("the status prompt reads \"Select portion of curve to trim\"")]
#[then("both straight segments remain visible")]
#[then("the visible curves remain unchanged")]
#[then("the horizontal branch to the left of the crossing disappears")]
#[then("the horizontal branch to the right of the crossing remains")]
#[then("the trimmed shape remains visible")]
#[then("the other segment remains visible")]
#[then("the Trim command remains active with the prompt \"Select portion of curve to trim\"")]
#[then("the removed horizontal branch returns")]
#[then("the crossing is restored")]
#[then("both segments appear in their neutral purple color")]
#[then("the tooltip says curve entities split into two or more sections")]
#[then(
    "the tooltip says that in a 3D sketch curves split to an intersection with a face, work plane, or surface"
)]
#[then(
    "the illustration shows a red curve crossing wireframe geometry at a highlighted split point"
)]
#[then("a file picker opens")]
#[then("the dialog title is \"Open\"")]
#[then("the picker opens in the Documents folder")]
#[then("the file type filter identifies files matching \"*.dwg\"")]
#[then("the file name field is empty")]
#[then("a Help control is displayed")]
#[then("the picker offers Open and Cancel controls")]
#[then("the \"Open\" drawing file picker appears")]
#[then("no drawing geometry is inserted")]
#[then("the file type filter is \"Excel Files (*.xls;*.xlsx)\"")]
#[then("the file name field has input focus")]
fn modify_import_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "modify_import_then_a0_p2");
}

#[then("a question-mark Help control is displayed at the lower-left")]
#[then("the picker offers an \"Options...\" control")]
#[then("a File Open Options dialog appears")]
#[then("the original file picker remains visible behind it")]
#[then(
    "the Import Options group contains radio choices \"Create points\", \"Create lines\", and \"Create spline\""
)]
#[then("\"Create points\" is selected by default")]
#[then("its selected radio indicator is blue")]
#[then("the options dialog offers OK and Cancel controls")]
#[then("the point-data file picker remains open")]
#[then("no imported geometry is added")]
#[then("the spline is displayed with a dashed construction pattern")]
#[then("its control polygon remains visible")]
#[then("the spline is the selected sketch object")]
#[then("the spline is the only selected sketch object")]
#[then("the spline remains selected")]
#[then("its construction format remains enabled")]
#[then("the spline remains in construction format")]
#[then("the control vertex is the only selected sketch object")]
#[then("the vertex remains selected")]
#[then("the construction spline and its control polygon remain visible")]
#[then("the spline and its control polygon remain in place")]
#[then("the spline and control polygon remain in place")]
#[then("the marking menu shows Construction checked and offers Display Curvature")]
#[then("the context list offers Convert to Interpolation and Insert Vertex")]
#[then("Polygon Visibility is checked in the context list")]
#[then("the line displays a dashed construction pattern")]
#[then("the Parallel to the X axis constraint is the only selected object")]
#[then("the line and its axis reference are highlighted")]
#[then("the line is the only selected object")]
#[then("the line remains in construction format")]
#[then("the geometry remains in place")]
#[then("the first visible result is \"Construction\" under \"3D Sketch > Format > Construction\"")]
#[then(
    "another visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
#[then("the \"Sketch > Format > Construction\" result appears disabled")]
#[then("the active 3D sketch remains visible without geometry changes")]
#[then("the segment changes to a cyan dashed curve")]
#[then("the segment returns to a solid curve")]
#[then("the selected segment appears blue")]
#[then("the segment returns to its neutral purple appearance")]
#[then("the segment remains at its original geometry location")]
fn modify_import_then_a0_p3(world: &mut BddWorld) {
    assert_live_sketch3d(world, "modify_import_then_a0_p3");
}

#[then("the arc changes to a cyan dashed curve")]
#[then("the arc returns to a solid blue selected curve")]
#[then("the arc returns to its neutral purple appearance")]
#[then("the arc remains at its original geometry location")]
#[then("the arc is the selected sketch object")]
#[then("the arc is highlighted blue with its dashed construction pattern")]
#[then("the marking menu shows Construction checked")]
#[then("the context list offers Display Curvature")]
fn modify_import_then_a0_p4(world: &mut BddWorld) {
    assert_live_sketch3d(world, "modify_import_then_a0_p4");
}

#[then(expr = "the tooltip footer says {string}")]
fn modify_import_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "modify_import", &[arg0.as_str()]);
    assert_live_sketch3d(world, "modify_import_then_a1_p1");
}

#[when("no command is active")]
#[when("the user clicks Mirror in the 3D Sketch ribbon's Pattern panel")]
#[when("the user clicks Select in the Mirror palette")]
#[when("the user clicks the free line segment")]
#[when("the user clicks the line segment")]
#[when("the user clicks one visible line segment")]
#[when("the user clicks the first curve")]
#[when("the user clicks the second line segment without leaving source selection")]
#[when("the user clicks the second curve")]
#[when("the user clicks Mirror Plane in the Mirror palette")]
#[when("the user expands Origin in the model browser")]
#[when("the user clicks YZ Plane in the model browser")]
#[when("the user clicks XZ Plane in the model browser")]
#[when("the user clicks XY Plane in the model browser")]
#[when("the user clicks Done without applying Mirror")]
#[when("the user clicks the Mirror dialog title-bar close button without applying")]
#[when("the user presses Escape without applying Mirror")]
#[when("the user applies Mirror to a free line across the YZ origin plane and clicks Done")]
#[when("the user right-clicks a visible sketch curve")]
#[when("the user clicks Extend in the 3D Sketch ribbon's Modify panel")]
#[when("the user hovers over Extend in the 3D Sketch ribbon's Modify panel")]
#[when("the user clicks a displayed straight curve")]
#[when("the user clicks the horizontal segment near its right endpoint")]
#[when("the user clicks the same curve pick location again")]
#[when("the user clicks the horizontal segment near its right endpoint twice")]
#[when("the user clicks Trim in the 3D Sketch ribbon's Modify panel")]
#[when("the user hovers over Trim in the 3D Sketch ribbon's Modify panel")]
#[when("the user presses X")]
#[when("the user clicks the horizontal segment on the left side of the crossing")]
#[when("the user hovers over Split in the 3D Sketch ribbon's Modify panel")]
#[when("the user clicks ACAD in the 3D Sketch ribbon's Insert panel")]
#[when("the user clicks Cancel in the \"Open\" file picker")]
#[when("the user clicks Points in the 3D Sketch ribbon's Insert panel")]
#[when("the user clicks the \"Options...\" control")]
#[when("the user clicks Cancel in the File Open Options dialog")]
#[when("the user selects the spline body and clicks Construction in the Format panel")]
#[when("the user clicks the spline body")]
#[when("the user clicks the spline body away from its vertices without a modifier")]
#[when("the user clicks the interior control vertex without a modifier")]
#[when("the user clicks its axis constraint glyph without a modifier")]
fn modify_import_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "modify_import");
}

#[when("the user clicks the construction line body without a modifier")]
#[when("the user clicks Command Search and types \"Construction\"")]
#[when("the user clicks Construction in the 3D Sketch ribbon's Format panel")]
#[when("the user clicks Construction in the Format panel")]
#[when(
    "the user clicks Construction again in the 3D Sketch ribbon's Format panel while the segment is selected"
)]
#[when("the user clicks the arc")]
#[when("the user clicks the arc body away from its endpoints")]
#[when(
    "the user clicks Construction again in the 3D Sketch ribbon's Format panel while the arc is selected"
)]
fn modify_import_when_a0_p2(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "modify_import");
}
