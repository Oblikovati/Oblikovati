// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: 3D Sketch shared tool lifecycle (part 3) (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and edits a 3D sketch with two connected straight segments")]
#[given("the user creates and edits a 3D sketch with two connected line segments")]
#[given(
    "the user creates and edits a 3D sketch with two connected segments using axis inference for the first segment"
)]
#[given(
    "the user adds a length dimension to the first segment, accepts its measured value, and exits Dimension"
)]
#[given("no sketch item is selected")]
#[given(
    "one segment has a visible Z-marked geometric constraint and the other has a linear dimension"
)]
#[given("no command is active and geometric constraint glyphs are shown")]
#[given("`fixtures/cad/blank-metric-part.opd` is open and no 3D sketch is being edited")]
#[given("the user creates and finishes two named 3D sketches, one containing separate lines")]
#[given("no 3D sketch is being edited")]
#[given("the user creates and edits an empty 3D sketch named Empty3DSketch")]
#[given(
    "the user creates a 3D sketch named FreeLines with separate straight segments, finishes it and selects its browser entry"
)]
#[given(
    "the user creates a 3D sketch named FreeLines with separate straight segments and finishes it"
)]
#[given("the user creates and edits a 3D sketch named FreeLines with accepted straight segments")]
#[given(
    "the user creates a 3D sketch with two connected straight segments and finishes the sketch"
)]
#[given(
    "the user creates a solid loft in-session using the five separate section loops in 3D Sketch1"
)]
#[given("the browser shows the sketch both independently and beneath the loft")]
#[given(
    "the user creates a separate 3D Sketch2 with two longitudinal interpolation splines and finishes it"
)]
#[given("the first spline passes through (-18, -10, 20), (0, -10, 24) and (18, -10, 20) mm")]
#[given("the second spline passes through (-18, -7, 20), (0, -7, 24) and (18, -7, 20) mm")]
#[given("the lofted solid is visible in the modeling environment")]
#[given(
    "the user creates a spatial line and then starts a second line on an unobstructed interior portion of the first"
)]
#[given(
    "the user creates an original spatial line and two branch lines from the same interior junction point"
)]
#[given("the shared branch point is coincident with the original line")]
#[given("all constraint glyphs are hidden and neither segment is selected")]
fn lifecycle_c_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[then("both segments remain purple")]
#[then("both segments remain in their unselected color")]
#[then("both adjacent segments remain in their unselected color")]
#[then("the first segment remains purple and its dimension is no longer blue")]
#[then("the context controls include Construction and Show Constraints")]
#[then("the dimension remains visible in green and is no longer selected")]
#[then("the dimension returns to its unselected green appearance")]
#[then("the dimension remains visible in its unselected color")]
#[then("the relation context list offers Hide")]
#[then("the relation context menu offers Hide")]
#[then("the constraint context menu offers Hide")]
#[then("the first segment returns to purple and its relation glyph loses the red highlight")]
#[then("the previously highlighted reference line is no longer displayed")]
#[then("the associated constraint line returns to its unselected color")]
#[then("the long reference line and red constraint highlight are no longer shown")]
#[then("the constraint glyph appears red and its associated line appears blue")]
#[then("a long reference line with marked ends appears blue")]
#[then("that glyph appears red and its segment and long reference line appear blue")]
#[then("the constraint glyph appears red and its associated line and reference line appear blue")]
#[then("the glyph is highlighted red and the associated segment is highlighted blue")]
#[then("the associated reference line is displayed in blue")]
#[then("the linear dimension remains in its unselected color")]
#[then("the dimension returns to its unselected color")]
#[then("the context menu includes Dimension Properties and Edit 3D Sketch")]
#[then("the sketch geometry remains in place")]
#[then("the connected geometry remains in place")]
#[then("the geometry and dimension remain in place")]
#[then("the connected geometry and linear dimension remain in place")]
#[then("the other segment remains in its unselected color")]
#[then("Command Search closes and the active 3D sketch remains visible")]
#[then("a 3D Sketch1 entry appears in the model browser")]
#[then("the 3D Sketch contextual ribbon becomes active")]
#[then("the 3D Sketch ribbon becomes active")]
#[then(
    "the ribbon exposes the 3D sketch drawing, constraint, pattern, modify, insert, format, and finish controls"
)]
#[then("a new 3D sketch entry appears after the existing sketch entries")]
#[then("the existing solid and sketch geometry remain visible")]
#[then("no modal dialog opens")]
#[then("no command dialog opens")]
#[then("Start 2D Sketch is disabled")]
#[then("Start 3D Sketch is available")]
fn lifecycle_c_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_c_then_a0_p1");
}

#[then("the active sketch editing environment ends")]
#[then("the part modeling ribbon becomes active")]
#[then("the existing 3D sketch entry remains in the model browser")]
#[then("the existing sketch entry remains in the model browser")]
#[then("the same sketch entry remains in the model browser")]
#[then("no additional 3D sketch entry appears in the model browser")]
#[then("the existing sketch entry remains in the model browser without a duplicate entry")]
#[then("the existing sketch is opened for editing")]
#[then("its accepted curves remain visible and unselected")]
#[then("the sketch curves remain visible and unselected")]
#[then("the context menu offers \"Edit 3D Sketch\"")]
#[then("the accepted sketch geometry remains visible")]
#[then("the 3D sketch geometry remains visible")]
#[then("3D sketch editing resumes")]
#[then("the Finish control is available")]
#[then("the sketch geometry is highlighted in the viewport")]
#[then("the menu offers Edit 3D Sketch and Unshare")]
#[then("the sketch's multiple separated section outlines are visible")]
#[then("the part returns to the modeling environment with the lofted model visible")]
#[then("the modeling environment and the developed solid are displayed again")]
#[then("the two long curves are visible in the viewport")]
#[then("the developed solid is not displayed in the observed sketch-edit view")]
#[then("the captured list contains a Constraint entry followed by Point and two Curve entries")]
#[then("the captured list contains Constraint, Point, Curve and Curve entries")]
#[then("the Point and Curve entries identify the active sketch")]
#[then("the other two geometric targets remain unselected")]
#[then("the other two lines remain unselected")]
#[then("all three lines remain in place")]
#[then("the new line's start point remains coincident with the original line")]
#[then("the captured list contains Point, Curve and Curve entries")]
#[then("the geometric Constraint entry is absent")]
#[then("the captured list again contains Constraint, Point, Curve and Curve entries")]
#[then("the captured list contains one Constraint, one Point and three Curve entries")]
#[then("the captured list contains one Point and three Curve entries")]
#[then(
    "the chooser lists \"1. Point (3D Sketch1)\", \"2. Curve (3D Sketch1)\", and \"3. Curve (3D Sketch1)\""
)]
fn lifecycle_c_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "lifecycle_c_then_a0_p2");
}

#[then(
    regex = r"^the (junction point|newly created line|original line|first branch line|second branch line) appears in the selection color$"
)]
#[then(regex = r"^the (first|second) segment remains purple$")]
fn lifecycle_c_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "lifecycle_3", &[arg0.as_str()]);
    assert_live_sketch3d(world, "lifecycle_c_then_a1_p1");
}

#[when("the user clicks the dimension text and right-clicks empty viewport space")]
#[when("the user presses Escape and clicks the second segment without a modifier")]
#[when("the user presses Escape and clicks empty viewport space")]
#[when(
    "the user clicks the axis-alignment glyph beside the first segment and right-clicks empty viewport space"
)]
#[when(
    "the user clicks the first segment's axis-marked constraint glyph and right-clicks empty viewport space"
)]
#[when("the user clicks the Z-marked constraint glyph and right-clicks empty viewport space")]
#[when("the user clicks the same Z-marked glyph and right-clicks empty viewport space")]
#[when("the user clicks the glyph on the first segment and right-clicks empty viewport space")]
#[when("the user clicks the glyph on the second segment and right-clicks empty viewport space")]
#[when(
    "the user presses Escape, clicks the axis-alignment glyph, and right-clicks empty viewport space"
)]
#[when("the user clicks the other segment's dimension text and right-clicks empty viewport space")]
#[when("the user opens the Start 2D Sketch menu")]
#[when("the user opens the Start 2D Sketch menu from the 3D Model ribbon")]
#[when("chooses Start 3D Sketch")]
#[when("the user chooses Start 3D Sketch")]
#[when("the user clicks Start 3D Sketch on the ribbon")]
#[when("the user right-clicks the finished sketch browser entry")]
#[when("the user chooses \"Edit 3D Sketch\"")]
#[when("the user chooses Edit 3D Sketch")]
#[when("the user double-clicks the sketch entry in the model browser")]
#[when("the user clicks Finish 3D Sketch")]
#[when("the user right-clicks the sketch beneath the expanded loft")]
#[when("the user opens 3D Sketch2 for editing from its browser entry")]
#[when("the user clicks the junction and opens the selection candidate list")]
#[when("the user clicks the same junction and opens the selection candidate list")]
#[when("the user dismisses the chooser and presses F9")]
#[when("the user dismisses the chooser and presses F8")]
#[when("the user clicks the shared endpoint and opens the nearby pick chooser")]
#[when("the user clicks the shared endpoint and opens the selection chooser")]
#[when("the user clicks the shared endpoint and opens the five-item selection chooser")]
#[when("the user clicks the shared endpoint and opens its five-item selection chooser")]
fn lifecycle_c_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "lifecycle_3");
}

#[when(
    regex = r"^the user clicks the (dimension line|left extension line) of the length dimension$"
)]
#[when(
    regex = r"^the user presses Escape, clicks the dimension (text|line) without a modifier, and right-clicks empty viewport space$"
)]
#[when(
    regex = r"^the user chooses the (Point|Curve for the newly created line|Curve for the original line) candidate$"
)]
#[when(
    regex = r"^the user chooses the Curve candidate for the (original line|first branch line|second branch line)$"
)]
#[when(regex = r"^the user chooses curve candidate (\d+)$")]
fn lifecycle_c_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "lifecycle_3", &[arg0.as_str()]);
}
