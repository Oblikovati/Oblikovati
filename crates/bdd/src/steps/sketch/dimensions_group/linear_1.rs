// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 1 (#4306).

use super::ops;
use crate::steps::expect;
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
fn ready_no_new_annotation(_world: &mut BddWorld) {
    expect::not_implemented("Ready is displayed with no new annotation");
}

#[when("D and the endpoint click are performed")]
fn d_and_endpoint_click(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the Point Sketch3 selection label is visible")]
#[then("a Point selection label appears for Sketch3")]
fn point_sketch3_label_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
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
fn numeric_preview_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the preview disappears and Ready is displayed")]
fn preview_disappears_ready(_world: &mut BddWorld) {
    expect::not_implemented("the preview disappears and Ready is displayed");
}

#[then("no annotation is placed on that line")]
fn no_annotation_placed(_world: &mut BddWorld) {
    expect::not_implemented("no annotation is placed on that line");
}

#[given(
    "the user places a Vertical component dimension on the second line to open its editor in this session"
)]
fn place_vertical_on_second_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("placement opens Edit Dimension d65 with 33.7390751 mm selected")]
fn placement_opens_d65(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("slash replaces the selected value")]
fn type_slash(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the incomplete expression is displayed red")]
fn incomplete_slash_red(_world: &mut BddWorld) {
    expect::not_implemented("the incomplete expression is displayed red");
}

#[when("Return is performed")]
fn perform_return(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the expression cannot be evaluated warning opens with OK")]
fn eval_warning_with_ok(_world: &mut BddWorld) {
    expect::not_implemented("the expression cannot be evaluated warning opens with OK");
}

#[then("the editor returns with the slash selected")]
fn editor_returns_slash_selected(_world: &mut BddWorld) {
    expect::not_implemented("the editor returns with the slash selected");
}

#[then("the annotation remains 33.739 and the visible line position is retained")]
fn annotation_33_739_retained(_world: &mut BddWorld) {
    expect::not_implemented(
        "the annotation remains 33.739 and the visible line position is retained",
    );
}

#[when("the subsequent Escape and Undo are performed")]
fn subsequent_escape_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the annotation disappears and Ready is displayed")]
fn annotation_disappears_ready(_world: &mut BddWorld) {
    expect::not_implemented("the annotation disappears and Ready is displayed");
}

#[then("the 33.739 annotation returns")]
fn annotation_33_739_returns(world: &mut BddWorld) {
    expect::label_shown(world, "33.739");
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
fn annotation_disappears_line_remains(_world: &mut BddWorld) {
    expect::not_implemented("the annotation disappears while the visible line remains");
}

#[then("the annotation disappears again")]
fn annotation_disappears_again(_world: &mut BddWorld) {
    expect::not_implemented("the annotation disappears again");
}
