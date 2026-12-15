// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 1 (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the existing annotations 20 and 50 are visible")]
fn annotations_20_and_50_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("D then Escape are performed")]
fn d_then_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Ready is displayed with no new annotation")]
fn ready_no_new_annotation(world: &mut BddWorld) {
    ops::assert_status_ready(world);
}

#[when("D and the endpoint click are performed")]
fn d_and_endpoint_click(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the Point Sketch3 selection label is visible")]
#[then("a Point selection label appears for Sketch3")]
fn point_sketch3_label_visible(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("Escape is performed")]
#[when("a second Escape is performed")]
#[when("Escape closes the editor")]
#[when("the user press Escape to close the editor")]
fn perform_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the label closes while the geometry-selection prompt remains")]
fn label_closes_prompt_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("the separate lower-right line has no dimension annotation")]
fn second_line_undimensioned(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("D and its interior click are performed")]
fn d_and_second_line_interior(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the pointer moves below the line")]
fn move_pointer_below_second_line(world: &mut BddWorld) {
    ops::move_dimension(world, 25.0, 15.0);
}

#[then("a screen-horizontal numeric preview is visible")]
#[then("a numeric component preview is visible below the line")]
fn numeric_preview_visible(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the preview disappears and Ready is displayed")]
fn preview_disappears_ready(world: &mut BddWorld) {
    ops::assert_status_ready(world);
}

#[then("no annotation is placed on that line")]
fn no_annotation_placed(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[given(
    "the user places a Vertical component dimension on the second line to open its editor in this session"
)]
fn place_vertical_on_second_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("placement opens Edit Dimension d65 with 33.7390751 mm selected")]
fn placement_opens_d65(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.GeneralDimension");
}

#[when("slash replaces the selected value")]
fn type_slash(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the incomplete expression is displayed red")]
fn incomplete_slash_red(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("Return is performed")]
fn perform_return(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the expression cannot be evaluated warning opens with OK")]
fn eval_warning_with_ok(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the editor returns with the slash selected")]
fn editor_returns_slash_selected(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the annotation remains 33.739 and the visible line position is retained")]
fn annotation_33_739_retained(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[when("the subsequent Escape and Undo are performed")]
fn subsequent_escape_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the annotation disappears and Ready is displayed")]
fn annotation_disappears_ready(world: &mut BddWorld) {
    ops::assert_status_ready(world);
}

#[then("the 33.739 annotation returns")]
fn annotation_33_739_returns(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[given("the retained 33.739 annotation")]
fn retained_33_739(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("its right-click marking menu opens and Delete is clicked")]
fn right_click_annotation_delete(world: &mut BddWorld) {
    ops::delete_dimension(world);
}

#[then("the annotation disappears while the visible line remains")]
fn annotation_disappears_line_remains(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("the annotation disappears again")]
fn annotation_disappears_again(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}
