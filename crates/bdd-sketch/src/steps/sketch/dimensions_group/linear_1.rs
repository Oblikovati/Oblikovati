// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 1 (#4306).

use super::super::pick;
use super::{annotation, line_tool, ops, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the existing annotations 20 and 50 are visible")]
fn annotations_20_and_50_visible(world: &mut BddWorld) {
    annotation::shown(world, &["20", "50"]);
}

#[when("D then Escape are performed")]
fn d_then_escape(world: &mut BddWorld) {
    round_tool::press_d(world);
    annotation::escape(world, 1);
}

#[then("Ready is displayed with no new annotation")]
fn ready_no_new_annotation(world: &mut BddWorld) {
    round_tool::preview_gone(world);
    annotation::shown(world, &["20", "50"]);
}

#[when("D and the endpoint click are performed")]
fn d_and_endpoint_click(world: &mut BddWorld) {
    round_tool::press_d(world);
    let [end, _] = line_tool::both_ends(world, 0);
    pick::click(world, end);
}

#[then("the Point Sketch3 selection label is visible")]
#[then("a Point selection label appears for Sketch3")]
fn point_sketch3_label_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Point (Sketch3)"]);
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
    expect::text_absent(world, &["Point (Sketch3)"]);
    expect::status(world, &["Select an entity"]);
}

#[given("the separate lower-right line has no dimension annotation")]
fn second_line_undimensioned(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
    annotation::shown(world, &["20", "50"]);
    assert_eq!(ops::fetch_active_dimensions(world).len(), 2);
}

#[when("D and its interior click are performed")]
fn d_and_second_line_interior(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 1)];
    line_tool::select(world, &picks);
}

#[when("the pointer moves below the line")]
fn move_pointer_below_second_line(world: &mut BddWorld) {
    let place = line_tool::below(world, 1);
    pick::hover(world, place);
}

#[then("a screen-horizontal numeric preview is visible")]
#[then("a numeric component preview is visible below the line")]
fn numeric_preview_visible(world: &mut BddWorld) {
    line_tool::size_follows_pointer(world);
}

#[then("the preview disappears and Ready is displayed")]
fn preview_disappears_ready(world: &mut BddWorld) {
    round_tool::preview_gone(world);
}

#[then("no annotation is placed on that line")]
fn no_annotation_placed(world: &mut BddWorld) {
    assert_eq!(ops::fetch_active_dimensions(world).len(), 2);
}

#[given(
    "the user places a Vertical component dimension on the second line to open its editor in this session"
)]
fn place_vertical_on_second_line(world: &mut BddWorld) {
    let picks = [line_tool::curve(world, 1)];
    line_tool::place_size(world, &picks, "Vertical");
}

#[given("placement opens Edit Dimension d65 with 33.7390751 mm selected")]
fn placement_opens_d65(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d65", "33.7390751 mm");
}

#[when("slash replaces the selected value")]
fn type_slash(world: &mut BddWorld) {
    round_tool::type_keys(world, "/");
}

#[then("the incomplete expression is displayed red")]
fn incomplete_slash_red(world: &mut BddWorld) {
    expect::red_text(world, "Value");
}

#[when("Return is performed")]
fn perform_return(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the expression cannot be evaluated warning opens with OK")]
fn eval_warning_with_ok(world: &mut BddWorld) {
    expect::text_shown(world, &["The expression cannot be evaluated", "OK"]);
}

#[then("the editor returns with the slash selected")]
fn editor_returns_slash_selected(world: &mut BddWorld) {
    expect::text_absent(world, &["The expression cannot be evaluated"]);
    expect::field_value(world, "Value", "/");
}

#[then("the annotation remains 33.739 and the visible line position is retained")]
fn annotation_33_739_retained(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["33.739"]);
    annotation::shape_unmoved(world);
}

#[when("the subsequent Escape and Undo are performed")]
fn subsequent_escape_and_undo(world: &mut BddWorld) {
    round_tool::leave(world);
    ops::undo(world);
}

#[then("the annotation disappears and Ready is displayed")]
fn annotation_disappears_ready(world: &mut BddWorld) {
    annotation::absent(world, "33.739");
    let state = world
        .client()
        .expect("wire client")
        .interaction()
        .state()
        .expect("interaction.state");
    assert!(
        state.active_command.is_empty() && state.active_tool.is_empty(),
        "expected no active command after undo, got {state:?}"
    );
}

#[then("the 33.739 annotation returns")]
fn annotation_33_739_returns(world: &mut BddWorld) {
    annotation::shown(world, &["33.739"]);
}

#[given("the retained 33.739 annotation")]
fn retained_33_739(world: &mut BddWorld) {
    annotation::shown(world, &["33.739"]);
}

#[when("its right-click marking menu opens and Delete is clicked")]
fn right_click_annotation_delete(world: &mut BddWorld) {
    annotation::choose_in_menu(world, "33.739", "Delete");
}

#[then("the annotation disappears while the visible line remains")]
fn annotation_disappears_line_remains(world: &mut BddWorld) {
    round_tool::text_gone(world, "33.739", "line");
}

#[then("the annotation disappears again")]
fn annotation_disappears_again(world: &mut BddWorld) {
    annotation::absent(world, "33.739");
}
