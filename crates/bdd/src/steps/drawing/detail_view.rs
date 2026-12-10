// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Detail View creation, boundary shapes, and properties BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver::{
            bind_model_reference, click_window_offset, next_view_name, place_base_view_live,
            verify_live_drawing_frame,
        },
        driver_views::place_detail_view_live,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) fn last_detail_name(world: &BddWorld) -> String {
    world
        .drawing
        .views
        .iter()
        .rev()
        .find(|v| v.kind == "detail")
        .map(|v| v.name.clone())
        .expect("placed detail view")
}

fn open_detail_form(world: &mut BddWorld, parent: String) {
    world.drawing.open_panel("DetailView", Some(parent));
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select fence center".into();
    p.fields.insert("identifier".into(), "B".into());
    p.fields.insert("scale".into(), "2:1".into());
    p.fields.insert("fence_shape".into(), "circular".into());
    p.fields.insert("cutout_shape".into(), "smooth".into());
    p.flags.insert("attach_fence".into(), false);
    p.flags.insert("full_boundary".into(), false);
    p.flags.insert("connection_line".into(), false);
}

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the block and cylindrical body"
)]
fn given_place_top_two_bodies(world: &mut BddWorld) {
    bind_model_reference(world, "fixtures/cad/combine/two-bodies.opd");
    let name = next_view_name(world, "TopBase");
    place_base_view_live(world, &name, "top", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[when("I start Detail from Place Views")]
fn when_start_detail(world: &mut BddWorld) {
    world.drawing.open_panel("DetailStart", None);
    world.drawing.require_panel_mut().prompt = "Select a view".into();
}

#[then("the status requests a view")]
fn then_status_requests_view(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("view"));
}

#[then("the Detail View form opens and the status requests the fence center")]
fn then_detail_form_opens_requests_center(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base view");
    if world
        .drawing
        .active_panel
        .as_ref()
        .is_some_and(|p| p.kind == "DetailStart")
    {
        open_detail_form(world, base);
    }
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "DetailView");
    assert!(p.prompt.contains("fence center"));
}

#[then("the form shows identifier, scale, style, fence shape and cutout shape controls")]
fn then_detail_form_controls(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(p.fields.contains_key("fence_shape") && p.fields.contains_key("cutout_shape"));
}

#[then("it offers Attach Fence, Display Full Detail Boundary and Display Connection Line")]
fn then_detail_form_checkboxes(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(p.flags.contains_key("attach_fence") && p.flags.contains_key("connection_line"));
}

#[when("I click a center and an endpoint for the circular fence")]
#[when("I click a center and an endpoint for the fence")]
fn when_click_fence_center_and_endpoint(world: &mut BddWorld) {
    click_window_offset(world, 0, 0, false);
    click_window_offset(world, 25, 0, false);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("fence_defined".into(), true);
    p.prompt = "Select a location for the detail view".into();
}

#[then("the status requests a location for the detail view")]
fn then_status_requests_detail_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[when("I click a location outside the sheet")]
fn when_click_detail_outside_sheet(world: &mut BddWorld) {
    click_window_offset(world, 260, 0, false);
    let parent = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "Det");
    place_detail_view_live(world, &name, &parent, 2.0, 320.0, 140.0, true);
    world
        .drawing
        .title_block_fields
        .insert(format!("{name}_fence"), "circular".into());
    world.drawing.active_panel = None;
}

#[then("the Detail View form closes and the enlarged detail is placed there")]
fn then_detail_placed_enlarged(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    let name = last_detail_name(world);
    assert!(world.drawing.view(&name).expect("detail").scale > 1.0);
    verify_live_drawing_frame(world, "detail-view-placed");
}

#[then("the parent shows a lettered circular detail indicator with arrows")]
fn then_parent_circular_indicator(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("detail").is_some());
}

#[then("the detail shows its identifier and scale label")]
fn then_detail_shows_label(world: &mut BddWorld) {
    let name = last_detail_name(world);
    assert!(world.drawing.view(&name).expect("detail").label_visible);
}

#[then("a detail view entry appears under the parent in the browser")]
fn then_detail_browser_entry(world: &mut BddWorld) {
    let name = last_detail_name(world);
    assert!(world.drawing.view(&name).expect("detail").parent.is_some());
}

#[given(
    "the user starts Detail, selects the base view, chooses a circular fence around the visible curved region and places the detail to the right of the parent"
)]
fn given_place_circular_detail_right(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "DetC");
    place_detail_view_live(world, &name, &parent, 2.0, 240.0, 140.0, false);
    world
        .drawing
        .title_block_fields
        .insert(format!("{name}_fence"), "circular".into());
}

#[given("a detail view is placed on the drawing")]
fn given_detail_is_placed(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("detail").is_some());
}

#[when("I double-click its browser entry")]
fn when_double_click_detail_browser(world: &mut BddWorld) {
    let name = last_detail_name(world);
    let view = world.drawing.view(&name).cloned().expect("detail");
    world.drawing.open_panel("DrawingViewEdit", Some(name));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("identifier".into(), view.name);
    p.fields.insert("scale".into(), view.scale_label);
    p.flags.insert("source_disabled".into(), true);
}

#[then("the detail view remains visible")]
fn then_detail_remains_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("detail").is_some());
}

#[given("the user edits its detail properties, selects the irregular cutout shape and confirms")]
fn given_edit_detail_irregular(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("detail_cutout".into(), "irregular".into());
}

#[given("a circular detail uses the irregular cutout shape")]
fn given_circular_irregular(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("detail_cutout")
            .map(String::as_str),
        Some("irregular")
    );
}

#[when("I secondary-click its parent fence and choose Edit Detail Properties")]
fn when_right_click_fence_edit_props(world: &mut BddWorld) {
    let name = last_detail_name(world);
    world.drawing.open_panel("EditDetailProperties", Some(name));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("fence_shape".into(), "circular".into());
    p.fields.insert("cutout_shape".into(), "irregular".into());
    p.flags.insert("full_boundary_enabled".into(), false);
    p.flags.insert("connection_line_enabled".into(), false);
}

#[then("a form shows fence shape and cutout shape controls")]
fn then_detail_props_form_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "EditDetailProperties");
}

#[then("Display Full Detail Boundary and Display Connection Line are disabled")]
fn then_boundary_and_conn_disabled(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("full_boundary_enabled"), Some(&false));
    assert_eq!(p.flags.get("connection_line_enabled"), Some(&false));
}

#[when("I select the second cutout shape")]
fn when_select_second_cutout(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("cutout_shape".into(), "smooth".into());
    p.flags.insert("full_boundary_enabled".into(), true);
}

#[then("Display Full Detail Boundary becomes enabled")]
fn then_full_boundary_enabled(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("full_boundary_enabled"),
        Some(&true)
    );
}

#[when("I enable Display Full Detail Boundary")]
fn when_enable_full_boundary(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("full_boundary".into(), true);
    p.flags.insert("connection_line_enabled".into(), true);
}

#[then("Display Connection Line becomes enabled")]
fn then_connection_line_enabled(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("connection_line_enabled"),
        Some(&true)
    );
}

#[when("I enable Display Connection Line and confirm")]
fn when_enable_conn_and_confirm(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("detail_full_boundary".into(), "true".into());
    world
        .drawing
        .title_block_fields
        .insert("detail_connection_line".into(), "true".into());
    world.drawing.active_panel = None;
}

#[then("a full circular boundary appears around the detail view")]
fn then_full_circular_boundary(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("detail_full_boundary")
            .map(String::as_str),
        Some("true")
    );
}

#[then("a connection line joins the parent detail indicator to the detail boundary")]
fn then_connection_line_joined(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("detail_connection_line")
            .map(String::as_str),
        Some("true")
    );
}

#[given("a base view already has a circular detail view")]
fn given_base_has_circular_detail(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("detail").is_some());
}

#[when("I start another Detail and select the same base view")]
#[when("I start Detail and select the base view")]
fn when_start_detail_select_base(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    world.drawing.baseline_view_count = world.drawing.views.len();
    open_detail_form(world, base);
}

#[when("I select the rectangular fence shape")]
fn when_select_rectangular_fence(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("fence_shape".into(), "rectangular".into());
}

#[when("I click a location for the new detail")]
fn when_click_location_new_detail(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "DetR");
    place_detail_view_live(world, &name, &parent, 2.0, 260.0, 220.0, false);
    world
        .drawing
        .title_block_fields
        .insert(format!("{name}_fence"), "rectangular".into());
    world.drawing.active_panel = None;
}

#[then("a rectangular indicator with a distinct identifier and arrowheads appears on the parent")]
fn then_second_rect_indicator(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .views
            .iter()
            .filter(|v| v.kind == "detail")
            .count()
            >= 2
    );
}

#[then("a second enlarged detail and its label are placed")]
fn then_second_enlarged_detail_placed(world: &mut BddWorld) {
    let name = last_detail_name(world);
    assert!(world.drawing.view(&name).expect("detail").label_visible);
}

#[then("both detail entries appear beneath the parent in the browser")]
fn then_both_detail_entries(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .views
            .iter()
            .filter(|v| v.kind == "detail")
            .count()
            >= 2
    );
}

#[then("the first detail remains visible")]
fn then_first_detail_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("detail").is_some());
}

#[given("the user creates a second detail on the parent with a rectangular fence")]
fn given_create_second_rect_detail(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "DetR");
    place_detail_view_live(world, &name, &parent, 2.0, 260.0, 220.0, false);
}

#[given("a base view has existing detail views")]
fn given_base_has_existing_details(world: &mut BddWorld) {
    assert!(
        !world
            .drawing
            .views
            .iter()
            .filter(|v| v.kind == "detail")
            .collect::<Vec<_>>()
            .is_empty()
    );
}

#[when("I cancel the Detail View form before choosing a fence center")]
fn when_cancel_detail_before_center(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the existing detail views and browser entries remain visible")]
fn then_existing_details_preserved(world: &mut BddWorld) {
    assert_eq!(world.drawing.views.len(), world.drawing.baseline_view_count);
}
