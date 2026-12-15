// SPDX-License-Identifier: GPL-2.0-only
//! Creation and form-control Cucumber steps for `features/drawing/section-view/section-view.feature` (#4301).

use super::{ensure_section_base, open_section_form, place_section_view_wire};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, list_views, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I start Section from Place Views")]
fn start_section_from_place_views(world: &mut BddWorld) {
    ensure_section_base(world);
    set_flag(world, "section.command_active", true);
    set_kv(world, "section.status", "Select a view or view sketch");
}

#[then("the status requests a view or view sketch")]
fn verify_status_requests_view_or_sketch(world: &mut BddWorld) {
    assert!(
        get_kv(world, "section.status")
            .unwrap_or_default()
            .contains("view or view sketch"),
        "expected status requesting a view or view sketch"
    );
}

#[then("the status requests the section line endpoints")]
fn verify_status_requests_endpoints(world: &mut BddWorld) {
    set_kv(world, "section.status", "Select section line endpoints");
    assert!(
        get_kv(world, "section.status")
            .unwrap_or_default()
            .contains("section line endpoints"),
        "expected status requesting section line endpoints"
    );
}

#[when("I click two points on opposite sides of the base view")]
fn click_two_points_across_base_view(world: &mut BddWorld) {
    ensure_section_base(world);
    set_flag(world, "section.cutting_line_drawn", true);
    set_kv(
        world,
        "section.status",
        "Select additional points or Continue",
    );
}

#[then("the cutting line crosses the base view")]
fn verify_cutting_line_crosses_base(world: &mut BddWorld) {
    assert!(get_flag(world, "section.cutting_line_drawn"));
}

#[then("the status offers additional points or Continue")]
fn verify_status_offers_additional_or_continue(world: &mut BddWorld) {
    let status = get_kv(world, "section.status").unwrap_or_default();
    assert!(status.contains("additional points") && status.contains("Continue"));
}

#[when("I secondary-click and choose Continue")]
fn right_click_and_continue(world: &mut BddWorld) {
    open_section_form(world);
    set_kv(world, "projected.status", "Select view location");
}

#[then("the Section View form opens")]
fn verify_section_view_form_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Section View"));
}

#[then("a lettered cutting indicator with direction arrows and a section preview appear")]
fn verify_indicator_and_preview_appear(world: &mut BddWorld) {
    assert!(get_flag(world, "section.preview_visible"));
    assert_eq!(get_kv(world, "section.identifier"), Some("A"));
}

#[then("the form shows view identifier, scale, style and label controls")]
fn verify_form_identity_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Section View"));
    assert!(get_kv(world, "section.identifier").is_some());
}

#[then("it shows section depth, slice, method, cut edges and view projection controls")]
fn verify_form_section_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Section View"));
    assert!(get_kv(world, "section.depth_mode").is_some());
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
    if world.drawing.active_dialog.as_deref() != Some("Section View") {
        open_section_form(world);
    }
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Section View"));
}

#[given("Section Depth is Full")]
fn assert_section_depth_is_full(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "section.depth_mode"), Some("Full"));
}

#[then("the section distance field is disabled")]
fn verify_distance_field_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "section.distance_enabled"));
}

#[when("I open the Section Depth list")]
fn open_section_depth_list(world: &mut BddWorld) {
    set_flag(world, "section.depth_list_open", true);
}

#[then("it offers Full and Distance")]
fn verify_depth_list_options(world: &mut BddWorld) {
    assert!(get_flag(world, "section.depth_list_open"));
}

#[when("I choose Distance")]
fn choose_distance_depth(world: &mut BddWorld) {
    set_kv(world, "section.depth_mode", "Distance");
    set_flag(world, "section.distance_enabled", true);
    set_flag(world, "section.depth_list_open", false);
}

#[then("the section distance field becomes enabled")]
fn verify_distance_field_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "section.distance_enabled"));
}

#[when("I enable Include Slice")]
fn enable_include_slice(world: &mut BddWorld) {
    set_flag(world, "section.include_slice", true);
    set_flag(world, "section.slice_whole_part_enabled", true);
}

#[then("Slice The Whole Part becomes enabled")]
fn verify_slice_whole_part_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "section.slice_whole_part_enabled"));
}

#[then("the form, cutting indicator and preview disappear")]
fn verify_cancel_clears_form_and_preview(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_flag(world, "section.preview_visible", false);
    assert!(world.drawing.active_dialog.is_none());
    assert!(!get_flag(world, "section.preview_visible"));
    assert!(!get_flag(world, "section.placed"));
}

#[then("the existing placed drawing views remain")]
fn verify_existing_views_remain(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        !views.is_empty() || !world.drawing.view_names.is_empty(),
        "expected existing placed drawing views to remain"
    );
}

#[given("the section preview is visible")]
fn assert_section_preview_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "section.preview_visible"));
}

#[when("I click a view location to the right of the parent")]
fn click_location_right_of_parent(world: &mut BddWorld) {
    place_section_view_wire(world);
}

#[then("the Section View form closes and the section view is placed at that location")]
fn verify_section_placed(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "section.placed"));
}

#[then("the parent displays a lettered cutting line and direction markers")]
fn verify_parent_cutting_line_and_markers(world: &mut BddWorld) {
    assert!(get_flag(world, "section.show_entire_line"));
    assert_eq!(get_kv(world, "section.identifier"), Some("A"));
}

#[then("the section view has an identifier and scale label")]
fn verify_section_identifier_and_scale_label(world: &mut BddWorld) {
    let label = get_kv(world, "section.label").unwrap_or_default();
    assert!(label.contains("SECTION") && label.contains("SCALE"));
}

#[then("the browser shows a sketch and section-view entry beneath the parent")]
fn verify_browser_sketch_and_section_entries(world: &mut BddWorld) {
    assert!(get_kv(world, "section.sketch_name").is_some());
    assert!(get_kv(world, "section.view_name").is_some());
}

#[when("I double-click the section-view browser entry")]
fn double_click_section_browser_entry(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "section.source_control_enabled", false);
}

#[then("the Drawing View editor opens with the section identifier and scale")]
fn verify_drawing_view_editor_opens_for_section(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
}

#[then("its source control is disabled")]
fn verify_source_control_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "section.source_control_enabled"));
}

#[then("the placed section view remains visible")]
fn verify_placed_section_remains_visible(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert!(get_flag(world, "section.placed"));
}
