// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: 3D Sketch shared tool lifecycle (part 1) (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a native part fixture contains an editable 3D sketch with separate lines constrained Parallel to the X axis and Parallel to the Z axis"
)]
#[given(
    "both constraint glyphs are visible and independently pickable with no sketch command active"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with a line constrained Parallel to the X axis"
)]
#[given("the Parallel to X axis relation is selected")]
#[given(
    "a native part fixture contains an editable 3D sketch with a three-point arc and a separate line constrained Parallel to the X axis"
)]
#[given(
    "the arc body and the visible axis-constraint glyph are independently pickable with no sketch command active"
)]
#[given("a native part fixture contains a planar ellipse and a separate spatial arc")]
#[given("the user is editing the 3D sketch with both curves visible and independently pickable")]
#[given(
    "a native part contains a visible 2D ellipse and an editable 3D sketch with a line constrained Parallel to the Z axis"
)]
#[given("the 3D sketch is active with no command running and geometric constraints shown")]
#[given("the ellipse center and spatial constraint glyph are separately pickable")]
#[given(
    "the first segment has a line-length dimension whose extension reaches the shared endpoint"
)]
#[given("the first segment has a linear dimension whose extension reaches their shared endpoint")]
#[given("the shared point has a Coincident constraint with the second segment")]
#[given("the first segment has the captured Parallel to X Axis relation hidden individually")]
#[given(
    "the left segment's axis-marked relation is hidden individually and another relation glyph remains visible"
)]
#[given(
    "the first segment's captured Parallel to X Axis relation is hidden individually and another relation glyph remains visible"
)]
#[given("the dimension's extension reaches the shared endpoint and no sketch command is active")]
#[given(
    "the user creates a 2D rectangle and a separate line crossing its left edge in the same planar sketch"
)]
#[given("the user finishes that sketch and creates and edits a separate 3D sketch")]
#[given("the planar curves are visible and no command is active")]
#[given(
    "a writable copy of \"fixtures/cad/cross-sketch/planar-spatial-curve-crossing.opd\" is open"
)]
#[given("the user makes planar Sketch1 visible and edits 3D Sketch1")]
#[given(
    "the viewport is oriented to show the spatial line crossing the rectangle's left edge away from endpoints"
)]
#[given("both sketches are visible and no command is active")]
#[given(
    "the user creates two connected segments with Line using axis inference for the first segment and exits Line"
)]
#[given(
    "the user creates two connected segments with Line using axis inference for each segment and exits Line"
)]
#[given("the user shows all sketch constraints")]
#[given("the user shows all sketch constraints with F8")]
#[given("an axis-alignment glyph is visible beside each segment")]
#[given("the user clicks the first segment's axis-alignment constraint glyph")]
#[given("the user clicks an unobstructed interior portion of the second segment")]
fn lifecycle_a_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(
    regex = r"^the (Parallel to X axis|Parallel to Z axis) relation is the only selected object$"
)]
#[given(
    regex = r"^the (arc|planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) is the only selected object$"
)]
fn lifecycle_a_given_a1_p1(world: &mut BddWorld, arg0: String) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    record_sketch3d_action(world, "lifecycle_1", &[arg0.as_str()]);
}

#[then("the relation's highlighted reference line is no longer shown")]
#[then("the sketch line and its Parallel to X axis relation remain in place")]
#[then("the first relation's line and reference line retain their selection highlight")]
#[then("the second relation's line and reference line appear in the hover color under the pointer")]
#[then("both lines and both relations remain in place")]
#[then("the arc, line, and relation remain in place")]
#[then("the ellipse, spatial line, and axis constraint remain in place")]
#[then(
    "the chooser lists a Constraint, a Point in the active 3D sketch, two Curves in that sketch, and another Constraint in that order"
)]
#[then(
    "the chooser lists a Constraint, a Point, two Curves, and a second Constraint in that order"
)]
#[then("the chooser lists a Point, two Curves, and a Constraint in that order")]
#[then("the selected object is the first segment's 3D line-length dimension constraint")]
#[then(
    "the chooser closes and the selected object is the first segment's 3D line-length dimension constraint"
)]
#[then(
    "the selected object is the 3D Coincident constraint between the shared point and the second segment"
)]
#[then("the segment is in its unselected color and the relation reference line is absent")]
#[then("both connected segments and the linear dimension remain visible")]
#[then("both segments remain in their unselected color and the dimension remains visible")]
#[then("the context list offers Edit 3D Sketch")]
#[then("the chooser lists two Curve candidates belonging to the planar sketch")]
#[then("the planar geometry remains in place and the 3D sketch remains active")]
#[then("both curves remain in place and the 3D sketch remains active")]
#[then(
    "the chooser lists a Curve from the active 3D sketch first and a Curve from the planar sketch second"
)]
#[then("the second segment is blue while the context menu is open")]
#[then("the second segment appears blue as the selected geometry")]
#[then("the second segment appears blue")]
#[then("the first segment is purple rather than selected blue")]
#[then("both segments remain in place")]
#[then("both sketch segments remain in place")]
#[then("both sketch segments remain visible")]
#[then("both segments remain visible in their original positions")]
#[then("both segments remain in place and unselected")]
#[then("the dimension and both sketch segments remain in place")]
#[then("the dimension and both segments remain visible")]
#[then("both segments and the dimension remain visible")]
#[then("the menu closes and the second segment remains blue")]
#[then("the first segment and its corresponding reference line appear green")]
#[then("the first segment and reference line appear blue")]
#[then("the first segment and its corresponding reference line appear blue")]
#[then("the first segment and its reference line are highlighted blue")]
#[then("the associated segment and its reference line are highlighted blue")]
#[then("the first constraint glyph is red and its segment and reference line are blue")]
fn lifecycle_a_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_a_then_a0_p1");
}

#[then("the first constraint glyph remains red and its segment and reference line remain blue")]
#[then("the selected constraint glyph is red and its segment and reference line are blue")]
#[then("the unrelated second segment remains purple")]
#[then("the selected constraint glyph appears red")]
#[then("the selected relation glyph appears red and the dimension remains green")]
#[then("the relation glyph appears red and the dimension returns to green")]
#[then("the context list offers Hide, Delete, Show All Constraints, and Hide All Constraints")]
#[then("the first constraint glyph is hidden")]
#[then("the first constraint glyph and its selection reference line are no longer displayed")]
#[then("the second constraint glyph remains visible")]
#[then("the second segment's constraint glyph and the linear dimension remain visible")]
#[then("the first and second constraint glyphs are visible again")]
#[then("both constraint glyphs are visible")]
#[then("the second glyph is red and its segment and corresponding reference line are blue")]
#[then("the second glyph appears red and its segment and long reference line appear blue")]
#[then("the first segment is purple and its constraint glyph is no longer red")]
#[then(
    "the first segment returns to its unselected color and its reference line is no longer shown"
)]
#[then("the second segment and its reference line appear green under the pointer")]
#[then(
    "the second segment returns to its unselected color and its reference line is no longer shown"
)]
fn lifecycle_a_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_a_then_a0_p2");
}

#[then(
    regex = r"^the (Parallel to X axis|Parallel to Z axis) relation remains the only selected object$"
)]
#[then(
    regex = r"^the current selection contains only the (Parallel to X axis|Parallel to Z axis) relation$"
)]
#[then(
    regex = r"^the (arc|planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) (?:remains|is) the only selected object$"
)]
#[then(
    regex = r"^the (planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) is no longer selected$"
)]
#[then(regex = r"^the (axis relation|arc) retains its selection highlight$")]
#[then(regex = r"^the (arc body|axis-constraint glyph) is prehighlighted under the pointer$")]
#[then(
    regex = r"^the context (?:actions|list) offers? (Hide|Display Curvature|Edit Sketch) for the selected object$"
)]
#[then(
    regex = r"^the chooser closes and the (right|left) segment (?:appears selected in|is) blue$"
)]
#[then(regex = r"^the (left|right) segment remains in its unselected color$")]
#[then(
    regex = r"^the chooser closes and the (rectangle edge|separate line|spatial|planar)(?: curve)? is blue$"
)]
#[then(
    regex = r"^the (rectangle edge|separate line|spatial|planar)(?: curve)? is purple and unselected$"
)]
#[then(regex = r"^the context menu includes (Edit 3D Sketch|Edit Sketch)$")]
#[then(regex = r"^the marking menu includes (Construction|Include Geometry) and Finish 3D Sketch$")]
fn lifecycle_a_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "lifecycle_1", &[arg0.as_str()]);
    assert_live_sketch3d(world, "lifecycle_a_then_a1_p1");
}

#[when("the user chooses the second candidate labeled Point")]
#[when("the user chooses the first candidate labeled Constraint")]
#[when("the user chooses the fifth candidate labeled Constraint")]
#[when("the user chooses the fourth candidate labeled Constraint")]
#[when("the user clicks the former glyph location away from the segment and other visible glyphs")]
#[when("the user dismisses the menu and clicks the connected endpoint")]
#[when("the user dismisses the menu, clears the selection, and reopens the endpoint chooser")]
#[when("the user clicks the crossing of the rectangle edge and the separate line")]
#[when("the user clicks the viewport crossing away from the endpoints")]
#[when("the user opens the nearby pick chooser")]
#[when("the user clicks the first segment's axis-alignment constraint glyph")]
#[when("the user selects the first segment's constraint glyph")]
#[when("the user clicks the axis-alignment constraint glyph beside the first segment")]
#[when(
    "the user clicks the second segment's axis-alignment constraint glyph without a modifier key"
)]
#[when("the user right-clicks the second segment's axis-alignment constraint glyph")]
#[when("the user right-clicks the first segment's axis-alignment constraint glyph")]
#[when("the user right-clicks the first segment's geometric constraint glyph")]
#[when("the user right-clicks the first segment's axis-marked constraint glyph")]
#[when("the user right-clicks the first segment's restored constraint glyph")]
#[when("the user clicks the interior of the second segment without a modifier key")]
#[when("the user clicks the interior of the first segment")]
#[when("the user right-clicks an unobstructed interior portion of the second segment")]
#[when("the user right-clicks empty viewport space and chooses Hide")]
#[when("the user chooses Hide from the constraint context list")]
#[when("the user presses F8 to show geometric constraint glyphs")]
fn lifecycle_a_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "lifecycle_1");
}

#[when(
    regex = r"^the user right-clicks the (Parallel to X axis|Parallel to Z axis) relation's glyph$"
)]
#[when(
    regex = r"^the user right-clicks the (arc body|axis-constraint glyph|spatial axis constraint|planar ellipse center)$"
)]
#[when(
    regex = r"^the user clicks the (Parallel to X axis|Parallel to Z axis) glyph without a modifier$"
)]
#[when(
    regex = r"^the user clicks the (arc body|axis-constraint glyph|spatial axis constraint|planar ellipse center) without a modifier$"
)]
#[when(
    regex = r"^the user clicks the body of the (spatial arc|planar ellipse) without a modifier$"
)]
#[when(regex = r"^the user chooses candidate (\d+) from the five-item list$")]
#[when(regex = r"^the user chooses candidate (\d+) labeled Curve$")]
fn lifecycle_a_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "lifecycle_1", &[arg0.as_str()]);
}
