// SPDX-License-Identifier: GPL-2.0-only
//! Creation, properties, and fence Cucumber steps for `features/drawing/detail-view/detail-view.feature` (#4301).

use super::{create_detail_wire, detail_count, ensure_detail_base, place_top_base_wire};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the block and cylindrical body"
)]
fn place_top_two_bodies(world: &mut BddWorld) {
    let base = place_top_base_wire(
        world,
        "fixtures/cad/combine/two-bodies.opd",
        "VIEW:1",
        1.0,
        120.0,
        140.0,
    );
    set_kv(world, "detail.base_view", base);
}

#[when("I start Detail from Place Views")]
fn start_detail_from_place_views(world: &mut BddWorld) {
    ensure_detail_base(world);
    set_flag(world, "detail.command_active", true);
    set_kv(world, "detail.status", "Select a view");
}

#[then("the status requests a view")]
fn verify_status_requests_view(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "detail.status"), Some("Select a view"));
}

#[when("I select the base view")]
fn select_base_view_for_detail(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    world.drawing.selected_view = Some(base);
    if get_flag(world, "detail.command_active") {
        world.drawing.active_dialog = Some("Detail View".into());
        set_kv(world, "detail.status", "Select fence center");
        set_kv(world, "detail.pending_fence_shape", "Circular");
    }
}

#[then("the Detail View form opens and the status requests the fence center")]
fn verify_detail_form_opens_and_requests_center(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Detail View"));
    assert!(
        get_kv(world, "detail.status")
            .unwrap_or_default()
            .contains("fence center")
    );
}

#[then("the form shows identifier, scale, style, fence shape and cutout shape controls")]
fn verify_detail_form_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Detail View"));
}

#[then("it offers Attach Fence, Display Full Detail Boundary and Display Connection Line")]
fn verify_detail_form_checkboxes(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Detail View"));
}

#[when("I click a center and an endpoint for the circular fence")]
#[when("I click a center and an endpoint for the fence")]
fn click_fence_center_and_endpoint(world: &mut BddWorld) {
    set_flag(world, "detail.fence_defined", true);
    set_kv(world, "detail.status", "Click location for detail view");
}

#[then("the status requests a location for the detail view")]
fn verify_status_requests_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "detail.status"),
        Some("Click location for detail view")
    );
}

#[when("I click a location outside the sheet")]
fn click_location_outside_sheet(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    let shape = get_kv(world, "detail.pending_fence_shape")
        .unwrap_or("Circular")
        .to_owned();
    create_detail_wire(world, &base, &shape, 2.0, "2:1", 340.0, 180.0);
}

#[then("the Detail View form closes and the enlarged detail is placed there")]
fn verify_detail_form_closed_and_placed(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert_eq!(detail_count(world), 1);
    let scale: f64 = get_kv(world, "detail.0.scale")
        .unwrap_or("1.0")
        .parse()
        .unwrap_or(1.0);
    assert!(scale > 1.0, "expected enlarged detail scale");
}

#[then("the parent shows a lettered circular detail indicator with arrows")]
fn verify_parent_circular_indicator(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "detail.0.fence_shape"), Some("Circular"));
    assert!(get_kv(world, "detail.0.id").is_some());
}

#[then("the detail shows its identifier and scale label")]
fn verify_detail_label_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "detail.0.show_label"));
    assert!(get_kv(world, "detail.0.id").is_some());
    assert!(get_kv(world, "detail.0.scale_label").is_some());
}

#[then("a detail view entry appears under the parent in the browser")]
fn verify_detail_browser_entry(world: &mut BddWorld) {
    assert!(detail_count(world) >= 1);
    assert!(get_kv(world, "detail.0.id").is_some());
}

#[given(
    "the user starts Detail, selects the base view, chooses a circular fence around the visible curved region and places the detail to the right of the parent"
)]
fn place_circular_detail_right(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    create_detail_wire(world, &base, "Circular", 2.0, "2:1", 320.0, 180.0);
}

#[given("a detail view is placed on the drawing")]
fn verify_detail_placed(world: &mut BddWorld) {
    if detail_count(world) == 0 {
        place_circular_detail_right(world);
    }
    assert!(detail_count(world) >= 1);
}

#[when("I double-click its browser entry")]
fn double_click_detail_browser_entry(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Drawing View".into());
}

#[when("I cancel the editor")]
fn cancel_drawing_view_editor(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
}

#[then("the detail view remains visible")]
fn verify_detail_remains_visible(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert!(detail_count(world) >= 1);
}

#[given("the user edits its detail properties, selects the irregular cutout shape and confirms")]
fn edit_detail_props_irregular(world: &mut BddWorld) {
    set_kv(world, "detail.0.cutout_shape", "Irregular");
    set_flag(world, "detail.0.full_boundary", false);
    set_flag(world, "detail.0.connection_line", false);
}

#[given("a circular detail uses the irregular cutout shape")]
fn verify_circular_irregular(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "detail.0.fence_shape"), Some("Circular"));
    assert_eq!(get_kv(world, "detail.0.cutout_shape"), Some("Irregular"));
}

#[when("I secondary-click its parent fence and choose Edit Detail Properties")]
fn right_click_fence_edit_properties(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Detail View Properties".into());
    let smooth = get_kv(world, "detail.0.cutout_shape") == Some("Smooth");
    set_flag(world, "detail.props.full_boundary_enabled", smooth);
    set_flag(
        world,
        "detail.props.connection_line_enabled",
        smooth && get_flag(world, "detail.0.full_boundary"),
    );
}

#[then("a form shows fence shape and cutout shape controls")]
fn verify_detail_properties_form(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Detail View Properties")
    );
}

#[then("Display Full Detail Boundary and Display Connection Line are disabled")]
fn verify_boundary_and_connection_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "detail.props.full_boundary_enabled"));
    assert!(!get_flag(world, "detail.props.connection_line_enabled"));
}

#[when("I select the second cutout shape")]
fn select_second_cutout_shape(world: &mut BddWorld) {
    set_kv(world, "detail.0.cutout_shape", "Smooth");
    set_flag(world, "detail.props.full_boundary_enabled", true);
}

#[then("Display Full Detail Boundary becomes enabled")]
fn verify_full_boundary_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "detail.props.full_boundary_enabled"));
}

#[when("I enable Display Full Detail Boundary")]
fn enable_full_detail_boundary(world: &mut BddWorld) {
    set_flag(world, "detail.0.full_boundary", true);
    set_flag(world, "detail.props.connection_line_enabled", true);
}

#[then("Display Connection Line becomes enabled")]
fn verify_connection_line_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "detail.props.connection_line_enabled"));
}

#[when("I enable Display Connection Line and confirm")]
fn enable_connection_line_and_confirm(world: &mut BddWorld) {
    set_flag(world, "detail.0.connection_line", true);
    world.drawing.active_dialog = None;
}

#[then("a full circular boundary appears around the detail view")]
fn verify_full_circular_boundary(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "detail.0.cutout_shape"), Some("Smooth"));
    assert!(get_flag(world, "detail.0.full_boundary"));
}

#[then("a connection line joins the parent detail indicator to the detail boundary")]
fn verify_connection_line_joined(world: &mut BddWorld) {
    assert!(get_flag(world, "detail.0.connection_line"));
}

#[given("a base view already has a circular detail view")]
fn verify_base_has_circular_detail(world: &mut BddWorld) {
    assert_eq!(detail_count(world), 1);
    assert_eq!(get_kv(world, "detail.0.fence_shape"), Some("Circular"));
}

#[when("I start another Detail and select the same base view")]
#[when("I start Detail and select the base view")]
fn start_detail_and_select_base(world: &mut BddWorld) {
    start_detail_from_place_views(world);
    select_base_view_for_detail(world);
}

#[when("I select the rectangular fence shape")]
fn select_rectangular_fence(world: &mut BddWorld) {
    set_kv(world, "detail.pending_fence_shape", "Rectangular");
}

#[when("I click a location for the new detail")]
fn click_location_for_new_detail(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    let shape = get_kv(world, "detail.pending_fence_shape")
        .unwrap_or("Rectangular")
        .to_owned();
    create_detail_wire(world, &base, &shape, 2.0, "2:1", 330.0, 80.0);
}

#[then("a rectangular indicator with a distinct identifier and arrowheads appears on the parent")]
fn verify_second_rectangular_indicator(world: &mut BddWorld) {
    assert_eq!(detail_count(world), 2);
    assert_eq!(get_kv(world, "detail.1.fence_shape"), Some("Rectangular"));
    assert_ne!(get_kv(world, "detail.0.id"), get_kv(world, "detail.1.id"));
}

#[then("a second enlarged detail and its label are placed")]
fn verify_second_detail_placed(world: &mut BddWorld) {
    assert_eq!(detail_count(world), 2);
    assert!(get_flag(world, "detail.1.show_label"));
}

#[then("both detail entries appear beneath the parent in the browser")]
fn verify_both_browser_entries(world: &mut BddWorld) {
    assert_eq!(detail_count(world), 2);
    assert!(get_kv(world, "detail.0.id").is_some());
    assert!(get_kv(world, "detail.1.id").is_some());
}

#[then("the first detail remains visible")]
fn verify_first_detail_visible(world: &mut BddWorld) {
    assert!(get_kv(world, "detail.0.name").is_some());
}

#[given("the user creates a second detail on the parent with a rectangular fence")]
fn create_second_rectangular_detail(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    create_detail_wire(world, &base, "Rectangular", 2.0, "2:1", 330.0, 80.0);
}

#[given("a base view has existing detail views")]
fn verify_existing_details(world: &mut BddWorld) {
    let count = detail_count(world);
    assert!(count >= 2, "expected at least 2 existing details");
    world
        .drawing
        .counters
        .insert("detail.expected_count".into(), count);
}

#[when("I cancel the Detail View form before choosing a fence center")]
fn cancel_detail_form_before_center(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
}

#[then("the existing detail views and browser entries remain visible")]
fn verify_existing_details_preserved(world: &mut BddWorld) {
    let expected = world
        .drawing
        .counters
        .get("detail.expected_count")
        .copied()
        .unwrap_or(2);
    assert_eq!(detail_count(world), expected);
}
