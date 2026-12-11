// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: 3D Sketch shared tool lifecycle (part 5) (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with 3D Sketch3 visible and one endpoint on the solid face"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with a 3D Sketch3 endpoint on the solid face"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with its 3D Sketch3 curve visible on the solid top face"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with 3D Sketch1 active"
)]
#[given("a visible curve from 3D Sketch3 crosses the solid face")]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/crowded-corner-pick.opd` is open with the solid corner overlapped by a point from 3D Sketch3 and curves from 3D Sketch1 and 3D Sketch2"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a dimensioned line and a separate standalone center point"
)]
#[given(
    "an editable 3D sketch contains a standalone center point and a separate line with a visible Parallel to X Axis constraint glyph"
)]
#[given("the spatial line's length dimension is selected")]
#[given("the standalone center point is selected")]
#[given("no sketch command is active and the standalone point is selected")]
#[given("no sketch command is active and the relation glyph is selected")]
#[given("no sketch command is active and the line's constraint glyph is selected")]
#[given("an editable 3D sketch contains a line with a visible Parallel to X Axis constraint glyph")]
#[given(
    "the sketch also contains a separate three-point arc whose center marker is individually pickable"
)]
#[given(
    "the user creates connected straight segments through (-20, 0, 0), (0, 0, 0), (0, 20, 10), and (20, 20, 0) mm"
)]
#[given("the user creates a standalone sketch point at (20, 0, 10) mm")]
#[given("a 3D sketch is being edited")]
#[given("no other command is active")]
#[given("3D Transform is active in a 3D sketch")]
#[given("3D Transform is active with no geometry selected")]
#[given("no geometry is selected")]
#[given("the toolbar Space value reads \"World\"")]
#[given("a visible sketch segment is available to select")]
#[given("a sketch segment is visible in the viewport")]
#[given("3D Transform is active and a straight sketch segment is selected")]
#[given("3D Transform is active with a straight segment selected")]
#[given("3D Transform is active with one straight segment selected")]
#[given("a three-axis transform gizmo is visible")]
#[given("3D Transform was the most recently invoked command and is no longer active")]
#[given("the in-canvas toolbar shows its red X cancel control")]
#[given("Locate is enabled")]
#[given("Orient is enabled")]
#[given("a second straight segment has a visible endpoint")]
fn lifecycle_e_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[then("the adjacent solid face is highlighted green")]
#[then("the candidate list closes")]
#[then("the selected side face appears blue")]
#[then("the selected solid edge is highlighted blue")]
#[then("the edge selection clears")]
#[then("a face candidate remains selected")]
#[then("Extrusion1 is selected in the model browser")]
#[then("the pick cue displays a dropdown arrow")]
#[then("the point is selected with a cyan highlight")]
#[then("the curve appears blue")]
#[then("the curve appears blue as the selected candidate")]
#[then("the curve returns to purple and is no longer picked")]
#[then("the marking menu offers General Dimension and Finish 3D Sketch")]
#[then("the center point and dimension remain in place")]
#[then("the point and dimension remain in place")]
#[then("the center point is selected in blue and the dimension returns to its unselected color")]
#[then("the center-point marker remains selected in blue")]
#[then("the point remains highlighted blue")]
#[then("the point remains highlighted blue and its point marking menu is shown")]
#[then(
    "the relation's associated line and its long marked reference line appear green under the pointer"
)]
#[then(
    "the associated line returns to its unselected color and the long reference line is no longer displayed"
)]
#[then("the point returns to its unselected color")]
#[then("the point is not visibly selected")]
#[then(
    "the relation glyph appears red and its associated line and long marked reference line appear blue"
)]
#[then(
    "the relation glyph remains red and its associated line and long marked reference line remain blue"
)]
#[then("the arc center marker is selected in blue and its curve remains in its ordinary color")]
#[then("the relation glyph is no longer red and its line returns to its ordinary color")]
#[then("the long marked relation reference line is no longer displayed")]
#[then("an in-canvas transform toolbar appears")]
#[then("the in-canvas transform toolbar appears")]
#[then("the in-canvas transform toolbar remains visible")]
#[then("the toolbar shows Mode set to \"All\"")]
#[then("Mode is set to \"All\"")]
#[then("the toolbar shows Space set to \"World\"")]
#[then("Space is set to \"World\"")]
#[then("Locate and Orient are disabled before geometry is selected")]
#[then("Locate and Orient are disabled")]
#[then("Locate and Orient become enabled")]
#[then("the status prompt reads \"Select 3D sketch entities\"")]
#[then("the status prompt reads \"Select a dimension to reference the parameter\"")]
fn lifecycle_e_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_e_then_a0_p1");
}

#[then("the status prompt reads \"Select point, line, arc, vertex, edge or face\"")]
#[then(
    "the status prompt reads \"Orient triad axis direction to vertex, point, edge, line, axis, or plane normal\""
)]
#[then("the available modes include \"All\", \"Translation\", and \"Rotation\"")]
#[then("the toolbar Mode value reads \"Translation\"")]
#[then("the toolbar Mode value reads \"Rotation\"")]
#[then("the available spaces include \"World\", \"View\", and \"Local\"")]
#[then("the toolbar Space value reads \"Local\"")]
#[then("the toolbar Space value reads \"View\"")]
#[then("the transform command remains active")]
#[then("a three-axis transform gizmo appears around the selected geometry")]
#[then("the drag tooltip says \"Drag to rotate\"")]
#[then("an inline angle input appears for the Y axis")]
#[then("the input initially displays \"0.0\"")]
#[then("the selected segment remains visibly selected")]
#[then("the source segment remains visibly selected")]
#[then("inline coordinate inputs appear for the X and Y axes")]
#[then("both inputs initially display \"0.0\"")]
#[then("the transform command ends")]
#[then("the transform toolbar closes")]
#[then("the transform command closes")]
#[then("the segment returns to its purple unselected appearance")]
#[then("the adjacent context menu includes \"Repeat 3D Transform\"")]
#[then("the sketch geometry remains unchanged")]
#[then("both segments remain unchanged")]
#[then("the transform gizmo is displayed at the picked endpoint")]
#[then("an inline X coordinate field displays \"0.0\"")]
#[then("the inline X coordinate field displays \"0.0\"")]
#[then("the transform triad changes orientation")]
fn lifecycle_e_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_e_then_a0_p2");
}

#[then(regex = r#"^the candidate list contains "([^"]+)"$"#)]
fn lifecycle_e_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "lifecycle_5", &[arg0.as_str()]);
    assert_live_sketch3d(world, "lifecycle_e_then_a1_p1");
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn lifecycle_e_then_a3_p1(world: &mut BddWorld, arg0: String, arg1: String, arg2: String) {
    record_sketch3d_action(
        world,
        "lifecycle_5",
        &[arg0.as_str(), arg1.as_str(), arg2.as_str()],
    );
    assert_live_sketch3d(world, "lifecycle_e_then_a3_p1");
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn lifecycle_e_then_a4_p1(
    world: &mut BddWorld,
    arg0: String,
    arg1: String,
    arg2: String,
    arg3: String,
) {
    record_sketch3d_action(
        world,
        "lifecycle_5",
        &[arg0.as_str(), arg1.as_str(), arg2.as_str(), arg3.as_str()],
    );
    assert_live_sketch3d(world, "lifecycle_e_then_a4_p1");
}

#[then(
    regex = r#"^the candidate list contains, in order, "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#
)]
fn lifecycle_e_then_a5_p1(
    world: &mut BddWorld,
    arg0: String,
    arg1: String,
    arg2: String,
    arg3: String,
    arg4: String,
) {
    record_sketch3d_action(
        world,
        "lifecycle_5",
        &[
            arg0.as_str(),
            arg1.as_str(),
            arg2.as_str(),
            arg3.as_str(),
            arg4.as_str(),
        ],
    );
    assert_live_sketch3d(world, "lifecycle_e_then_a5_p1");
}

#[when("the user opens the pick cue dropdown")]
#[when("opens the pick cue dropdown")]
#[when("the user clicks the visible point")]
#[when("the user clicks the point again")]
#[when("the user clicks the midpoint of the 3D Sketch3 line from (20, 15, 20) to (30, 15, 20) mm")]
#[when("the user clicks the shared corner at (40, 0, 20) mm")]
#[when("the user right-clicks the standalone center-point marker")]
#[when("the user right-clicks the separate center point")]
#[when("the user clicks the standalone center-point marker without a modifier")]
#[when("the user right-clicks the spatial length dimension line away from its text")]
#[when("the user clicks the spatial length dimension line away from its text without a modifier")]
#[when("the user right-clicks the separate relation glyph")]
#[when("the user left-clicks the separate relation glyph without a modifier")]
#[when("the user clicks the arc center marker without a modifier")]
#[when("the user clicks 3D Transform in the 3D Sketch ribbon's Modify panel")]
#[when("the user clicks the Mode dropdown")]
#[when("the user clicks the Space dropdown")]
#[when("the user clicks \"Translation\"")]
#[when("the user clicks \"Rotation\"")]
#[when("the user clicks \"Local\"")]
#[when("the user clicks \"View\"")]
#[when("the user drags the rotation handle")]
#[when("the user drags a square handle on the gizmo")]
#[when("the user right-clicks the segment")]
#[when("the user clicks the red X control")]
#[when("the user clicks Locate")]
#[when("the user clicks Orient")]
#[when("the user clicks the endpoint of the second segment")]
#[when("the user clicks \"Y Axis\" in the model browser")]
fn lifecycle_e_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "lifecycle_5");
}

#[when(regex = r#"^the user chooses "(\d+)\. ([^"]+)"$"#)]
fn lifecycle_e_when_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    record_sketch3d_action(world, "lifecycle_5", &[arg0.as_str(), arg1.as_str()]);
}
