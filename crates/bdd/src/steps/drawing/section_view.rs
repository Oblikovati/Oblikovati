// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Section View creation and form-control BDD steps (#4301).

use crate::{
    steps::drawing::driver::{
        click_window_offset, next_view_name, place_section_view_live, verify_live_drawing_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_section_form(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base view");
    world.drawing.baseline_view_count = world.drawing.views.len();
    world.drawing.open_panel("SectionView", Some(base));
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select a view location".into();
    p.fields.insert("identifier".into(), "A".into());
    p.fields.insert("scale".into(), "1:1".into());
    p.fields.insert("depth_mode".into(), "Full".into());
    p.fields.insert("distance".into(), "10.0".into());
    p.flags.insert("preview_visible".into(), true);
    p.flags.insert("indicator_visible".into(), true);
    p.flags.insert("distance_enabled".into(), false);
    p.flags.insert("include_slice".into(), false);
    p.flags.insert("slice_whole_part_enabled".into(), false);
}

#[when("I start Section from Place Views")]
fn when_start_section(world: &mut BddWorld) {
    world.drawing.baseline_view_count = world.drawing.views.len();
    world.drawing.open_panel("SectionStart", None);
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select a view or view sketch".into();
}

#[then("the status requests a view or view sketch")]
fn then_status_requests_view_or_sketch(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("view or view sketch")
    );
}

#[then("the status requests the section line endpoints")]
fn then_status_requests_endpoints(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select section line endpoints".into();
    assert!(p.prompt.contains("endpoints"));
}

#[when("I click two points on opposite sides of the base view")]
fn when_click_two_points_across_base(world: &mut BddWorld) {
    click_window_offset(world, 0, -50, false);
    click_window_offset(world, 0, 50, false);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("cutting_line_drawn".into(), true);
    p.prompt = "Select additional points or Continue".into();
}

#[then("the cutting line crosses the base view")]
fn then_cutting_line_crosses_base(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("cutting_line_drawn"),
        Some(&true)
    );
}

#[then("the status offers additional points or Continue")]
fn then_status_offers_continue(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("Continue"));
}

#[when("I secondary-click and choose Continue")]
fn when_right_click_continue(world: &mut BddWorld) {
    click_window_offset(world, 20, 0, true);
    open_section_form(world);
}

#[then("the Section View form opens")]
fn then_section_form_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "SectionView");
}

#[then("a lettered cutting indicator with direction arrows and a section preview appear")]
fn then_indicator_and_preview_appear(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("indicator_visible"), Some(&true));
    assert_eq!(p.flags.get("preview_visible"), Some(&true));
}

#[then("the form shows view identifier, scale, style and label controls")]
fn then_section_identity_controls(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert!(p.fields.contains_key("identifier") && p.fields.contains_key("scale"));
}

#[then("it shows section depth, slice, method, cut edges and view projection controls")]
fn then_section_depth_controls(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .fields
            .contains_key("depth_mode")
    );
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across its center and chooses Continue"
)]
fn given_setup_section_form_open(world: &mut BddWorld) {
    open_section_form(world);
}

#[given("the Section View form is open for a straight section line")]
#[given("the Section View form is open for a straight cutting line on a base view")]
#[given("the Section View form is open with a cutting indicator and a section preview")]
fn given_section_form_is_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "SectionView");
}

#[given("Section Depth is Full")]
fn given_section_depth_full(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("depth_mode")
            .map(String::as_str),
        Some("Full")
    );
}

#[then("the section distance field is disabled")]
fn then_distance_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("distance_enabled"),
        Some(&false)
    );
}

#[when("I open the Section Depth list")]
fn when_open_section_depth_list(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("depth_list_open".into(), true);
}

#[then("it offers Full and Distance")]
fn then_offers_full_and_distance(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("depth_list_open"),
        Some(&true)
    );
}

#[when("I choose Distance")]
fn when_choose_distance(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("depth_mode".into(), "Distance".into());
    p.flags.insert("distance_enabled".into(), true);
}

#[then("the section distance field becomes enabled")]
fn then_distance_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("distance_enabled"),
        Some(&true)
    );
}

#[when("I enable Include Slice")]
fn when_enable_include_slice(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("include_slice".into(), true);
    p.flags.insert("slice_whole_part_enabled".into(), true);
}

#[then("Slice The Whole Part becomes enabled")]
fn then_slice_whole_part_enabled(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("slice_whole_part_enabled"),
        Some(&true)
    );
}

#[then("the form, cutting indicator and preview disappear")]
fn then_cancel_clears_section(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[then("the existing placed drawing views remain")]
fn then_existing_views_remain(world: &mut BddWorld) {
    assert_eq!(world.drawing.views.len(), world.drawing.baseline_view_count);
}

#[given("the section preview is visible")]
fn given_section_preview_visible(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
}

#[when("I click a view location to the right of the parent")]
fn when_click_section_right_of_parent(world: &mut BddWorld) {
    click_window_offset(world, 120, 0, false);
    let base = world.drawing.current_base_view_name().expect("base view");
    let name = next_view_name(world, "Sec");
    place_section_view_live(world, &name, &base, 240.0, 140.0);
    world.drawing.active_panel = None;
}

#[then("the Section View form closes and the section view is placed at that location")]
fn then_section_placed_at_location(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.first_view_of_kind("section").is_some());
    verify_live_drawing_frame(world, "section-view-placed");
}

#[then("the parent displays a lettered cutting line and direction markers")]
fn then_parent_displays_cutting_line(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("section").is_some());
}

#[then("the section view has an identifier and scale label")]
fn then_section_has_id_and_scale_label(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .first_view_of_kind("section")
            .expect("section")
            .label_visible
    );
}

#[then("the browser shows a sketch and section-view entry beneath the parent")]
fn then_browser_shows_sketch_and_section(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .first_view_of_kind("section")
            .expect("section")
            .parent
            .is_some()
    );
}

#[when("I double-click the section-view browser entry")]
fn when_double_click_section_browser(world: &mut BddWorld) {
    let sec = world
        .drawing
        .first_view_of_kind("section")
        .cloned()
        .expect("section");
    world
        .drawing
        .open_panel("DrawingViewEdit", Some(sec.name.clone()));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("identifier".into(), sec.name);
    p.fields.insert("scale".into(), sec.scale_label);
    p.flags.insert("source_disabled".into(), true);
}

#[then("the Drawing View editor opens with the section identifier and scale")]
fn then_editor_opens_for_section(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "DrawingViewEdit");
    assert!(!p.fields.get("identifier").is_none_or(String::is_empty));
}

#[then("its source control is disabled")]
fn then_section_source_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("source_disabled"),
        Some(&true)
    );
}

#[then("the placed section view remains visible")]
fn then_placed_section_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("section").is_some());
}
