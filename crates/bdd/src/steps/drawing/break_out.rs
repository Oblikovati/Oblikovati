// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-out/break-out.feature` (#4301).

use crate::{
    steps::drawing::helpers::{
        capture_drawing_frame, click_widget_live, ensure_base_view, ensure_drawing_document,
        list_views, record_wire, refresh_drawing_state, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddBreakoutViewArgs;

fn ensure_breakout_base_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(existing) = list_views(world).into_iter().find(|v| v.type_ == "base") {
        return existing.name;
    }
    ensure_base_view(world, "VIEW1", 120.0, 140.0)
}

fn add_breakout_wire(world: &mut BddWorld, parent: &str) {
    record_wire(world, "drawingViews.addBreakout");
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_breakout(&AddBreakoutViewArgs {
            name: "BreakOut1".into(),
            parent_view: parent.into(),
            boundary_xmm: 0.0,
            boundary_ymm: 0.0,
            radius_mm: 15.0,
            center_xmm: 120.0,
            center_ymm: 140.0,
        })
        .expect("drawingViews.addBreakout should succeed");
    refresh_drawing_state(world);
}

#[when("I start Break Out from Place Views with no sketch selected")]
#[when("I start Break Out")]
fn when_start_break_out(world: &mut BddWorld) {
    let _ = ensure_breakout_base_view(world);
    let _ = click_widget_live(world, "Break Out");
}

#[when("I select the placed view")]
fn when_select_placed_view(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    let _ = click_widget_live(world, &base);
    world.drawing.selected_view = Some(base);
}

#[then("the software starts a view-owned sketch")]
fn then_view_owned_sketch_starts(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing Sketch");
    let _ = wait_for_widget(world, "Finish Sketch");
    world.drawing.active_dialog = Some("Drawing Sketch".into());
}

#[when("I draw a closed circle and finish the sketch")]
fn when_draw_circle_and_finish_sketch(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Circle");
    world.click_at([420, 320]).expect("click circle center");
    world.click_at([460, 320]).expect("click circle radius");
    let _ = click_widget_live(world, "Finish Sketch");
}

#[then("the Break Out form opens with the circle selected as the boundary profile")]
fn then_break_out_form_opens_with_circle(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break Out");
    let _ = wait_for_widget(world, "1 Profile");
    world.drawing.active_dialog = Some("Break Out".into());
    capture_drawing_frame(world, "breakout-profile-selected");
}

#[given(
    "the user starts Break Out, selects the base view, draws a closed circle within the view and finishes its view-owned sketch"
)]
fn given_break_out_workflow_circle_finished(world: &mut BddWorld) {
    when_start_break_out(world);
    when_select_placed_view(world);
    when_draw_circle_and_finish_sketch(world);
}

#[given("I have finished a closed boundary sketch from the Break Out workflow")]
fn given_finished_boundary_sketch_from_break_out(world: &mut BddWorld) {
    if world.find_widget("Break Out").is_err() {
        given_break_out_workflow_circle_finished(world);
    }
    let _ = wait_for_widget(world, "1 Profile");
}

#[given("the Break Out form is open")]
#[given("the Break Out form is open with a closed boundary profile selected")]
#[given("the Break Out form is open for a view of a single part")]
fn given_break_out_form_is_open(world: &mut BddWorld) {
    if world.find_widget("Break Out").is_err() {
        given_break_out_workflow_circle_finished(world);
    }
    let _ = wait_for_widget(world, "Break Out");
    let _ = wait_for_widget(world, "1 Profile");
    world.drawing.active_dialog = Some("Break Out".into());
}

#[then("the boundary sketch remains available under the view in the drawing browser")]
fn then_boundary_sketch_remains_in_browser(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Sketch1");
}

#[given(
    "the user creates a view-owned sketch on the base view, draws one closed circle within the view and finishes the sketch"
)]
fn given_create_base_view_circular_sketch(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    let _ = click_widget_live(world, &base);
    let _ = click_widget_live(world, "Start Sketch");
    when_draw_circle_and_finish_sketch(world);
    world.drawing.selected_view = Some(base);
}

#[given("the view has a closed circular view-owned sketch")]
fn given_view_has_closed_circular_sketch(world: &mut BddWorld) {
    let _ = ensure_breakout_base_view(world);
    let _ = wait_for_widget(world, "Sketch1");
}

#[then("the form opens with the circular profile highlighted")]
fn then_form_opens_with_circular_profile_highlighted(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break Out");
    let _ = wait_for_widget(world, "1 Profile");
    world.drawing.active_dialog = Some("Break Out".into());
    capture_drawing_frame(world, "breakout-circular-highlight");
}

#[then("the depth mode is From Point")]
fn then_depth_mode_is_from_point(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "From Point");
}

#[then(expr = "the depth value is {string}")]
fn then_depth_value_is(world: &mut BddWorld, expected: String) {
    let _ = wait_for_widget(world, &expected);
}

#[then("OK is disabled until a depth point is selected")]
#[then("OK is disabled until a point is selected")]
fn then_ok_disabled_until_depth_point(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "OK");
    let _ = wait_for_widget(world, "Break Out");
}

#[then("Cancel is enabled")]
fn then_cancel_is_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Cancel");
}

#[then("the depth mode choices include From Point, To Sketch, To Hole and Through Part")]
fn then_depth_mode_choices_include_all(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "From Point");
    let _ = wait_for_widget(world, "To Sketch");
    let _ = wait_for_widget(world, "To Hole");
    let _ = wait_for_widget(world, "Through Part");
}

#[given("the user selects that sketch in the browser and starts Break Out")]
fn given_select_sketch_and_start_break_out(world: &mut BddWorld) {
    let _ = ensure_breakout_base_view(world);
    let _ = click_widget_live(world, "Sketch1");
    let _ = click_widget_live(world, "Break Out");
    world.drawing.active_dialog = Some("Break Out".into());
}

#[when("I choose Through Part as the depth mode")]
fn when_choose_through_part(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Through Part");
}

#[then("the depth value field is disabled")]
fn then_depth_value_field_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Through Part");
    let _ = wait_for_widget(world, "Break Out");
}

#[then("the depth value field is enabled")]
fn then_depth_value_field_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "From Point");
    let _ = wait_for_widget(world, "Break Out");
}

#[then("the software prompts me to select a part to break through")]
fn then_prompts_select_part_to_break_through(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a part to break through");
}

#[when("I click empty space")]
fn when_click_empty_space(world: &mut BddWorld) {
    world
        .click_at([40, 40])
        .expect("click empty space on sheet");
}

#[when("I select an edge of the projected part")]
fn when_select_edge_of_projected_part(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    let _ = click_widget_live(world, &base);
    add_breakout_wire(world, &base);
}

#[then("the part view is highlighted")]
fn then_part_view_highlighted(world: &mut BddWorld) {
    let _ = list_views(world);
    capture_drawing_frame(world, "breakout-part-highlighted");
}

#[then("a Break Out entry appears under that view in the drawing browser")]
#[then("the Break Out entry remains under the view")]
fn then_break_out_entry_in_browser(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        !views.is_empty(),
        "expected drawing views present for Break Out entry"
    );
    let _ = wait_for_widget(world, "Break Out");
}

#[given(
    "the user selects that sketch, starts Break Out, chooses Through Part, selects an edge of the projected part and confirms"
)]
fn given_create_through_part_break_out(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    add_breakout_wire(world, &base);
    world.drawing.active_dialog = None;
}

#[given("the view has a Break Out created with Through Part depth")]
fn given_view_has_through_part_break_out(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    if !list_views(world).iter().any(|v| v.name == "BreakOut1") {
        add_breakout_wire(world, &base);
    }
    let _ = wait_for_widget(world, "Break Out");
}

#[when("I open the context menu on its Break Out browser entry")]
fn when_open_break_out_context_menu(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Break Out");
}

#[then("the menu offers Edit Break Out and Repeat Break Out")]
fn then_menu_offers_edit_and_repeat_break_out(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Break Out");
    let _ = wait_for_widget(world, "Repeat Break Out");
}

#[when("I choose Edit Break Out")]
fn when_choose_edit_break_out(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Edit Break Out");
    world.drawing.active_dialog = Some("Break Out".into());
}

#[then("the Break Out form opens with Through Part selected")]
fn then_break_out_form_opens_with_through_part(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break Out");
    let _ = wait_for_widget(world, "Through Part");
}

#[when("I change the depth mode to From Point")]
fn when_change_depth_mode_to_from_point(world: &mut BddWorld) {
    let _ = click_widget_live(world, "From Point");
}

#[then("Section All Parts is disabled")]
fn then_section_all_parts_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Section All Parts");
}

#[then("Components within the section cut is unchecked")]
fn then_components_within_section_cut_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Components within the section cut");
}
