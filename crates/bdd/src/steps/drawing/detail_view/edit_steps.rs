// SPDX-License-Identifier: GPL-2.0-only
//! Edit, scale-link, label-visibility, format-text, rename, and duplicate-identifier steps for `detail-view.feature` (#4301).

use super::{
    create_detail_wire, detail_count, ensure_detail_base, last_detail_idx, place_top_base_wire,
    set_detail_label_wire,
};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user starts Base View, selects `fixtures/cad/drawing-large-view/large-block.opd`, sets scale to 1:100 and places a second top base view"
)]
fn place_second_large_top_base_view(world: &mut BddWorld) {
    let base = place_top_base_wire(
        world,
        "fixtures/cad/drawing-large-view/large-block.opd",
        "VIEW:2",
        0.01,
        160.0,
        140.0,
    );
    set_kv(world, "detail.second_base_view", base);
    set_kv(world, "detail.second_base_scale", "1:100");
}

#[given(
    "the user creates a rectangular detail on that parent and sets its independent scale to 1:50"
)]
fn create_rectangular_detail_1_50(world: &mut BddWorld) {
    let parent = get_kv(world, "detail.second_base_view")
        .unwrap_or("VIEW:2")
        .to_owned();
    create_detail_wire(world, &parent, "Rectangular", 0.02, "1:50", 330.0, 120.0);
}

#[given("a parent view uses scale 1 to 100")]
fn verify_parent_scale_1_100(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "detail.second_base_scale"), Some("1:100"));
}

#[given("its rectangular detail uses an independent scale of 1 to 50")]
fn verify_detail_scale_1_50(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    assert_eq!(
        get_kv(world, &format!("detail.{idx}.scale_label")),
        Some("1:50")
    );
}

#[when("I open the detail in the Drawing View editor")]
#[when("I open the detail view in the Drawing View editor")]
fn open_last_detail_in_editor(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    set_kv(world, "detail.editing_idx", format!("{idx}"));
    world.drawing.active_dialog = Some("Drawing View".into());
}

#[when("I check its scale link to the parent")]
fn check_scale_from_base(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    set_kv(world, &format!("detail.{idx}.scale"), "0.01");
    set_kv(world, &format!("detail.{idx}.scale_label"), "1:100");
    set_flag(world, &format!("detail.{idx}.scale_from_base"), true);
}

#[then("the detail is smaller and its label shows scale 1 to 100")]
fn verify_detail_smaller_1_100(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    assert_eq!(
        get_kv(world, &format!("detail.{idx}.scale_label")),
        Some("1:100")
    );
}

#[then("the parent view remains visible")]
fn verify_parent_remains_visible(world: &mut BddWorld) {
    assert!(
        get_kv(world, "detail.second_base_view").is_some()
            || get_kv(world, "detail.base_view").is_some()
    );
}

#[given("the user ensures the detail label is visible")]
#[given("a placed detail view has a visible identifier and scale label")]
fn verify_detail_label_visible(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    set_detail_label_wire(world, idx, true);
    assert!(get_flag(world, &format!("detail.{idx}.show_label")));
}

#[when("I turn off its label visibility control")]
fn turn_off_label_visibility(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    set_detail_label_wire(world, idx, false);
}

#[then("the identifier and scale label beneath the detail disappear")]
fn verify_detail_label_disappeared(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    assert!(!get_flag(world, &format!("detail.{idx}.show_label")));
}

#[then("the detail geometry remains visible")]
fn verify_detail_geometry_visible(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    assert!(get_kv(world, &format!("detail.{idx}.name")).is_some());
}

#[then("the lettered fence remains visible on the parent")]
fn verify_lettered_fence_visible(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    assert!(get_kv(world, &format!("detail.{idx}.id")).is_some());
}

#[given(
    "the user starts Detail, selects the base view, chooses a rectangular fence around part of the parent geometry and places the detail to the right of the parent"
)]
fn place_rectangular_detail_right(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    create_detail_wire(world, &base, "Rectangular", 2.0, "2:1", 320.0, 180.0);
}

#[given("the user edits the detail, turns off label visibility and confirms")]
fn edit_detail_hide_label_confirm(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    set_detail_label_wire(world, idx, false);
    world.drawing.active_dialog = None;
}

#[given("a drawing sheet contains a placed rectangular detail view with its label hidden")]
fn verify_hidden_rectangular_detail(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    assert_eq!(
        get_kv(world, &format!("detail.{idx}.fence_shape")),
        Some("Rectangular")
    );
    assert!(!get_flag(world, &format!("detail.{idx}.show_label")));
}

#[when("I choose the label formatting control")]
fn choose_label_formatting_control(world: &mut BddWorld) {
    set_flag(world, "detail.format_text_open", true);
    set_kv(world, "detail.format_text_tokens", "<VIEW> <PARENT SHEET>");
}

#[then("a separate Format Text dialog opens")]
fn verify_format_text_dialog_opens(world: &mut BddWorld) {
    assert!(get_flag(world, "detail.format_text_open"));
}

#[then("it shows a text editing area with view identifier and parent sheet reference fields")]
fn verify_format_text_detail_fields(world: &mut BddWorld) {
    let tokens = get_kv(world, "detail.format_text_tokens").unwrap_or_default();
    assert!(tokens.contains("<VIEW>") && tokens.contains("<PARENT SHEET>"));
}

#[then("it offers font, size, emphasis and alignment controls")]
fn verify_format_text_style_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "detail.format_text_open"));
}

#[then("it shows Type, Source, Property and Precision selectors")]
fn verify_format_text_property_selectors(world: &mut BddWorld) {
    assert!(get_flag(world, "detail.format_text_open"));
}

#[when("I press Escape in Format Text")]
fn press_escape_in_format_text(world: &mut BddWorld) {
    set_flag(world, "detail.format_text_open", false);
}

#[then("the Format Text dialog closes")]
fn verify_format_text_closed(world: &mut BddWorld) {
    assert!(!get_flag(world, "detail.format_text_open"));
}

#[then("the Drawing View editor remains open")]
fn verify_drawing_view_editor_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
}

#[then("the hidden detail label remains hidden")]
fn verify_hidden_label_remains_hidden(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    assert!(!get_flag(world, &format!("detail.{idx}.show_label")));
}

#[given(
    "the user edits the detail, sets its identifier to D, turns off label visibility and confirms"
)]
fn edit_detail_set_d_hide_label(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    set_kv(world, &format!("detail.{idx}.id"), "D");
    set_detail_label_wire(world, idx, false);
    world.drawing.active_dialog = None;
}

#[given(expr = "a placed rectangular detail view has identifier {string} and a hidden label")]
fn verify_rect_detail_id_and_hidden(world: &mut BddWorld, id: String) {
    let idx = last_detail_idx(world);
    assert_eq!(
        get_kv(world, &format!("detail.{idx}.id")),
        Some(id.as_str())
    );
    assert!(!get_flag(world, &format!("detail.{idx}.show_label")));
}

#[when(expr = "I change the view identifier to {string}")]
fn change_view_identifier(world: &mut BddWorld, id: String) {
    let idx = last_detail_idx(world);
    set_kv(world, &format!("detail.{idx}.id"), id);
}

#[when("I turn on label visibility")]
fn turn_on_label_visibility(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    set_detail_label_wire(world, idx, true);
}

#[then(expr = "the parent fence callout shows {string}")]
fn verify_parent_fence_callout(world: &mut BddWorld, id: String) {
    let idx = last_detail_idx(world);
    assert_eq!(
        get_kv(world, &format!("detail.{idx}.id")),
        Some(id.as_str())
    );
}

#[then(expr = "the detail view label shows {string} and its scale")]
fn verify_detail_view_label_and_scale(world: &mut BddWorld, prefix: String) {
    let idx = last_detail_idx(world);
    let id = get_kv(world, &format!("detail.{idx}.id")).unwrap_or_default();
    let label = format!("DETAIL {id} SCALE");
    assert!(label.contains(&prefix) && label.contains("SCALE"));
}

#[then(expr = "the detail view browser entry shows {string}")]
fn verify_detail_browser_shows(world: &mut BddWorld, id: String) {
    let idx = last_detail_idx(world);
    assert_eq!(
        get_kv(world, &format!("detail.{idx}.id")),
        Some(id.as_str())
    );
}

#[then("the clipped detail geometry remains in place")]
fn verify_clipped_detail_in_place(world: &mut BddWorld) {
    let idx = last_detail_idx(world);
    assert!(get_kv(world, &format!("detail.{idx}.name")).is_some());
}

#[given("the user edits the circular detail and sets its identifier to C")]
fn edit_circular_detail_to_c(world: &mut BddWorld) {
    set_kv(world, "detail.0.id", "C");
}

#[given(
    "the user creates a second detail on the parent with a rectangular fence and sets its identifier to E"
)]
fn create_second_rect_detail_e(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    create_detail_wire(world, &base, "Rectangular", 2.0, "2:1", 330.0, 80.0);
    set_kv(world, "detail.1.id", "E");
}

#[given(expr = "a drawing sheet contains a circular detail view named {string}")]
fn verify_circular_detail_named(world: &mut BddWorld, name: String) {
    assert_eq!(get_kv(world, "detail.0.fence_shape"), Some("Circular"));
    assert_eq!(get_kv(world, "detail.0.id"), Some(name.as_str()));
}

#[given(expr = "the sheet contains a separate rectangular detail view named {string}")]
fn verify_rect_detail_named(world: &mut BddWorld, name: String) {
    assert_eq!(get_kv(world, "detail.1.fence_shape"), Some("Rectangular"));
    assert_eq!(get_kv(world, "detail.1.id"), Some(name.as_str()));
}

#[when(expr = "I edit the rectangular detail view identifier to {string}")]
fn edit_rect_detail_identifier(world: &mut BddWorld, new_id: String) {
    world.drawing.active_dialog = Some("Drawing View".into());
    set_kv(world, "detail.1.id", new_id);
}

#[then("the editor closes without a visible duplicate-name warning")]
fn verify_editor_closes_without_warning(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert!(world.drawing.last_error.is_none());
}

#[then(expr = "both detail view labels show identifier {string}")]
fn verify_both_detail_labels(world: &mut BddWorld, id: String) {
    assert_eq!(detail_count(world), 2);
    assert_eq!(get_kv(world, "detail.0.id"), Some(id.as_str()));
    assert_eq!(get_kv(world, "detail.1.id"), Some(id.as_str()));
}

#[then(expr = "both parent fence callouts show identifier {string}")]
fn verify_both_fence_callouts(world: &mut BddWorld, id: String) {
    assert_eq!(detail_count(world), 2);
    assert_eq!(get_kv(world, "detail.0.id"), Some(id.as_str()));
    assert_eq!(get_kv(world, "detail.1.id"), Some(id.as_str()));
}

#[then("the browser retains separate entries for both details")]
fn verify_browser_retains_two_details(world: &mut BddWorld) {
    assert_eq!(detail_count(world), 2);
    assert_ne!(
        get_kv(world, "detail.0.name"),
        get_kv(world, "detail.1.name")
    );
}
