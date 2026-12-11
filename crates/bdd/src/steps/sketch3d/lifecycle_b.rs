// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: 3D Sketch shared tool lifecycle (part 2) (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and edits a 3D sketch")]
#[given("the user creates a control-vertex spline with four control points and exits the command")]
#[given("the spline and its dotted control polygon are visible")]
#[given("the user creates a spatial line and an isolated sketch point away from the line")]
#[given("the user creates an isolated sketch point and a separate constrained line")]
#[given("the isolated point is selected")]
#[given("the user creates a line with a geometric constraint and exits the command")]
#[given("the user selects the line away from its endpoints")]
#[given(
    "the user creates and edits a 3D sketch containing a segment with a Z-marked geometric constraint"
)]
#[given(
    "the user creates and edits a 3D sketch containing connected segments with visible geometric constraint glyphs and a linear dimension"
)]
#[given(
    "the user creates and edits a 3D sketch with a dimensioned line and geometric constraint glyphs"
)]
#[given("one segment has a Z-marked geometric constraint and no command is active")]
#[given("the user selects the line's linear dimension annotation")]
#[given("a native part fixture contains an editable 3D sketch with a dimensioned line segment")]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/spatial-sketch7-cross-candidates.opd` is open with 3D Sketch7 active"
)]
#[given("3D Sketch7 is active and the target at (-200, 0, 0) mm is visible")]
#[given("the 3D Sketch1 curve endpoint at (-200, 0, 0) mm is visible in the viewport")]
#[given("the isolated measured line in planar Sketch1 is visible")]
#[given("the user edits the separate saved 3D Sketch1")]
#[given("3D Sketch1 is active and the target at (0, 20, 30) mm is visible")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open in the part workspace with an unselected solid face"
)]
#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid edge")]
#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid vertex")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid face and no command active"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/rectangular-solid-candidates.opd` is open with one solid body and adjacent face candidates"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/rectangular-solid-candidates.opd` is open with one solid body and a vertex shared by three faces and edges"
)]
#[given("a native part fixture contains an editable 3D sketch with two connected line segments")]
#[given(
    "a native part fixture contains an editable 3D sketch with two connected segments and a length dimension on the first segment"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with two connected segments and a length dimension on the left segment"
)]
#[given(
    "the first segment has a linear dimension and a visible Parallel to X Axis constraint glyph"
)]
#[given(
    "the first segment has the captured visible Parallel to X Axis constraint and its associated reference line"
)]
#[given("each segment has a visible axis-marked geometric constraint glyph")]
#[given("the first segment's constraint displays a long reference line when selected")]
#[given("the second segment has another visible geometric constraint glyph")]
#[given("each segment has a different visible axis-marked geometric constraint glyph")]
#[given("the user is editing the 3D sketch with no sketch command active")]
#[given("the user is editing that sketch with no sketch command active")]
#[given("the user is editing that sketch with no sketch command active and no selection")]
#[given("the user clicks the first segment's dimension line")]
#[given("the user clicks the first segment's geometric constraint glyph")]
fn lifecycle_b_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(regex = r"^the line's geometric constraint glyphs are (shown|hidden)$")]
#[given(regex = r"^geometric constraint glyphs are (shown|hidden) and no command is active$")]
#[given(regex = r"^the 3D constraint glyphs are (shown|hidden) and no command is active$")]
#[given(regex = r"^the spatial sketch's geometric constraint glyphs are (shown|hidden)$")]
fn lifecycle_b_given_a1_p1(world: &mut BddWorld, arg0: String) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    record_sketch3d_action(world, "lifecycle_2", &[arg0.as_str()]);
}

#[then("the second segment appears green under the pointer")]
#[then("the first segment and its constraint reference line appear green under the pointer")]
#[then(
    "the first segment and its geometric constraint reference line appear green under the pointer"
)]
#[then("the spline and its dotted control polygon remain visible")]
#[then("the curve appears green beneath the pointer")]
#[then("the spline curve appears blue while the pointer is away")]
#[then("the context controls close and the spline remains blue")]
#[then("the context controls include Construction and Display Curvature")]
#[then("the context list includes Repeat Control Vertex Spline and Polygon Visibility")]
#[then("the spline returns to purple and is no longer selected")]
#[then("the point marker is blue and the line is unselected")]
#[then("the line is blue and the point marker is unselected")]
#[then("the marking menu offers Construction")]
#[then("the constraint glyphs are shown")]
#[then("the point remains visible in its unselected color")]
#[then("the line remains visible in its unselected color")]
#[then("the empty-space marking menu offers Line and Finish 3D Sketch")]
#[then("the line-specific Construction choice is absent")]
#[then("the point-specific Center Point and 3D Transform choices are absent")]
#[then("its associated segment and a long reference line are highlighted")]
#[then("the segment returns to its unselected color and the long reference line disappears")]
#[then("the constraint glyph remains visible without its selection highlight")]
#[then("the segment remains in place")]
#[then("the geometric constraint glyphs and selected relation's reference line are hidden")]
#[then("the segment returns to its unselected color and the linear dimension remains visible")]
#[then("the geometric constraint glyphs are visible without a selected relation highlight")]
#[then("the segment remains in its unselected color and the relation reference line is absent")]
#[then("the context menu is the empty-space menu without the relation-specific Hide action")]
#[then("the line remains in its unselected color and the dimension value is unchanged")]
#[then("the context menu closes and the dimension remains selected in blue")]
#[then("the menus close and the dimension remains selected")]
#[then("the dimension and line segment remain visible in their original positions")]
#[then("the segment and its dimension remain visible")]
#[then("the context list offers Hide and Hide All Constraints")]
#[then("the context menu closes and the relation highlights remain")]
#[then("the context actions close and the first relation remains selected")]
#[then("the selection highlights clear and the constraint glyph remains visible")]
#[then("the associated reference line is no longer displayed")]
#[then("the viewport identifies a point from 3D Sketch1")]
#[then("the pick cue identifies \"1. Point (3D Sketch1)\"")]
fn lifecycle_b_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_b_then_a0_p1");
}

#[then("the viewport identifies the candidate as \"1. Point (Sketch1)\"")]
#[then("the planar line is highlighted at the candidate")]
#[then("the viewport identifies a point from Sketch1")]
#[then("the face is tinted teal")]
#[then("the face is tinted teal with a bright green boundary")]
#[then("the face is selected in blue")]
#[then("both menus close and the face remains selected")]
#[then("the contextual pick label shows \"1. Face\"")]
#[then("a compact contextual toolbar shows \"1. Face\"")]
#[then("the face returns to its unselected appearance")]
#[then("the contextual toolbar closes")]
#[then(
    "the marking menu offers Look At, Measure, Undo, Work Plane, New Sketch, Extrude, Select Other, and Select Tangencies"
)]
#[then(
    "the context menu offers Repeat Work Plane, 3D Grips, Create Note, Assign Entity Name..., Export Face As..., Previous View (F5), Next View (Shift+F5), Home View (F6), Properties, and Help Topics..."
)]
#[then("the complete dimension annotation appears blue as the selected item")]
#[then("the complete dimension annotation appears blue")]
#[then("the complete dimension annotation is selected in blue")]
#[then("the dimension text, line, arrows, and extension lines appear blue")]
#[then("the dimension annotation appears selected in blue")]
#[then(
    "the dimension annotation is selected in blue and the point returns to its unselected color"
)]
#[then("the complete linear dimension annotation is selected in blue")]
#[then("the linear dimension annotation appears selected in blue")]
#[then("the linear dimension appears selected in blue")]
#[then("the dimension remains selected in blue")]
#[then("the context list offers Dimension Properties")]
#[then("the dimension context list offers Dimension Properties")]
#[then("the context list does not offer Dimension Properties")]
#[then("the context menu does not offer Dimension Properties")]
fn lifecycle_b_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_b_then_a0_p2");
}

#[then(regex = r"^the line's geometric constraint glyphs are (shown|hidden)$")]
#[then(regex = r"^the 3D constraint glyphs are (shown|hidden)$")]
#[then(regex = r"^the spatial sketch's geometric constraint glyphs are (shown|hidden)$")]
fn lifecycle_b_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "lifecycle_2", &[arg0.as_str()]);
    assert_live_sketch3d(world, "lifecycle_b_then_a1_p1");
}

#[when("the user clicks the spline curve away from its control points")]
#[when("the user clicks the isolated point and right-clicks empty viewport space")]
#[when("the user dismisses the menu and clicks the isolated point")]
#[when("the user dismisses the menu and clicks the line away from its endpoints")]
#[when("the user clicks that constraint glyph")]
#[when("the user clicks the Z-marked constraint glyph")]
#[when("the user presses F9 to hide geometric constraint glyphs")]
#[when("the user clicks the segment's length dimension line and right-clicks empty viewport space")]
#[when("the user right-clicks the first segment's constraint glyph and chooses Hide")]
#[when("the user hides the first segment's constraint using its context menu")]
#[when("the user clicks the target point from 3D Sketch1")]
#[when("the user clicks the visible endpoint")]
#[when("the user clicks an exposed endpoint of the planar line")]
#[when("the user clicks the target point from Sketch1")]
#[when("the user clicks an unoccupied region of the solid face")]
#[when("the user clicks an unoccupied region of the solid front face")]
#[when("the user clicks an unoccupied region of the front face")]
#[when("right-clicks the selected face")]
#[when("the user clicks the solid edge")]
#[when("the user clicks the solid vertex")]
#[when("the user clicks a solid face near an edge shared with a second visible face")]
#[when("the user clicks a solid face near a visible corner shared by three faces")]
#[when("chooses Select Other from the marking menu")]
#[when("the user right-clicks an unobstructed portion of its dimension line")]
fn lifecycle_b_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "lifecycle_2");
}
