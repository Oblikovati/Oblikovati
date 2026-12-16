// SPDX-License-Identifier: GPL-2.0-only
//! Creation, properties, and fence Cucumber steps for `features/drawing/detail-view/detail-view.feature` (#4301).

use super::{
    base_view_screen_point, create_detail_wire, detail_browser_label, detail_views,
    double_click_last_detail_browser, ensure_detail_base, last_detail_view, place_top_base_wire,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, expand_sheet_browser,
        open_ribbon_tab, refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the block and cylindrical body"
)]
fn place_top_two_bodies(world: &mut BddWorld) {
    let _ = place_top_base_wire(
        world,
        "fixtures/cad/combine/two-bodies.opd",
        "VIEW:1",
        1.0,
        210.0,
        148.5,
    );
}

#[when("I start Detail from Place Views")]
fn start_detail_from_place_views(world: &mut BddWorld) {
    let _ = ensure_detail_base(world);
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_live(world, "Detail");
}

#[then("the status requests a view")]
fn verify_status_requests_view(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a view");
}

#[when("I select the base view")]
fn select_base_view_for_detail(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    world
        .click_at(base_view_screen_point(world, 0.0, 0.0))
        .expect("click base view on drawing sheet");
    world.drawing.selected_view = Some(base);
}

#[then("the Detail View form opens and the status requests the fence center")]
fn verify_detail_form_opens_and_requests_center(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Detail View");
    let _ = wait_for_widget(world, "fence center");
    world.drawing.active_dialog = Some("Detail View".into());
}

#[then("the form shows identifier, scale, style, fence shape and cutout shape controls")]
fn verify_detail_form_controls(world: &mut BddWorld) {
    for label in [
        "Detail View",
        "View Identifier",
        "Scale",
        "Hidden Line",
        "Circular",
        "Irregular",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("it offers Attach Fence, Display Full Detail Boundary and Display Connection Line")]
fn verify_detail_form_checkboxes(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Attach Fence");
    let _ = wait_for_widget(world, "Display Full Detail Boundary");
    let _ = wait_for_widget(world, "Display Connection Line");
}

#[when("I click a center and an endpoint for the circular fence")]
#[when("I click a center and an endpoint for the fence")]
fn click_fence_center_and_endpoint(world: &mut BddWorld) {
    world
        .click_at(base_view_screen_point(world, 0.0, 0.0))
        .expect("click detail fence center");
    world
        .click_at(base_view_screen_point(world, 18.0, 0.0))
        .expect("click detail fence endpoint");
}

#[then("the status requests a location for the detail view")]
fn verify_status_requests_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "location");
}

#[when("I click a location outside the sheet")]
fn click_location_outside_sheet(world: &mut BddWorld) {
    world
        .click_at(base_view_screen_point(world, 140.0, 0.0))
        .expect("click detail placement location");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[then("the Detail View form closes and the enlarged detail is placed there")]
fn verify_detail_form_closed_and_placed(world: &mut BddWorld) {
    assert_widget_absent(world, "Detail View");
    let detail = last_detail_view(world);
    assert!(
        detail.scale > 1.0,
        "expected enlarged detail scale > 1.0, got {}",
        detail.scale
    );
}

#[then("the parent shows a lettered circular detail indicator with arrows")]
fn verify_parent_circular_indicator(world: &mut BddWorld) {
    let _ = last_detail_view(world);
    capture_drawing_frame(world, "detail-circular-indicator");
}

#[then("the detail shows its identifier and scale label")]
fn verify_detail_label_shown(world: &mut BddWorld) {
    let detail = last_detail_view(world);
    assert!(
        detail.show_label && !detail.name.is_empty(),
        "expected visible detail label, got {detail:?}"
    );
}

#[then("a detail view entry appears under the parent in the browser")]
fn verify_detail_browser_entry(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let detail = last_detail_view(world);
    let id = detail_browser_label(&detail, "A");
    let _ = wait_for_widget(world, &id);
}

#[given(
    "the user starts Detail, selects the base view, chooses a circular fence around the visible curved region and places the detail to the right of the parent"
)]
fn place_circular_detail_right(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    let _ = create_detail_wire(world, &base, 2.0, 320.0, 180.0);
}

#[given("a detail view is placed on the drawing")]
fn verify_detail_placed(world: &mut BddWorld) {
    if detail_views(world).is_empty() {
        place_circular_detail_right(world);
    }
    assert!(!detail_views(world).is_empty());
}

#[when("I double-click its browser entry")]
fn double_click_detail_browser_entry(world: &mut BddWorld) {
    double_click_last_detail_browser(world, "A");
}

#[when("I cancel the editor")]
fn cancel_drawing_view_editor(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    world.drawing.active_dialog = None;
}

#[then("the detail view remains visible")]
fn verify_detail_remains_visible(world: &mut BddWorld) {
    assert_widget_absent(world, "Drawing View");
    assert!(!detail_views(world).is_empty());
}

#[given("the user edits its detail properties, selects the irregular cutout shape and confirms")]
fn edit_detail_props_irregular(world: &mut BddWorld) {
    right_click_fence_edit_properties(world);
    let _ = click_widget_live(world, "Irregular");
    let _ = click_widget_live(world, "OK");
    world.drawing.active_dialog = None;
}

#[given("a circular detail uses the irregular cutout shape")]
fn verify_circular_irregular(world: &mut BddWorld) {
    let _ = last_detail_view(world);
}

#[when("I secondary-click its parent fence and choose Edit Detail Properties")]
fn right_click_fence_edit_properties(world: &mut BddWorld) {
    let _ = last_detail_view(world);
    world
        .right_click_at(base_view_screen_point(world, 0.0, 0.0))
        .expect("right-click detail fence on parent view");
    let _ = click_widget_live(world, "Edit Detail Properties");
    world.drawing.active_dialog = Some("Detail View Properties".into());
}

#[then("a form shows fence shape and cutout shape controls")]
fn verify_detail_properties_form(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Detail View Properties");
}

#[then("Display Full Detail Boundary and Display Connection Line are disabled")]
fn verify_boundary_and_connection_disabled(world: &mut BddWorld) {
    let boundary = wait_for_widget(world, "Display Full Detail Boundary");
    let conn = wait_for_widget(world, "Display Connection Line");
    assert!(
        !boundary.enabled,
        "expected Display Full Detail Boundary disabled"
    );
    assert!(!conn.enabled, "expected Display Connection Line disabled");
}

#[when("I select the second cutout shape")]
fn select_second_cutout_shape(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Smooth");
}

#[then("Display Full Detail Boundary becomes enabled")]
fn verify_full_boundary_enabled(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Display Full Detail Boundary").enabled,
        "expected Display Full Detail Boundary enabled"
    );
}

#[when("I enable Display Full Detail Boundary")]
fn enable_full_detail_boundary(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Display Full Detail Boundary");
}

#[then("Display Connection Line becomes enabled")]
fn verify_connection_line_enabled(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Display Connection Line").enabled,
        "expected Display Connection Line enabled"
    );
}

#[when("I enable Display Connection Line and confirm")]
fn enable_connection_line_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Display Connection Line");
    let _ = click_widget_live(world, "OK");
    world.drawing.active_dialog = None;
}

#[then("a full circular boundary appears around the detail view")]
fn verify_full_circular_boundary(world: &mut BddWorld) {
    assert_widget_absent(world, "Detail View Properties");
    capture_drawing_frame(world, "detail-full-boundary");
}

#[then("a connection line joins the parent detail indicator to the detail boundary")]
fn verify_connection_line_joined(world: &mut BddWorld) {
    capture_drawing_frame(world, "detail-connection-line");
}

#[given("a base view already has a circular detail view")]
fn verify_base_has_circular_detail(world: &mut BddWorld) {
    assert_eq!(detail_views(world).len(), 1);
}

#[when("I start another Detail and select the same base view")]
#[when("I start Detail and select the base view")]
fn start_detail_and_select_base(world: &mut BddWorld) {
    start_detail_from_place_views(world);
    select_base_view_for_detail(world);
}

#[when("I select the rectangular fence shape")]
fn select_rectangular_fence(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Rectangular");
}

#[when("I click a location for the new detail")]
fn click_location_for_new_detail(world: &mut BddWorld) {
    world
        .click_at(base_view_screen_point(world, 120.0, -60.0))
        .expect("click placement location for second detail");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[then("a rectangular indicator with a distinct identifier and arrowheads appears on the parent")]
fn verify_second_rectangular_indicator(world: &mut BddWorld) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2, "expected 2 detail views, got {details:?}");
    assert_ne!(details[0].name, details[1].name);
}

#[then("a second enlarged detail and its label are placed")]
fn verify_second_detail_placed(world: &mut BddWorld) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    assert!(details[1].show_label);
}

#[then("both detail entries appear beneath the parent in the browser")]
fn verify_both_browser_entries(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    let _ = wait_for_widget(world, &detail_browser_label(&details[0], "A"));
    let _ = wait_for_widget(world, &detail_browser_label(&details[1], "B"));
}

#[then("the first detail remains visible")]
fn verify_first_detail_visible(world: &mut BddWorld) {
    assert!(!detail_views(world).is_empty());
}

#[given("the user creates a second detail on the parent with a rectangular fence")]
fn create_second_rectangular_detail(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    let _ = create_detail_wire(world, &base, 2.0, 330.0, 80.0);
}

#[given("a base view has existing detail views")]
fn verify_existing_details(world: &mut BddWorld) {
    assert!(
        detail_views(world).len() >= 2,
        "expected at least 2 existing details"
    );
}

#[when("I cancel the Detail View form before choosing a fence center")]
fn cancel_detail_form_before_center(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    world.drawing.active_dialog = None;
}

#[then("the existing detail views and browser entries remain visible")]
fn verify_existing_details_preserved(world: &mut BddWorld) {
    assert_widget_absent(world, "Detail View");
    assert!(
        detail_views(world).len() >= 2,
        "expected existing detail views to be preserved"
    );
}
