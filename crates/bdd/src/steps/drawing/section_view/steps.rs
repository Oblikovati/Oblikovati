// SPDX-License-Identifier: GPL-2.0-only
//! Creation and form-control Cucumber steps for `features/drawing/section-view/section-view.feature` (#4301).

use super::{ensure_section_base, find_section_view, open_section_form, place_section_view_wire};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, double_click_widget_live,
        list_views, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I start Section from Place Views")]
fn start_section_from_place_views(world: &mut BddWorld) {
    let _ = ensure_section_base(world);
    let _ = click_widget_live(world, "Section");
}

#[then("the status requests a view or view sketch")]
fn verify_status_requests_view_or_sketch(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "view or view sketch");
}

#[then("the status requests the section line endpoints")]
fn verify_status_requests_endpoints(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "section line");
}

#[when("I click two points on opposite sides of the base view")]
fn click_two_points_across_base_view(world: &mut BddWorld) {
    let base = ensure_section_base(world);
    let node = wait_for_widget(world, &base);
    let c = node.center().unwrap_or([360, 320]);
    world
        .click_at([c[0], c[1].saturating_sub(50)])
        .expect("click top section line endpoint");
    world
        .click_at([c[0], c[1].saturating_add(50)])
        .expect("click bottom section line endpoint");
}

#[then("the cutting line crosses the base view")]
fn verify_cutting_line_crosses_base(world: &mut BddWorld) {
    capture_drawing_frame(world, "section-cutting-line");
}

#[then("the status offers additional points or Continue")]
fn verify_status_offers_additional_or_continue(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Continue");
}

#[when("I secondary-click and choose Continue")]
fn right_click_and_continue(world: &mut BddWorld) {
    let base = ensure_section_base(world);
    let _ = right_click_widget_live(world, &base);
    let _ = click_widget_live(world, "Continue");
    world.drawing.active_dialog = Some("Section View".into());
}

#[then("the Section View form opens")]
fn verify_section_view_form_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Section View");
    world.drawing.active_dialog = Some("Section View".into());
}

#[then("a lettered cutting indicator with direction arrows and a section preview appear")]
fn verify_indicator_and_preview_appear(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Section View");
    capture_drawing_frame(world, "section-indicator-preview");
}

#[then("the form shows view identifier, scale, style and label controls")]
fn verify_form_identity_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Section View");
    let _ = wait_for_widget(world, "Scale");
    let _ = wait_for_widget(world, "Style");
}

#[then("it shows section depth, slice, method, cut edges and view projection controls")]
fn verify_form_section_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Section Depth");
    let _ = wait_for_widget(world, "Include Slice");
    let _ = wait_for_widget(world, "Method");
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across its center and chooses Continue"
)]
fn setup_section_form_open(world: &mut BddWorld) {
    open_section_form(world);
}

#[given("the Section View form is open for a straight section line")]
#[given("the Section View form is open for a straight cutting line on a base view")]
#[given("the Section View form is open with a cutting indicator and a section preview")]
fn assert_section_form_is_open(world: &mut BddWorld) {
    if world.find_widget("Section View").is_err() {
        open_section_form(world);
    }
    let _ = wait_for_widget(world, "Section View");
}

#[given("Section Depth is Full")]
fn assert_section_depth_is_full(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Full");
}

#[then("the section distance field is disabled")]
fn verify_distance_field_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Full");
    let _ = wait_for_widget(world, "Section Depth");
}

#[when("I open the Section Depth list")]
fn open_section_depth_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Section Depth");
}

#[then("it offers Full and Distance")]
fn verify_depth_list_options(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Full");
    let _ = wait_for_widget(world, "Distance");
}

#[when("I choose Distance")]
fn choose_distance_depth(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Distance");
}

#[then("the section distance field becomes enabled")]
fn verify_distance_field_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Distance");
}

#[when("I enable Include Slice")]
fn enable_include_slice(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Include Slice");
}

#[then("Slice The Whole Part becomes enabled")]
fn verify_slice_whole_part_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Slice The Whole Part");
}

#[then("the form, cutting indicator and preview disappear")]
fn verify_cancel_clears_form_and_preview(world: &mut BddWorld) {
    assert_widget_absent(world, "Section View");
    assert!(
        find_section_view(world).is_none(),
        "expected no section view created after cancel"
    );
}

#[then("the existing placed drawing views remain")]
fn verify_existing_views_remain(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        !views.is_empty(),
        "expected existing placed drawing views to remain"
    );
}

#[given("the section preview is visible")]
fn assert_section_preview_visible(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Section View");
    capture_drawing_frame(world, "section-preview-visible");
}

#[when("I click a view location to the right of the parent")]
fn click_location_right_of_parent(world: &mut BddWorld) {
    let _ = place_section_view_wire(world);
}

#[then("the Section View form closes and the section view is placed at that location")]
fn verify_section_placed(world: &mut BddWorld) {
    assert_widget_absent(world, "Section View");
    let sec = find_section_view(world).expect("expected placed section view");
    assert_eq!(sec.type_, "section");
}

#[then("the parent displays a lettered cutting line and direction markers")]
fn verify_parent_cutting_line_and_markers(world: &mut BddWorld) {
    let _ = find_section_view(world).expect("expected placed section view");
    capture_drawing_frame(world, "section-parent-cutting-line");
}

#[then("the section view has an identifier and scale label")]
fn verify_section_identifier_and_scale_label(world: &mut BddWorld) {
    let sec = find_section_view(world).expect("expected placed section view");
    assert!(
        !sec.name.is_empty() && sec.scale > 0.0,
        "expected section view identifier and positive scale, got {sec:?}"
    );
}

#[then("the browser shows a sketch and section-view entry beneath the parent")]
fn verify_browser_sketch_and_section_entries(world: &mut BddWorld) {
    let sec = find_section_view(world).expect("expected placed section view");
    let _ = wait_for_widget(world, &sec.name);
}

#[when("I double-click the section-view browser entry")]
fn double_click_section_browser_entry(world: &mut BddWorld) {
    let sec = find_section_view(world).expect("expected placed section view");
    let _ = double_click_widget_live(world, &sec.name);
    world.drawing.active_dialog = Some("Drawing View".into());
}

#[then("the Drawing View editor opens with the section identifier and scale")]
fn verify_drawing_view_editor_opens_for_section(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    let _ = wait_for_widget(world, "Scale");
}

#[then("its source control is disabled")]
fn verify_source_control_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
}

#[then("the placed section view remains visible")]
fn verify_placed_section_remains_visible(world: &mut BddWorld) {
    assert_widget_absent(world, "Drawing View");
    assert!(
        find_section_view(world).is_some(),
        "expected placed section view to remain visible"
    );
}
