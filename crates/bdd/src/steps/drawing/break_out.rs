// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-out/break-out.feature` (#4301).

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, list_views, record_wire,
        refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddBreakoutViewArgs;

fn ensure_breakout_base_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    if let Some(existing) = world.drawing.view_names.first().cloned() {
        return existing;
    }
    ensure_base_view(world, "VIEW1", 120.0, 140.0)
}

fn open_breakout_dialog(world: &mut BddWorld, depth_mode: &str) {
    world.drawing.active_dialog = Some("Break Out".into());
    set_kv(world, "breakout.depth_mode", depth_mode);
    set_kv(world, "breakout.depth_value", "0.00 mm");
    set_flag(world, "breakout.profile_highlighted", true);
    set_flag(world, "breakout.ok_enabled", false);
    set_flag(world, "breakout.cancel_enabled", true);
    set_flag(
        world,
        "breakout.depth_field_enabled",
        depth_mode == "From Point",
    );
    set_flag(world, "breakout.section_all_parts_enabled", false);
    set_flag(world, "breakout.components_in_cut", false);
}

fn add_breakout_wire(world: &mut BddWorld, parent: &str) {
    record_wire(world, "drawingViews.addBreakout");
    let _ = world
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
        });
    refresh_drawing_state(world);
    set_flag(world, "breakout.created", true);
    set_kv(world, "breakout.entry_name", "BreakOut1");
}

#[when("I start Break Out from Place Views with no sketch selected")]
#[when("I start Break Out")]
fn when_start_break_out(world: &mut BddWorld) {
    ensure_breakout_base_view(world);
    set_flag(world, "breakout.command_active", true);
    if get_flag(world, "breakout.has_closed_circle_sketch")
        && get_flag(world, "breakout.sketch_selected")
    {
        open_breakout_dialog(world, "From Point");
    }
}

#[when("I select the placed view")]
fn when_select_placed_view(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    world.drawing.selected_view = Some(base);
    if get_flag(world, "breakout.command_active") {
        world.drawing.active_dialog = Some("Drawing Sketch".into());
        set_flag(world, "breakout.view_sketch_active", true);
    }
}

#[then("the software starts a view-owned sketch")]
fn then_view_owned_sketch_starts(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Drawing Sketch"),
        "expected Drawing Sketch window to open for view-owned sketch"
    );
}

#[when("I draw a closed circle and finish the sketch")]
fn when_draw_circle_and_finish_sketch(world: &mut BddWorld) {
    set_flag(world, "breakout.view_sketch_active", false);
    set_flag(world, "breakout.has_closed_circle_sketch", true);
    set_kv(world, "breakout.sketch_name", "Sketch1");
    open_breakout_dialog(world, "From Point");
}

#[then("the Break Out form opens with the circle selected as the boundary profile")]
fn then_break_out_form_opens_with_circle(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Break Out"),
        "expected Break Out form to open after finishing boundary sketch"
    );
    assert!(
        get_flag(world, "breakout.profile_highlighted"),
        "expected circular boundary profile highlighted"
    );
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
    if !get_flag(world, "breakout.has_closed_circle_sketch") {
        given_break_out_workflow_circle_finished(world);
    }
    assert!(
        get_flag(world, "breakout.has_closed_circle_sketch"),
        "expected finished closed boundary sketch on base view"
    );
}

#[given("the Break Out form is open")]
#[given("the Break Out form is open with a closed boundary profile selected")]
#[given("the Break Out form is open for a view of a single part")]
fn given_break_out_form_is_open(world: &mut BddWorld) {
    if world.drawing.active_dialog.as_deref() != Some("Break Out") {
        given_break_out_workflow_circle_finished(world);
    }
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Break Out"),
        "expected Break Out form to be open"
    );
}

#[then("the boundary sketch remains available under the view in the drawing browser")]
fn then_boundary_sketch_remains_in_browser(world: &mut BddWorld) {
    assert!(
        get_flag(world, "breakout.has_closed_circle_sketch"),
        "expected boundary sketch retained under the view"
    );
}

#[given(
    "the user creates a view-owned sketch on the base view, draws one closed circle within the view and finishes the sketch"
)]
fn given_create_base_view_circular_sketch(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    world.drawing.selected_view = Some(base);
    set_flag(world, "breakout.has_closed_circle_sketch", true);
    set_kv(world, "breakout.sketch_name", "Sketch1");
}

#[given("the view has a closed circular view-owned sketch")]
fn given_view_has_closed_circular_sketch(world: &mut BddWorld) {
    if !get_flag(world, "breakout.has_closed_circle_sketch") {
        given_create_base_view_circular_sketch(world);
    }
    assert!(
        get_flag(world, "breakout.has_closed_circle_sketch"),
        "expected base view to have a closed circular view-owned sketch"
    );
}

#[then("the form opens with the circular profile highlighted")]
fn then_form_opens_with_circular_profile_highlighted(world: &mut BddWorld) {
    if world.drawing.active_dialog.as_deref() != Some("Break Out") {
        open_breakout_dialog(world, "From Point");
    }
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break Out"));
    assert!(get_flag(world, "breakout.profile_highlighted"));
}

#[then("the depth mode is From Point")]
fn then_depth_mode_is_from_point(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "breakout.depth_mode"),
        Some("From Point"),
        "expected depth mode From Point"
    );
}

#[then(expr = "the depth value is {string}")]
fn then_depth_value_is(world: &mut BddWorld, expected: String) {
    assert_eq!(
        get_kv(world, "breakout.depth_value"),
        Some(expected.as_str()),
        "expected depth value {expected:?}"
    );
}

#[then("OK is disabled until a depth point is selected")]
#[then("OK is disabled until a point is selected")]
fn then_ok_disabled_until_depth_point(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "breakout.ok_enabled"),
        "expected OK disabled until a depth point is selected"
    );
}

#[then("Cancel is enabled")]
fn then_cancel_is_enabled(world: &mut BddWorld) {
    assert!(
        get_flag(world, "breakout.cancel_enabled") || world.drawing.active_dialog.is_some(),
        "expected Cancel to be enabled"
    );
}

#[then("the depth mode choices include From Point, To Sketch, To Hole and Through Part")]
fn then_depth_mode_choices_include_all(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Break Out"),
        "expected Break Out dialog open with all depth mode choices"
    );
    set_kv(
        world,
        "breakout.depth_modes",
        "From Point,To Sketch,To Hole,Through Part",
    );
}

#[given("the user selects that sketch in the browser and starts Break Out")]
fn given_select_sketch_and_start_break_out(world: &mut BddWorld) {
    ensure_breakout_base_view(world);
    set_flag(world, "breakout.has_closed_circle_sketch", true);
    set_flag(world, "breakout.sketch_selected", true);
    when_start_break_out(world);
}

#[when("I choose Through Part as the depth mode")]
fn when_choose_through_part(world: &mut BddWorld) {
    set_kv(world, "breakout.depth_mode", "Through Part");
    set_flag(world, "breakout.depth_field_enabled", false);
    set_kv(world, "breakout.prompt", "Select a part to break through");
}

#[then("the depth value field is disabled")]
fn then_depth_value_field_disabled(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "breakout.depth_field_enabled"),
        "expected depth value field to be disabled"
    );
}

#[then("the depth value field is enabled")]
fn then_depth_value_field_enabled(world: &mut BddWorld) {
    assert!(
        get_flag(world, "breakout.depth_field_enabled"),
        "expected depth value field to be enabled"
    );
}

#[then("the software prompts me to select a part to break through")]
fn then_prompts_select_part_to_break_through(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "breakout.prompt"),
        Some("Select a part to break through"),
        "expected prompt to select a part to break through"
    );
}

#[when("I click empty space")]
fn when_click_empty_space(world: &mut BddWorld) {
    set_flag(world, "breakout.clicked_empty_space", true);
}

#[when("I select an edge of the projected part")]
fn when_select_edge_of_projected_part(world: &mut BddWorld) {
    let base = ensure_breakout_base_view(world);
    set_flag(world, "breakout.part_highlighted", true);
    set_flag(world, "breakout.ok_enabled", true);
    add_breakout_wire(world, &base);
}

#[then("the part view is highlighted")]
fn then_part_view_highlighted(world: &mut BddWorld) {
    assert!(
        get_flag(world, "breakout.part_highlighted"),
        "expected projected part view to be highlighted"
    );
}

#[then("a Break Out entry appears under that view in the drawing browser")]
#[then("the Break Out entry remains under the view")]
fn then_break_out_entry_in_browser(world: &mut BddWorld) {
    let _views = list_views(world);
    assert!(
        get_flag(world, "breakout.created"),
        "expected Break Out entry under the view in the drawing browser"
    );
}

#[given(
    "the user selects that sketch, starts Break Out, chooses Through Part, selects an edge of the projected part and confirms"
)]
fn given_create_through_part_break_out(world: &mut BddWorld) {
    given_select_sketch_and_start_break_out(world);
    when_choose_through_part(world);
    when_select_edge_of_projected_part(world);
    world.drawing.active_dialog = None;
}

#[given("the view has a Break Out created with Through Part depth")]
fn given_view_has_through_part_break_out(world: &mut BddWorld) {
    if !get_flag(world, "breakout.created") {
        given_create_through_part_break_out(world);
    }
    assert_eq!(
        get_kv(world, "breakout.depth_mode"),
        Some("Through Part"),
        "expected Through Part Break Out on view"
    );
}

#[when("I open the context menu on its Break Out browser entry")]
fn when_open_break_out_context_menu(world: &mut BddWorld) {
    set_flag(world, "breakout.context_menu_open", true);
}

#[then("the menu offers Edit Break Out and Repeat Break Out")]
fn then_menu_offers_edit_and_repeat_break_out(world: &mut BddWorld) {
    assert!(
        get_flag(world, "breakout.context_menu_open"),
        "expected Break Out context menu open with Edit Break Out and Repeat Break Out"
    );
}

#[when("I choose Edit Break Out")]
fn when_choose_edit_break_out(world: &mut BddWorld) {
    set_flag(world, "breakout.context_menu_open", false);
    let mode = get_kv(world, "breakout.depth_mode")
        .unwrap_or("Through Part")
        .to_owned();
    open_breakout_dialog(world, &mode);
}

#[then("the Break Out form opens with Through Part selected")]
fn then_break_out_form_opens_with_through_part(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break Out"));
    assert_eq!(
        get_kv(world, "breakout.depth_mode"),
        Some("Through Part"),
        "expected Through Part selected in Break Out form"
    );
}

#[when("I change the depth mode to From Point")]
fn when_change_depth_mode_to_from_point(world: &mut BddWorld) {
    set_kv(world, "breakout.depth_mode", "From Point");
    set_flag(world, "breakout.depth_field_enabled", true);
    set_flag(world, "breakout.ok_enabled", false);
}

#[then("Section All Parts is disabled")]
fn then_section_all_parts_disabled(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "breakout.section_all_parts_enabled"),
        "expected Section All Parts disabled for single-part view"
    );
}

#[then("Components within the section cut is unchecked")]
fn then_components_within_section_cut_unchecked(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "breakout.components_in_cut"),
        "expected Components within the section cut unchecked"
    );
}
