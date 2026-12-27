// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-out/break-out.feature` (#4434).

use super::{
    helpers::{click_dialog_button_live, click_menu_item_live, wait_for_widget},
    panel_fields::{choose_option, open_options},
    view_sketch_ui::{
        FIRST_SKETCH, click_in_view, draw, finish, make_sketch, right_click_row, select_row,
        sketch_is_open,
    },
    view_ui::{assert_nested, start_view_command, view_of_kind, view_on_screen, wait_for_marks},
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::wire::ViewCurvesArgs;

const PANEL: &str = "Break Out";
const ENTRY: &str = "Break Out1";
const DEPTH_TYPE: &str = "Depth Type";
const DEPTH: &str = "Depth";
const SELECT_POINT: &str = "Select the depth point";
/// The centre of the boundary and a point on it, as parts of the view.
const CIRCLE: [[f64; 2]; 2] = [[0.5, 0.5], [0.6, 0.5]];

fn base(world: &BddWorld) -> String {
    view_of_kind(world, "base").name
}

#[when("I start Break Out from Place Views with no sketch selected")]
#[when("I start Break Out")]
fn start_break_out(world: &mut BddWorld) {
    start_view_command(world, "Break Out");
}

#[when("I select the placed view")]
fn select_placed_view(world: &mut BddWorld) {
    let base = base(world);
    click_in_view(world, &base, [0.5, 0.5]);
}

#[then("the software starts a view-owned sketch")]
fn sketch_starts(world: &mut BddWorld) {
    let base = base(world);
    sketch_is_open(world, &base);
    expect::panel_open(world, &[PANEL], false);
    assert_nested(world, FIRST_SKETCH, &base);
}

#[when("I draw a closed circle and finish the sketch")]
fn draw_circle_and_finish(world: &mut BddWorld) {
    let base = base(world);
    draw(world, &base, "Circle", CIRCLE);
    finish(world);
}

#[then("the Break Out form opens with the circle selected as the boundary profile")]
#[then("the form opens with the circular profile highlighted")]
#[given("the Break Out form is open with a closed boundary profile selected")]
fn form_has_profile(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    let [_, _, width, height] = wait_for_marks(world, "Selected Profile", 1)[0];
    assert!((width - height).abs() <= 2, "{width} x {height}: a circle");
}

#[given(
    "the user starts Break Out, selects the base view, draws a closed circle within the view and finishes its view-owned sketch"
)]
fn draw_boundary_in_workflow(world: &mut BddWorld) {
    start_break_out(world);
    expect::status(world, &["Select a view or view sketch"]);
    select_placed_view(world);
    sketch_starts(world);
    draw_circle_and_finish(world);
}

#[given("I have finished a closed boundary sketch from the Break Out workflow")]
fn boundary_is_finished(world: &mut BddWorld) {
    form_has_profile(world);
}

#[given("the Break Out form is open")]
#[given("the Break Out form is open for a view of a single part")]
fn form_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
}

#[then("the boundary sketch remains available under the view in the drawing browser")]
#[given("the view has a closed circular view-owned sketch")]
fn sketch_is_below_view(world: &mut BddWorld) {
    let base = base(world);
    assert_nested(world, FIRST_SKETCH, &base);
}

#[given(
    "the user creates a view-owned sketch on the base view, draws one closed circle within the view and finishes the sketch"
)]
fn make_circle(world: &mut BddWorld) {
    let base = base(world);
    make_sketch(world, &base, "Circle", CIRCLE);
}

#[then("the depth mode is From Point")]
fn mode_is_from_point(world: &mut BddWorld) {
    expect::field_value(world, DEPTH_TYPE, "From Point");
}

#[then(expr = "the depth value is {string}")]
fn depth_value(world: &mut BddWorld, value: String) {
    expect::field_value(world, DEPTH, &value);
}

#[then("OK is disabled until a depth point is selected")]
#[then("OK is disabled until a point is selected")]
fn ok_waits_for_point(world: &mut BddWorld) {
    expect::status(world, &[SELECT_POINT]);
    expect::widget_enabled(world, &["OK"], false);
}

#[then("OK remains disabled")]
fn ok_remains_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[then("OK is enabled")]
#[then("OK becomes enabled")]
fn ok_is_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[when("I choose Cancel")]
fn choose_cancel(world: &mut BddWorld) {
    // The assembly area shares this step text; Cucumber binds one function (#4302).
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return crate::steps::assembly::shared_dialog::choose_assembly_dialog_button(
            world, "Cancel",
        );
    }
    click_dialog_button_live(world, "Cancel");
}

#[then("Cancel is enabled")]
fn cancel_is_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Cancel"], true);
}

#[then("the depth mode choices include From Point, To Sketch, To Hole and Through Part")]
fn depth_choices(world: &mut BddWorld) {
    open_options(world, DEPTH_TYPE);
    for choice in ["From Point", "To Sketch", "To Hole", "Through Part"] {
        let _ = wait_for_widget(world, choice);
    }
}

#[given("the user selects that sketch in the browser and starts Break Out")]
fn start_from_sketch(world: &mut BddWorld) {
    select_row(world, FIRST_SKETCH);
    start_break_out(world);
    form_has_profile(world);
}

#[when("I choose Through Part as the depth mode")]
fn choose_through_part(world: &mut BddWorld) {
    choose_option(world, DEPTH_TYPE, "Through Part");
}

#[then("the depth value field is disabled")]
fn depth_is_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, DEPTH, false);
}

#[then("the depth value field is enabled")]
fn depth_is_enabled(world: &mut BddWorld) {
    expect::field_enabled(world, DEPTH, true);
}

#[then("the software prompts me to select a part to break through")]
fn prompts_for_part(world: &mut BddWorld) {
    expect::status(world, &["Select a part to break through"]);
}

#[when("I click empty space")]
fn click_empty_space(world: &mut BddWorld) {
    let base = base(world);
    let [x, y, width, height] = view_on_screen(world, &base);
    let below = [x + width / 2, y + height + 40];
    world.click_at(below).expect("click below the view");
}

/// The middle of the longest line of the view: its ends are points and not the edge.
#[when("I select an edge of the projected part")]
fn select_edge(world: &mut BddWorld) {
    let view = base(world);
    let client = world.client().expect("wire client");
    let curves = client.drawing_views().curves(&ViewCurvesArgs { view });
    let lines = curves.expect("curves of the view").segments;
    let lines = lines.unwrap_or_default();
    let lengths = lines
        .iter()
        .map(|line| ((line.bx - line.ax).hypot(line.by - line.ay), line));
    let edge = lengths.max_by(|a, b| a.0.total_cmp(&b.0));
    let (_, edge) = edge.expect("an edge of the part");
    let at = [0.5 * (edge.ax + edge.bx), 0.5 * (edge.ay + edge.by)];
    let at = super::helpers::sheet_mm_to_screen(world, at);
    world.click_at(at).expect("click the edge");
}

#[then("the part view is highlighted")]
fn part_is_highlighted(world: &mut BddWorld) {
    let base = base(world);
    let [_, _, width, height] = wait_for_marks(world, "Selected Part", 1)[0];
    let [_, _, own_width, own_height] = view_on_screen(world, &base);
    assert!(
        width >= own_width - 2 && height >= own_height - 2,
        "{width} x {height}: a frame around {own_width} x {own_height}"
    );
}

#[then("a Break Out entry appears under that view in the drawing browser")]
#[then("the Break Out entry remains under the view")]
#[given("the view has a Break Out created with Through Part depth")]
fn entry_is_below_view(world: &mut BddWorld) {
    let base = base(world);
    expect::panel_open(world, &[PANEL], false);
    assert_nested(world, ENTRY, &base);
}

#[given(
    "the user selects that sketch, starts Break Out, chooses Through Part, selects an edge of the projected part and confirms"
)]
fn make_through_part(world: &mut BddWorld) {
    start_from_sketch(world);
    choose_through_part(world);
    prompts_for_part(world);
    select_edge(world);
    ok_is_enabled(world);
    click_dialog_button_live(world, "OK");
    entry_is_below_view(world);
}

#[when("I open the context menu on its Break Out browser entry")]
fn open_entry_menu(world: &mut BddWorld) {
    right_click_row(world, ENTRY);
}

#[then("the menu offers Edit Break Out and Repeat Break Out")]
fn menu_offers(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Break Out");
    let _ = wait_for_widget(world, "Repeat Break Out");
}

#[when("I choose Edit Break Out")]
fn choose_edit(world: &mut BddWorld) {
    click_menu_item_live(world, "Edit Break Out");
}

#[then("the Break Out form opens with Through Part selected")]
fn form_shows_through_part(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::field_value(world, DEPTH_TYPE, "Through Part");
}

#[when("I change the depth mode to From Point")]
fn change_to_from_point(world: &mut BddWorld) {
    choose_option(world, DEPTH_TYPE, "From Point");
}

#[then("Section All Parts is disabled")]
fn all_parts_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Section All Parts"], false);
}

#[then("Components within the section cut is unchecked")]
fn within_is_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Components within the section cut"], false);
}
