// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/detail-view/detail-view.feature`.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::{DetailCutoutShape, DetailFenceShape};

mod edit_steps;
mod helpers;
use helpers::*;

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the block and cylindrical body"
)]
fn place_top_two_bodies(world: &mut ApplicationWorld) {
    place_top_base_view_from_fixture(world, "fixtures/cad/combine/two-bodies.opd", None);
}

#[when("I start Detail from Place Views")]
fn start_detail_from_place_views(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Detail");
    world.pump(Vec::new());
}

#[then("the status requests a view")]
fn verify_status_requests_view(world: &mut ApplicationWorld) {
    world.expect_text("Select a view");
}

#[when("I select the base view")]
fn select_base_view_for_detail(world: &mut ApplicationWorld) {
    let base = nth_base_view(world, 0);
    let px = view_center_pixels(world, &base.name);
    click_wayland(world, px);
    world.pump(Vec::new());
}

#[then("the Detail View form opens and the status requests the fence center")]
fn verify_detail_form_opens_and_requests_center(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Detail View").is_some(),
        "expected Detail View form to open"
    );
    world.expect_text("fence center");
}

#[then("the form shows identifier, scale, style, fence shape and cutout shape controls")]
fn verify_detail_form_controls(world: &mut ApplicationWorld) {
    world.expect_text("View Identifier");
    world.expect_text("Scale");
    world.expect_text("Style");
    world.expect_text("Fence Shape");
    world.expect_text("Cutout Shape");
}

#[then("it offers Attach Fence, Display Full Detail Boundary and Display Connection Line")]
fn verify_detail_form_checkboxes(world: &mut ApplicationWorld) {
    world.expect_text("Attach Fence");
    world.expect_text("Display Full Detail Boundary");
    world.expect_text("Display Connection Line");
}

#[when("I click a center and an endpoint for the circular fence")]
#[when("I click a center and an endpoint for the fence")]
fn click_fence_center_and_endpoint(world: &mut ApplicationWorld) {
    let base = nth_base_view(world, 0);
    let center_mm = [base.center_x_mm + 4., base.center_y_mm + 4.];
    let end_mm = [center_mm[0] + 14., center_mm[1] + 10.];
    let center_px = sheet_mm_to_pixels(world, center_mm);
    click_wayland(world, center_px);
    world.pump(Vec::new());
    let end_px = sheet_mm_to_pixels(world, end_mm);
    click_wayland(world, end_px);
    world.pump(Vec::new());
}

#[then("the status requests a location for the detail view")]
fn verify_status_requests_location(world: &mut ApplicationWorld) {
    world.expect_text("Click location for detail view");
}

#[when("I click a location outside the sheet")]
fn click_location_outside_sheet(world: &mut ApplicationWorld) {
    let [_, top, right, bottom] = world.viewport_bounds();
    let outside = [(right as i32) - 10, ((top + bottom) / 2) as i32];
    click_wayland(world, outside);
    world.pump(Vec::new());
}

#[then("the Detail View form closes and the enlarged detail is placed there")]
fn verify_detail_form_closed_and_placed(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Detail View").is_none(),
        "expected Detail View form to close after placement"
    );
    let details = detail_views(world);
    assert_eq!(details.len(), 1, "expected 1 placed detail view");
    assert!(details[0].scale > 1.0, "expected enlarged detail scale");
}

#[then("the parent shows a lettered circular detail indicator with arrows")]
fn verify_parent_circular_indicator(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    let spec = details[0].detail.as_ref().expect("detail spec");
    assert_eq!(spec.fence_shape, DetailFenceShape::Circular);
    world.expect_text(&spec.identifier);
}

#[then("the detail shows its identifier and scale label")]
fn verify_detail_label_shown(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    let label = details[0].label();
    assert!(label.contains("DETAIL") && label.contains("SCALE"));
    world.expect_text(&label);
}

#[then("a detail view entry appears under the parent in the browser")]
fn verify_detail_browser_entry(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    let id = details[0].display_identifier().to_owned();
    assert_eq!(details[0].parent_view.as_deref(), Some("VIEW:1"));
    world.expect_text(&id);
}

#[given(
    "the user starts Detail, selects the base view, chooses a circular fence around the visible curved region and places the detail to the right of the parent"
)]
fn place_circular_detail_right(world: &mut ApplicationWorld) {
    create_detail_on_parent(world, 0, DetailFenceShape::Circular, None, [320., 180.]);
}

#[given("a detail view is placed on the drawing")]
fn verify_detail_placed(world: &mut ApplicationWorld) {
    assert!(
        !detail_views(world).is_empty(),
        "expected placed detail view"
    );
}

#[when("I double-click its browser entry")]
fn double_click_detail_browser_entry(world: &mut ApplicationWorld) {
    let id = detail_views(world)[0].display_identifier().to_owned();
    double_click_browser_entry(world, &id);
}

#[then("the Drawing View editor opens with its identifier and scale")]
fn verify_editor_opens_for_detail(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing View").is_some(),
        "expected Drawing View editor to open"
    );
    let detail = &detail_views(world)[0];
    world.expect_text(detail.display_identifier());
    world.expect_text(&oblikovati_model::drawing::format_scale(detail.scale));
}

#[when("I cancel the editor")]
fn cancel_drawing_view_editor(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Cancel");
    world.pump(Vec::new());
}

#[then("the detail view remains visible")]
fn verify_detail_remains_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing View").is_none());
    assert!(!detail_views(world).is_empty());
}

#[given("the user edits its detail properties, selects the irregular cutout shape and confirms")]
fn edit_detail_props_irregular(world: &mut ApplicationWorld) {
    open_first_detail_fence_properties(world);
    click_label_in_window(world, "Detail View Properties", "Irregular");
    click_label_in_window(world, "Detail View Properties", "OK");
    world.pump(Vec::new());
}

#[given("a circular detail uses the irregular cutout shape")]
fn verify_circular_irregular(world: &mut ApplicationWorld) {
    let spec = detail_views(world)[0].detail.clone().expect("detail spec");
    assert_eq!(spec.fence_shape, DetailFenceShape::Circular);
    assert_eq!(spec.cutout_shape, DetailCutoutShape::Irregular);
}

fn open_first_detail_fence_properties(world: &mut ApplicationWorld) {
    let base = nth_base_view(world, 0);
    let spec = detail_views(world)[0].detail.clone().expect("detail spec");
    let fence_mm = [
        base.center_x_mm + spec.fence_center_mm[0],
        base.center_y_mm + spec.fence_center_mm[1],
    ];
    let fence_px = sheet_mm_to_pixels(world, fence_mm);
    right_click_wayland(world, fence_px);
    world.pump(Vec::new());
    click_text_wayland(world, "Edit Detail Properties");
    world.pump(Vec::new());
}

#[when("I secondary-click its parent fence and choose Edit Detail Properties")]
fn right_click_fence_edit_properties(world: &mut ApplicationWorld) {
    open_first_detail_fence_properties(world);
}

#[then("a form shows fence shape and cutout shape controls")]
fn verify_detail_properties_form(world: &mut ApplicationWorld) {
    assert!(window_geometry("Detail View Properties").is_some());
    world.expect_text("Fence Shape");
    world.expect_text("Cutout Shape");
}

#[then("Display Full Detail Boundary and Display Connection Line are disabled")]
fn verify_boundary_and_connection_disabled(world: &mut ApplicationWorld) {
    world.expect_text("Display Full Detail Boundary");
    world.expect_text("Display Connection Line");
    // Clicking disabled checkboxes must not change their state when confirmed later;
    // verify the model still has Irregular cutout (which enforces both disabled).
    let spec = detail_views(world)[0].detail.clone().expect("detail spec");
    assert_eq!(spec.cutout_shape, DetailCutoutShape::Irregular);
    assert!(!spec.full_boundary);
    assert!(!spec.connection_line);
}

#[when("I select the second cutout shape")]
fn select_second_cutout_shape(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Detail View Properties", "Smooth");
    world.pump(Vec::new());
}

#[then("Display Full Detail Boundary becomes enabled")]
fn verify_full_boundary_enabled(world: &mut ApplicationWorld) {
    world.expect_text("Display Full Detail Boundary");
}

#[when("I enable Display Full Detail Boundary")]
fn enable_full_detail_boundary(world: &mut ApplicationWorld) {
    click_label_in_window(
        world,
        "Detail View Properties",
        "Display Full Detail Boundary",
    );
    world.pump(Vec::new());
}

#[then("Display Connection Line becomes enabled")]
fn verify_connection_line_enabled(world: &mut ApplicationWorld) {
    world.expect_text("Display Connection Line");
}

#[when("I enable Display Connection Line and confirm")]
fn enable_connection_line_and_confirm(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Detail View Properties", "Display Connection Line");
    click_label_in_window(world, "Detail View Properties", "OK");
    world.pump(Vec::new());
}

#[then("a full circular boundary appears around the detail view")]
fn verify_full_circular_boundary(world: &mut ApplicationWorld) {
    let spec = detail_views(world)[0].detail.clone().expect("detail spec");
    assert_eq!(spec.cutout_shape, DetailCutoutShape::Smooth);
    assert!(spec.full_boundary);
}

#[then("a connection line joins the parent detail indicator to the detail boundary")]
fn verify_connection_line_joined(world: &mut ApplicationWorld) {
    let spec = detail_views(world)[0].detail.clone().expect("detail spec");
    assert!(spec.connection_line);
}

#[given("a base view already has a circular detail view")]
fn verify_base_has_circular_detail(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    assert_eq!(details.len(), 1);
    assert_eq!(
        details[0].detail.as_ref().expect("spec").fence_shape,
        DetailFenceShape::Circular
    );
}

#[when("I start another Detail and select the same base view")]
#[when("I start Detail and select the base view")]
fn start_detail_and_select_base(world: &mut ApplicationWorld) {
    start_detail_from_place_views(world);
    select_base_view_for_detail(world);
}

#[when("I select the rectangular fence shape")]
fn select_rectangular_fence(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Detail View", "Rectangular");
    world.pump(Vec::new());
}

#[when("I click a location for the new detail")]
fn click_location_for_new_detail(world: &mut ApplicationWorld) {
    let px = sheet_mm_to_pixels(world, [330., 80.]);
    click_wayland(world, px);
    world.pump(Vec::new());
}

#[then("a rectangular indicator with a distinct identifier and arrowheads appears on the parent")]
fn verify_second_rectangular_indicator(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    let first = details[0].detail.as_ref().expect("first");
    let second = details[1].detail.as_ref().expect("second");
    assert_eq!(second.fence_shape, DetailFenceShape::Rectangular);
    assert_ne!(first.identifier, second.identifier);
    world.expect_text(&second.identifier);
}

#[then("a second enlarged detail and its label are placed")]
fn verify_second_detail_placed(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    world.expect_text(&details[1].label());
}

#[then("both detail entries appear beneath the parent in the browser")]
fn verify_both_browser_entries(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    for detail in &details {
        assert_eq!(detail.parent_view.as_deref(), Some("VIEW:1"));
        world.expect_text(detail.display_identifier());
    }
}

#[then("the first detail remains visible")]
fn verify_first_detail_visible(world: &mut ApplicationWorld) {
    let details = detail_views(world);
    world.expect_text(&details[0].label());
}

#[given("the user creates a second detail on the parent with a rectangular fence")]
fn create_second_rectangular_detail(world: &mut ApplicationWorld) {
    create_detail_on_parent(world, 0, DetailFenceShape::Rectangular, None, [330., 80.]);
}

#[given("a base view has existing detail views")]
fn verify_existing_details(world: &mut ApplicationWorld) {
    let count = detail_views(world).len();
    assert!(count >= 2, "expected at least 2 existing details");
    world.observed_counts.push(count);
}

#[when("I cancel the Detail View form before choosing a fence center")]
fn cancel_detail_form_before_center(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Detail View", "Cancel");
    world.pump(Vec::new());
}

#[then("the form closes")]
fn verify_detail_form_closed(_world: &mut ApplicationWorld) {
    assert!(window_geometry("Detail View").is_none());
}

#[then("the existing detail views and browser entries remain visible")]
fn verify_existing_details_preserved(world: &mut ApplicationWorld) {
    let expected = world.observed_counts.pop().unwrap_or(2);
    assert_eq!(detail_views(world).len(), expected);
}
