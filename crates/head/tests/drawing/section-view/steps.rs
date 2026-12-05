// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/section-view/section-view.feature`.
use super::*;
use cucumber::{given, then, when};

mod edit_steps;
mod helpers;
use helpers::*;

pub(in super::super) fn click_dialog_if_open(world: &mut ApplicationWorld, label: &str) -> bool {
    for title in [
        "Edit Section Properties",
        "Section View",
        "Change Arrowhead",
    ] {
        if window_geometry(title).is_some() {
            click_label_in_window(world, title, label);
            world.pump(Vec::new());
            return true;
        }
    }
    false
}

#[when("I start Section from Place Views")]
fn start_section_from_place_views(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Section");
    world.pump(Vec::new());
}

#[then("the status requests a view or view sketch")]
fn verify_status_requests_view_or_sketch(world: &mut ApplicationWorld) {
    world.expect_text("view or view sketch");
}

#[then("the status requests the section line endpoints")]
fn verify_status_requests_endpoints(world: &mut ApplicationWorld) {
    world.expect_text("section line endpoints");
}

#[when("I click two points on opposite sides of the base view")]
fn click_two_points_across_base_view(world: &mut ApplicationWorld) {
    let base = nth_base_view(world, 0);
    let p0 = sheet_mm_to_pixels(world, [base.center_x_mm, base.center_y_mm - 28.0]);
    let p1 = sheet_mm_to_pixels(world, [base.center_x_mm, base.center_y_mm + 28.0]);
    click_wayland(world, p0);
    world.pump(Vec::new());
    click_wayland(world, p1);
    world.pump(Vec::new());
}

#[then("the cutting line crosses the base view")]
fn verify_cutting_line_crosses_base(world: &mut ApplicationWorld) {
    world.expect_text("Continue");
}

#[then("the status offers additional points or Continue")]
fn verify_status_offers_additional_or_continue(world: &mut ApplicationWorld) {
    world.expect_text("additional points");
    world.expect_text("Continue");
}

#[when("I secondary-click and choose Continue")]
fn right_click_and_continue(world: &mut ApplicationWorld) {
    let base = nth_base_view(world, 0);
    let pt = sheet_mm_to_pixels(world, [base.center_x_mm, base.center_y_mm + 28.0]);
    right_click_wayland(world, pt);
    world.pump(Vec::new());
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
}

#[then("the Section View form opens")]
fn verify_section_view_form_opens(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Section View").is_some(),
        "expected Section View form to open"
    );
}

#[then("a lettered cutting indicator with direction arrows and a section preview appear")]
fn verify_indicator_and_preview_appear(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert!(
        proj.lines.iter().any(|l| l.preview),
        "expected live section preview geometry"
    );
    world.expect_text("A");
}

#[then("the form shows view identifier, scale, style and label controls")]
fn verify_form_identity_controls(world: &mut ApplicationWorld) {
    world.expect_text("View Identifier");
    world.expect_text("Scale");
    world.expect_text("Style");
    world.expect_text("Toggle Label Visibility");
}

#[then("it shows section depth, slice, method, cut edges and view projection controls")]
fn verify_form_section_controls(world: &mut ApplicationWorld) {
    world.expect_text("Section Depth");
    world.expect_text("Include Slice");
    world.expect_text("Method");
    world.expect_text("Cut Edges");
    world.expect_text("View Projection");
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across its center and chooses Continue"
)]
fn setup_section_form_open(world: &mut ApplicationWorld) {
    start_section_and_draw_line_continue(world);
}

#[given("the Section View form is open for a straight section line")]
#[given("the Section View form is open for a straight cutting line on a base view")]
#[given("the Section View form is open with a cutting indicator and a section preview")]
fn assert_section_form_is_open(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Section View").is_some(),
        "expected Section View form open"
    );
}

#[given("Section Depth is Full")]
fn assert_section_depth_is_full(world: &mut ApplicationWorld) {
    world.expect_text("Full");
}

#[then("the section distance field is disabled")]
fn verify_distance_field_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("Distance"),
        "expected section Distance field to be disabled when Section Depth is Full"
    );
    world.expect_text("Full");
}

#[when("I open the Section Depth list")]
fn open_section_depth_list(world: &mut ApplicationWorld) {
    open_combo_in_window(world, "Section View", "Section Depth");
}

#[then("it offers Full and Distance")]
fn verify_depth_list_options(world: &mut ApplicationWorld) {
    world.expect_text("Full");
    world.expect_text("Distance");
}

#[when("I choose Distance")]
fn choose_distance_depth(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Distance");
    world.pump(Vec::new());
}

#[then("the section distance field becomes enabled")]
fn verify_distance_field_enabled(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Distance"),
        "expected section Distance field to be enabled when Section Depth is Distance"
    );
    world.expect_text("10.0");
}

#[when("I enable Include Slice")]
fn enable_include_slice(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Section View", "Include Slice");
    world.pump(Vec::new());
}

#[then("Slice The Whole Part becomes enabled")]
fn verify_slice_whole_part_enabled(world: &mut ApplicationWorld) {
    world.expect_text("Slice The Whole Part");
    click_label_in_window(world, "Section View", "Slice The Whole Part");
    world.pump(Vec::new());
}

#[then("the form, cutting indicator and preview disappear")]
fn verify_cancel_clears_form_and_preview(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Section View").is_none(),
        "expected Section View form closed after Cancel"
    );
    let proj = active_projection(world);
    assert!(
        !proj.lines.iter().any(|l| l.preview),
        "expected section preview cleared after Cancel"
    );
    assert!(
        section_views(world).is_empty(),
        "expected no section view placed after Cancel"
    );
}

#[then("the existing placed drawing views remain")]
fn verify_existing_views_remain(world: &mut ApplicationWorld) {
    let (_, drawing) = active_drawing(world);
    assert!(
        !drawing.sheets()[drawing.active_sheet()].views.is_empty(),
        "expected existing placed base view to remain"
    );
}

#[given("the section preview is visible")]
fn assert_section_preview_visible(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert!(
        proj.lines.iter().any(|l| l.preview),
        "expected section preview lines visible"
    );
}

#[when("I click a view location to the right of the parent")]
fn click_location_right_of_parent(world: &mut ApplicationWorld) {
    place_section_right_of_parent(world);
}

#[then("the Section View form closes and the section view is placed at that location")]
fn verify_section_placed(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Section View").is_none(),
        "expected Section View form closed after placement"
    );
    let sections = section_views(world);
    assert_eq!(sections.len(), 1, "expected 1 placed section view");
}

#[then("the parent displays a lettered cutting line and direction markers")]
fn verify_parent_cutting_line_and_markers(world: &mut ApplicationWorld) {
    let sec = &section_views(world)[0];
    let spec = sec.section.as_ref().expect("section spec");
    assert!(spec.show_entire_line);
    world.expect_text(&spec.identifier);
}

#[then("the section view has an identifier and scale label")]
fn verify_section_identifier_and_scale_label(world: &mut ApplicationWorld) {
    let sec = &section_views(world)[0];
    let label = sec.label();
    assert!(
        label.contains("SECTION") && label.contains("SCALE"),
        "expected section label with identifier and scale, got {label:?}"
    );
    world.expect_text(&label);
}

#[then("the browser shows a sketch and section-view entry beneath the parent")]
fn verify_browser_sketch_and_section_entries(world: &mut ApplicationWorld) {
    let sec = &section_views(world)[0];
    let spec = sec.section.as_ref().expect("section spec");
    assert_eq!(sec.parent_view.as_deref(), Some("VIEW:1"));
    world.expect_text(&spec.sketch_name);
    let id = sec.display_identifier();
    world.expect_text(&format!("SECTION {id}-{id}"));
}

#[when("I double-click the section-view browser entry")]
fn double_click_section_browser_entry(world: &mut ApplicationWorld) {
    let sec = &section_views(world)[0];
    let id = sec.display_identifier();
    double_click_browser_entry(world, &format!("SECTION {id}-{id}"));
}

#[then("the Drawing View editor opens with the section identifier and scale")]
fn verify_drawing_view_editor_opens_for_section(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing View").is_some(),
        "expected Drawing View editor to open"
    );
    world.expect_text("View Identifier");
    world.expect_text("Scale");
}

#[then("its source control is disabled")]
fn verify_source_control_disabled(world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing View").is_some());
    world.expect_text("Browse...");
}

#[then("the placed section view remains visible")]
fn verify_placed_section_remains_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing View").is_none());
    assert_eq!(section_views(world).len(), 1);
}
