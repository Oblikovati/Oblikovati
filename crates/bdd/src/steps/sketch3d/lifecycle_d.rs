// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: 3D Sketch shared tool lifecycle (part 4) (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Line is active with the initial triad and guide orientation visible")]
#[given("the user creates and edits 3D Sketch1 with a visible straight segment")]
#[given("the user creates and edits 3D Sketch1 with an accepted straight segment")]
#[given("no sketch command is active and the segment is unselected")]
#[given("the user starts XY Parallel and clicks empty viewport space without selecting geometry")]
#[given("the command prompts for a line, arc or spline")]
#[given("the target curve is visible and no command is active")]
#[given("the user creates 3D Sketch1 with a straight line and finishes the sketch")]
#[given("its 3D Sketch1 curve is visible and unselected")]
#[given("the user creates and edits 3D Sketch1 and adds a visible straight line")]
#[given("the user finishes 3D Sketch1 and leaves its geometry visible")]
#[given("no sketch tool is active")]
#[given("no sketch tool is placing geometry")]
#[given("the user creates a 2D sketch containing a rectangle and finishes it")]
#[given(
    "the user creates a 2D rectangle with a linear dimension on one edge and finishes the sketch"
)]
#[given("the user creates a 2D rectangle with a linear dimension and finishes the sketch")]
#[given("the user creates a 3D sketch containing a separate line segment")]
#[given(
    "the user creates and edits a separate 3D sketch containing a geometrically constrained line"
)]
#[given(
    "the user creates and edits a separate 3D sketch with a line segment and a linear dimension"
)]
#[given("the 3D sketch is being edited with the planar rectangle visible and no command active")]
#[given("the planar rectangle and both dimensions are visible and no command is active")]
#[given("the planar sketch and its dimension remain visible")]
#[given("the dimensioned planar edge is selected")]
#[given("the user selects the planar linear dimension")]
#[given("a native part fixture contains a 2D sketch with a circle and a separate 3D sketch")]
#[given(
    "a native part fixture contains a 2D sketch with a circle and a separate 3D sketch with a geometric constraint"
)]
#[given("a native part fixture contains a planar circle and a separate spatial arc")]
#[given("the user is editing the 3D sketch with the planar circle visible and no command active")]
#[given("the user is editing the 3D sketch with the circle visible and no command active")]
#[given("the circle perimeter is separately pickable")]
#[given("the circle center marker is separately pickable")]
#[given("the planar circle is selected and the spatial arc is separately pickable")]
#[given("the planar circle center is selected and the spatial arc is separately pickable")]
#[given("the spatial arc is selected and the planar circle perimeter is separately pickable")]
#[given("the spatial arc is selected and the planar circle center is separately pickable")]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with its 3D Sketch3 curve crossing the solid edge"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with its curve crossing a solid face edge"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with 3D Sketch3 active and its curve crossing the solid edge"
)]
fn lifecycle_d_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(regex = r"^the user selects the planar circle (perimeter|center marker)$")]
fn lifecycle_d_given_a1_p1(world: &mut BddWorld, arg0: String) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    record_sketch3d_action(world, "lifecycle_4", &[arg0.as_str()]);
}

#[given(
    regex = r"^the user creates one (straight segment|three-point arc|center-point arc|control vertex spline) using (.+) and exits the command$"
)]
fn lifecycle_d_given_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    record_sketch3d_action(world, "lifecycle_4", &[arg0.as_str(), arg1.as_str()]);
}

#[then("the expanded candidate list closes")]
#[then("the compact cue still reads \"1. Point (3D Sketch1)\"")]
#[then("both adjoining segments remain purple")]
#[then("both adjoining segments remain in place")]
#[then("the chooser closes and the shared endpoint appears blue")]
#[then("the chooser closes and the shared point appears selected in blue")]
#[then("the shared endpoint is selected in blue")]
#[then("the endpoint remains blue and the marking menu includes Center Point and 3D Transform")]
#[then("its visible projection changes and the same selection prompt remains")]
#[then("the guide orientation changes and one translucent plane marker changes to amber")]
#[then("the segment is no longer selected")]
#[then("the command ends and the 3D sketch returns to Ready")]
#[then("the accepted segment remains visibly unchanged")]
#[then("the accepted segment remains in the active 3D sketch")]
#[then("the 3D sketch marking menu appears")]
#[then("the marking menu offers Delete, Undo, Finish 3D Sketch, and Construction")]
#[then("the adjacent context menu offers Measure")]
#[then("the curve appears bright green")]
#[then("a compact contextual toolbar appears beside the curve")]
#[then("the curve returns to purple and is no longer selected")]
#[then("the visible model geometry appears larger")]
#[then("the visible solid and sketch geometry appear larger")]
#[then("the model changes screen position relative to the pointer point")]
#[then("the solid and sketch geometry remain visible")]
#[then("the visible model geometry appears smaller")]
#[then("the visible geometry appears smaller")]
#[then("the viewport returns to a fitted overview")]
#[then("the viewport changes to a top view")]
#[then("the ViewCube indicates TOP")]
#[then("the solid appears in its top projection")]
#[then("the previous viewport orientation is restored")]
#[then("the planar edge appears selected in blue and the spatial segment remains unselected")]
#[then(
    "the planar edge appears selected in blue and the spatial segment returns to its unselected color"
)]
#[then(
    "the spatial segment appears selected in blue and the planar edge returns to its unselected color"
)]
#[then("the marking menu offers Include Geometry and Finish 3D Sketch")]
#[then("the context menu includes Edit 3D Sketch and Show Constraints")]
#[then("the planar edge and spatial segment appear in their unselected color")]
#[then("both sketches remain visible in place")]
#[then("the 2D rectangle and 3D line remain visible and the 3D sketch remains active")]
#[then("the planar circle remains visible and the spatial sketch remains active")]
fn lifecycle_d_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_d_then_a0_p1");
}

#[then("the context menu includes Dimension Properties and Edit Sketch")]
#[then(
    "the spatial dimension appears selected in blue and the planar dimension returns to its unselected color"
)]
#[then("the planar dimension remains visible in its unselected color with its value unchanged")]
#[then("the planar circle is selected in blue while the pointer is away")]
#[then("the context menu closes and the planar circle remains selected")]
#[then("the planar circle remains selected in blue")]
#[then(
    "the planar circle center point is selected in blue while its perimeter remains in its ordinary color"
)]
#[then("the context menu closes and the planar circle center remains selected")]
#[then("the planar center point remains selected in blue")]
#[then("the context list offers Edit Sketch and Display Curvature")]
#[then("the context list offers Edit Sketch")]
#[then("the context list offers Edit 3D Sketch and Display Curvature")]
#[then("the spatial sketch remains active")]
#[then("the spatial arc is highlighted green under the pointer")]
#[then("the spatial arc remains selected in blue")]
#[then("the planar circle is highlighted green under the pointer")]
#[then("a pick list appears with the entry \"1. Curve (3D Sketch3)\"")]
#[then("the pick list identifies the curve as belonging to 3D Sketch3")]
#[then("the overlapping edge is highlighted blue")]
#[then("the side face is highlighted green")]
#[then("the face beneath the pick cue is highlighted green")]
#[then("the curve is highlighted cyan-blue beneath the pointer")]
fn lifecycle_d_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_d_then_a0_p2");
}

#[then(regex = r"^(Point|Arc Three Point|Arc Center Point) remains active for another placement$")]
#[then(regex = r"^(Line|Arc Three Point|Arc Center Point|Spline) placement ends$")]
#[then(
    regex = r"^the accepted (straight segment|point|three-point arc|center-point arc) remains visible in the active 3D sketch$"
)]
#[then(
    regex = r"^no (straight segment|spline curve) from that pending placement remains in the active sketch$"
)]
#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) appears bright green with a cyan tint beneath the pointer$"
)]
#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) remains blue while the pointer is away$"
)]
#[then(
    regex = r"^the marking menu closes and the selected (straight segment|three-point arc|center-point arc|control vertex spline) remains blue$"
)]
#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) returns to purple and is no longer selected$"
)]
fn lifecycle_d_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "lifecycle_4", &[arg0.as_str()]);
    assert_live_sketch3d(world, "lifecycle_d_then_a1_p1");
}

#[then(
    regex = r"^the (marking menu|context menu) offers (Repeat Line|Repeat Control Vertex Spline)$"
)]
fn lifecycle_d_then_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    record_sketch3d_action(world, "lifecycle_4", &[arg0.as_str(), arg1.as_str()]);
    assert_live_sketch3d(world, "lifecycle_d_then_a2_p1");
}

#[when("the user reopens the chooser and chooses \"1. Point (3D Sketch1)\"")]
#[when("the user opens the Constrain gallery and chooses \"XY Parallel\"")]
#[when("the user selects the line")]
#[when("the user presses Escape without selecting another entity")]
#[when("the user invokes Line")]
#[when("clicks a second point")]
#[when("the user clicks the displayed curve")]
#[when("the user scrolls downward at an empty viewport point beside the model")]
#[when("the user scrolls upward over the viewport")]
#[when("the user presses F6")]
#[when("the user clicks the Top face of the ViewCube")]
#[when("the user presses F5")]
#[when("the user clicks a planar rectangle edge away from its endpoints")]
#[when(
    "the user clicks the same planar edge without a modifier and right-clicks empty viewport space"
)]
#[when(
    "the user clicks the spatial segment without a modifier and right-clicks empty viewport space"
)]
#[when(
    "the user clicks the planar dimension text without a modifier and right-clicks empty viewport space"
)]
#[when(
    "the user clicks the spatial dimension text without a modifier and right-clicks empty viewport space"
)]
#[when("the user clicks the planar circle perimeter")]
#[when("the user clicks the planar circle center marker")]
#[when("the user right-clicks the spatial arc curve away from its endpoints")]
#[when("the user right-clicks the planar circle perimeter")]
#[when("the user right-clicks the planar circle center marker")]
#[when("the user clicks the curve and solid edge intersection at (20, 0, 20) mm")]
#[when("the user clicks where the curve crosses the solid side face edge at (20, 0, 20) mm")]
fn lifecycle_d_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "lifecycle_4");
}

#[when(regex = r"^the user clicks the (three-point arc|center-point arc|control vertex spline)$")]
fn lifecycle_d_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "lifecycle_4", &[arg0.as_str()]);
}

#[when(regex = r"^the user invokes (.+) and places one accepted (.+)$")]
#[when(regex = r"^the user invokes (Line|Spline) and begins an incomplete (.+) placement$")]
fn lifecycle_d_when_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    record_sketch3d_action(world, "lifecycle_4", &[arg0.as_str(), arg1.as_str()]);
}
