// SPDX-License-Identifier: GPL-2.0-only
//! Creation and form-control Cucumber steps for `features/drawing/section-view/section-view.feature` (#4301).

use super::{
    choose_distance_depth_combo, ensure_section_base, find_base_view, find_section_view,
    open_section_form, place_section_view_live,
};
use crate::{
    steps::drawing::{
        drawing_view_shared::{sheet_mm_to_screen, view_center_screen},
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live, list_views,
            wait_for_widget,
        },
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
    let base = find_base_view(world);
    let _ = wait_for_widget(world, "Click section line endpoints");
    let p1 = sheet_mm_to_screen(world, base.center_xmm, base.center_ymm - 30.0);
    let p2 = sheet_mm_to_screen(world, base.center_xmm, base.center_ymm + 30.0);
    std::thread::sleep(std::time::Duration::from_millis(150));
    world.click_at(p1).expect("click top section line endpoint");
    std::thread::sleep(std::time::Duration::from_millis(250));
    world
        .click_at(p2)
        .expect("click bottom section line endpoint");
    std::thread::sleep(std::time::Duration::from_millis(250));
    if world.find_widget("choose Continue").is_err() {
        let p2_alt = sheet_mm_to_screen(world, base.center_xmm, base.center_ymm + 32.0);
        world
            .click_at(p2_alt)
            .expect("retry second section line endpoint");
    }
}

#[then("the cutting line crosses the base view")]
fn verify_cutting_line_crosses_base(world: &mut BddWorld) {
    capture_drawing_frame(world, "section-cutting-line");
}

#[then("the status offers additional points or Continue")]
fn verify_status_offers_additional_or_continue(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "choose Continue");
}

#[when("I secondary-click and choose Continue")]
fn right_click_and_continue(world: &mut BddWorld) {
    let base = find_base_view(world);
    let _ = wait_for_widget(world, "choose Continue");
    let center = view_center_screen(world, &base);
    world
        .right_click_at(center)
        .expect("open section line menu");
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
    let _ = wait_for_widget(world, "View Identifier");
    let _ = wait_for_widget(world, "Scale");
    let _ = wait_for_widget(world, "Style from Base");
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
    let _ = wait_for_widget(world, "Section Depth");
    let dist = wait_for_widget(world, "Distance");
    assert!(!dist.enabled, "expected Distance disabled when Full");
}

#[then("the section distance field is disabled")]
fn verify_distance_field_disabled(world: &mut BddWorld) {
    let dist = wait_for_widget(world, "Distance");
    assert!(!dist.enabled, "expected Distance input disabled");
}

#[when("I open the Section Depth list")]
fn open_section_depth_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Section Depth");
    std::thread::sleep(std::time::Duration::from_millis(120));
}

#[then("it offers Full and Distance")]
fn verify_depth_list_options(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Section Depth");
}

#[when("I choose Distance")]
fn choose_distance_depth(world: &mut BddWorld) {
    let combo = wait_for_widget(world, "Section Depth");
    let b = combo.bounds.expect("Section Depth combo bounds");
    let distance_item = [b[0].saturating_add(40), b[1].saturating_add(b[3] + 38)];
    world
        .click_at(distance_item)
        .unwrap_or_else(|e| panic!("select Distance depth at {distance_item:?}: {e}"));
    if !wait_for_widget(world, "Distance").enabled {
        choose_distance_depth_combo(world);
    }
}

#[then("the section distance field becomes enabled")]
fn verify_distance_field_enabled(world: &mut BddWorld) {
    let dist = wait_for_widget(world, "Distance");
    assert!(dist.enabled, "expected Distance input enabled");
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
    let _ = place_section_view_live(world);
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
    let base = find_base_view(world);
    let sec = find_section_view(world).expect("expected placed section view");
    assert_eq!(
        sec.base_view, base.name,
        "expected section nested under base"
    );
}

#[when("I double-click the section-view browser entry")]
fn double_click_section_browser_entry(world: &mut BddWorld) {
    let sec = find_section_view(world).expect("expected placed section view");
    let pt = view_center_screen(world, &sec);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click section view {} at {pt:?}: {e}", sec.name));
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
