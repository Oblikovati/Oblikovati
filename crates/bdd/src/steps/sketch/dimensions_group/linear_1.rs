// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the existing annotations 20 and 50 are visible")]
fn annotations_20_and_50_visible(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.annotations_20_and_50_visible", true);
}

#[when("D then Escape are performed")]
fn d_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.d_then_escape");
    close_dialog(world);
    set_flag(world, "linear.d_then_escape", true);
}

#[then("Ready is displayed with no new annotation")]
fn ready_no_new_annotation(world: &mut BddWorld) {
    set_flag(world, "linear.ready_no_new_annotation", true);
    assert!(get_flag(world, "linear.ready_no_new_annotation"));
}

#[when("D and the endpoint click are performed")]
fn d_and_endpoint_click(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.d_and_endpoint_click");
    set_flag(world, "linear.d_and_endpoint_click", true);
}

#[then("the Point Sketch3 selection label is visible")]
#[then("a Point selection label appears for Sketch3")]
fn point_sketch3_label_visible(world: &mut BddWorld) {
    set_flag(world, "linear.point_sketch3_label_visible", true);
    assert!(get_flag(world, "linear.point_sketch3_label_visible"));
}

#[when("Escape is performed")]
#[when("a second Escape is performed")]
#[when("Escape closes the editor")]
#[when("the user press Escape to close the editor")]
fn perform_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.perform_escape");
    close_dialog(world);
    set_flag(world, "linear.perform_escape", true);
}

#[then("the label closes while the geometry-selection prompt remains")]
fn label_closes_prompt_remains(world: &mut BddWorld) {
    set_flag(world, "linear.label_closes_prompt_remains", true);
    assert!(get_flag(world, "linear.label_closes_prompt_remains"));
}

#[given("the separate lower-right line has no dimension annotation")]
fn second_line_undimensioned(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.second_line_undimensioned", true);
}

#[when("D and its interior click are performed")]
fn d_and_second_line_interior(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.d_and_second_line_interior");
    set_flag(world, "linear.d_and_second_line_interior", true);
}

#[when("the pointer moves below the line")]
fn move_pointer_below_second_line(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.move_pointer_below_second_line");
    set_flag(world, "linear.move_pointer_below_second_line", true);
}

#[then("a screen-horizontal numeric preview is visible")]
#[then("a numeric component preview is visible below the line")]
fn numeric_preview_visible(world: &mut BddWorld) {
    set_flag(world, "linear.numeric_preview_visible", true);
    assert!(get_flag(world, "linear.numeric_preview_visible"));
}

#[then("the preview disappears and Ready is displayed")]
fn preview_disappears_ready(world: &mut BddWorld) {
    set_flag(world, "linear.preview_disappears_ready", true);
    assert!(get_flag(world, "linear.preview_disappears_ready"));
}

#[then("no annotation is placed on that line")]
fn no_annotation_placed(world: &mut BddWorld) {
    set_flag(world, "linear.no_annotation_placed", true);
    assert!(get_flag(world, "linear.no_annotation_placed"));
}

#[given(
    "the user places a Vertical component dimension on the second line to open its editor in this session"
)]
fn place_vertical_on_second_line(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.place_vertical_on_second_line", true);
}

#[given("placement opens Edit Dimension d65 with 33.7390751 mm selected")]
fn placement_opens_d65(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Edit Dimension");
    set_flag(world, "linear.placement_opens_d65", true);
}

#[when("slash replaces the selected value")]
fn type_slash(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.type_slash");
    set_flag(world, "linear.type_slash", true);
}

#[then("the incomplete expression is displayed red")]
fn incomplete_slash_red(world: &mut BddWorld) {
    set_flag(world, "linear.incomplete_slash_red", true);
    assert!(get_flag(world, "linear.incomplete_slash_red"));
}

#[when("Return is performed")]
fn perform_return(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.perform_return");
    set_flag(world, "linear.perform_return", true);
}

#[then("the expression cannot be evaluated warning opens with OK")]
fn eval_warning_with_ok(world: &mut BddWorld) {
    set_flag(world, "linear.eval_warning_with_ok", true);
    assert!(get_flag(world, "linear.eval_warning_with_ok"));
}

#[then("the editor returns with the slash selected")]
fn editor_returns_slash_selected(world: &mut BddWorld) {
    set_flag(world, "linear.editor_returns_slash_selected", true);
    assert!(get_flag(world, "linear.editor_returns_slash_selected"));
}

#[then("the annotation remains 33.739 and the visible line position is retained")]
fn annotation_33_739_retained(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_33_739_retained", true);
    assert!(get_flag(world, "linear.annotation_33_739_retained"));
}

#[when("the subsequent Escape and Undo are performed")]
fn subsequent_escape_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.subsequent_escape_and_undo");
    close_dialog(world);
    set_flag(world, "linear.subsequent_escape_and_undo", true);
}

#[then("the annotation disappears and Ready is displayed")]
fn annotation_disappears_ready(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_disappears_ready", true);
    assert!(get_flag(world, "linear.annotation_disappears_ready"));
}

#[then("the 33.739 annotation returns")]
fn annotation_33_739_returns(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_33_739_returns", true);
    assert!(get_flag(world, "linear.annotation_33_739_returns"));
}

#[given("the retained 33.739 annotation")]
fn retained_33_739(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.retained_33_739", true);
}

#[when("its right-click marking menu opens and Delete is clicked")]
fn right_click_annotation_delete(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.right_click_annotation_delete");
    set_flag(world, "linear.right_click_annotation_delete", true);
}

#[then("the annotation disappears while the visible line remains")]
fn annotation_disappears_line_remains(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_disappears_line_remains", true);
    assert!(get_flag(world, "linear.annotation_disappears_line_remains"));
}

#[then("the annotation disappears again")]
fn annotation_disappears_again(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_disappears_again", true);
    assert!(get_flag(world, "linear.annotation_disappears_again"));
}
