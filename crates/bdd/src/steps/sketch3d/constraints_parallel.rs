// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: Parallel and axis/plane parallel constraints (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates two separate unconstrained 3D lines from (0, 0, 0) to (10, 20, 30) mm and from (30, 0, 0) to (45, 5, 10) mm"
)]
#[given("it contains two separate unconstrained line segments with different directions")]
#[given("the user applies Parallel to the two lines and exits the command")]
#[given("its two lines are constrained parallel")]
#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon visible")]
#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon active")]
#[given(
    "the user creates a free 3D line from (0, 0, 0) mm to (10, 20, 30) mm without geometric constraints"
)]
#[given(
    "its free 3D line segment has nonzero X, Y, and Z direction components and no geometric constraints"
)]
#[given("its free 3D line is unconstrained and not parallel to the Y reference")]
#[given("the user creates and edits a 3D sketch containing a separately visible arc")]
#[given("the user starts Z Parallel and the prompt reads \"Select line\"")]
#[given("the user creates and edits a 3D sketch containing a three-point interpolation spline")]
#[given("the user right-clicks an endpoint and chooses Activate Handle")]
#[given("the endpoint handle is visible and separately pickable")]
#[given("its free 3D line is unconstrained and not parallel to the Z reference")]
#[given("the user applies Z Parallel to the line and exits the command")]
#[given("the viewport is in the Front view")]
#[given("the line is framed in an inclined view")]
#[given("the user applies XZ Parallel to the line and exits the command")]
#[given("the line is constrained parallel with the XZ plane")]
#[given("the viewport is oriented so the line initially appears horizontal")]
fn constraints_parallel_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[then("the first segment is highlighted blue")]
#[then("the line directions change until the segments appear parallel")]
#[then("the parallel relation remains applied to the two lines")]
#[then("the Parallel command remains active for another selection")]
#[then("the status reports \"1 constraints\"")]
#[then("both related lines are highlighted")]
#[then("a red double-slash glyph appears beside the relation")]
#[then("the relation glyph remains visible")]
#[then("the first \"Parallel\" command result appears under \"3D Sketch > Constrain > Parallel\"")]
#[then("two additional command results are named \"Parallel to Line through Point\"")]
#[then("one additional result path begins with \"3D Model > Work Features > Axis\"")]
#[then("the other additional result path begins with \"3D Sketch > Work Features > Axis\"")]
#[then("the tooltip says Parallel constrains selected linear geometry to lie parallel")]
#[then(
    "the tooltip lists sketch geometry, axes, planes, spline handles, and model geometry as possible inputs"
)]
#[then("the first command result appears under \"3D Sketch > Constrain > X Parallel\"")]
#[then("the next command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
#[then("the third command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
#[then("the tooltip says selected linear geometry is constrained parallel to the X axis")]
#[then("the tooltip lists sketch geometry and spline handles as possible inputs")]
#[then("the line changes position and apparent direction in the viewport")]
#[then("the Parallel with X Axis command remains active for another selection")]
#[then("the parallel relation remains applied to the line")]
#[then("the first command result appears under \"3D Sketch > Constrain > Y Parallel\"")]
#[then("the third command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
#[then("the tooltip says selected linear geometry is constrained parallel to the Y axis")]
#[then("the line appears vertical in the captured view after changing position")]
#[then("the Parallel with Y Axis command remains active for another selection")]
#[then("the arc remains visibly unchanged")]
#[then("the prompt still reads \"Select line\"")]
#[then("the prompt still reads \"Select line\" for another operand")]
#[then("no new constraint glyph appears on the arc")]
#[then("the arc can be selected in the ready state")]
#[then("the spline changes shape and the handle changes direction")]
#[then("a Z-axis constraint glyph is visible beside the spline handle")]
#[then("the first command result appears under \"3D Sketch > Constrain > Z Parallel\"")]
#[then("the next command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
#[then("the tooltip says selected linear geometry is constrained parallel to the Z axis")]
#[then("the line is no longer visible in its previous projected span")]
#[then("the Parallel with Z Axis command remains active for another selection")]
#[then("the Z-axis relation remains applied to the line")]
fn constraints_parallel_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "constraints_parallel_then_a0_p1");
}

#[then("a small red Z-axis relation glyph appears at the pointer")]
#[then("a \"1. Constraint\" cue remains beside the point-like projection")]
#[then("the Z-axis relation glyph remains visible")]
#[then("the status prompt reads \"Select line, arc or spline\"")]
#[then("the visible projection of the segment changes")]
#[then("one command result appears under \"3D Sketch > Constrain > XY Parallel\"")]
#[then("a translucent green plane highlight appears")]
#[then("the command asks to select a line, arc, or spline again")]
#[then("XZ Parallel remains active for another selection")]
#[then("the line's visible projection remains unchanged")]
#[then("one command result appears under \"3D Sketch > Constrain > XZ Parallel\"")]
#[then("a constraint glyph appears beside the line")]
#[then("a \"1. Constraint\" cue remains beside the line")]
#[then("the visible projection changes from horizontal to diagonal")]
#[then("one command result appears under \"3D Sketch > Constrain > YZ Parallel\"")]
fn constraints_parallel_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "constraints_parallel_then_a0_p2");
}

#[when("the user clicks Parallel in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks Show Constraints in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks Command Search and types \"Parallel\"")]
#[when("the user hovers over Parallel in the 3D Sketch ribbon's Constrain panel")]
#[when("the user hovers over X Parallel in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks X Parallel in the 3D Sketch ribbon's Constrain panel")]
#[when("the user hovers over Y Parallel in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks Y Parallel in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks the body of the arc")]
#[when("the user presses Escape and clicks the same arc body")]
#[when("the user starts Z Parallel and clicks the endpoint handle")]
#[when("the user presses Escape and shows all constraints")]
#[when("the user hovers over Z Parallel in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks Z Parallel in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks the isolated point-like projection of the constrained line")]
#[when("the user clicks \"XY Parallel\" in the gallery")]
#[when("the user clicks \"XZ Parallel\" in the gallery")]
#[when("the user clicks the constrained line")]
#[when("the user clicks \"YZ Parallel\" in the gallery")]
fn constraints_parallel_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "constraints_parallel");
}
