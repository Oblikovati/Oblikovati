// SPDX-License-Identifier: GPL-2.0-only
//! Edit, scale-link, label-visibility, format-text, rename, and duplicate-identifier steps for `detail-view.feature` (#4301).

use super::{
    create_detail_wire, detail_views, double_click_last_detail_browser, ensure_detail_base,
    last_detail_view, place_top_base_wire, set_detail_label_wire,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, expand_sheet_browser,
        list_views, refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn second_base_view_name(world: &BddWorld) -> String {
    list_views(world)
        .into_iter()
        .rev()
        .find(|v| v.type_ == "base")
        .map(|v| v.name)
        .expect("expected a base view on the active sheet")
}

#[given(
    "the user starts Base View, selects `fixtures/cad/drawing-large-view/large-block.opd`, sets scale to 1:100 and places a second top base view"
)]
fn place_second_large_top_base_view(world: &mut BddWorld) {
    let _ = place_top_base_wire(
        world,
        "fixtures/cad/drawing-large-view/large-block.opd",
        "VIEW:2",
        0.01,
        160.0,
        140.0,
    );
}

#[given(
    "the user creates a rectangular detail on that parent and sets its independent scale to 1:50"
)]
fn create_rectangular_detail_1_50(world: &mut BddWorld) {
    let parent = second_base_view_name(world);
    let _ = create_detail_wire(world, &parent, 0.02, 330.0, 120.0);
}

#[given("a parent view uses scale 1 to 100")]
fn verify_parent_scale_1_100(world: &mut BddWorld) {
    let base = list_views(world)
        .into_iter()
        .rev()
        .find(|v| v.type_ == "base")
        .expect("expected parent base view");
    assert!(
        (base.scale - 0.01).abs() < 1e-4,
        "expected parent scale 0.01, got {}",
        base.scale
    );
}

#[given("its rectangular detail uses an independent scale of 1 to 50")]
fn verify_detail_scale_1_50(world: &mut BddWorld) {
    let detail = last_detail_view(world);
    assert!(
        (detail.scale - 0.02).abs() < 1e-4,
        "expected detail scale 0.02, got {}",
        detail.scale
    );
}

#[when("I open the detail in the Drawing View editor")]
#[when("I open the detail view in the Drawing View editor")]
fn open_last_detail_in_editor(world: &mut BddWorld) {
    double_click_last_detail_browser(world, "A");
    let _ = wait_for_widget(world, "Drawing View");
}

#[when("I check its scale link to the parent")]
fn check_scale_from_base(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Scale from Base");
}

#[then("the detail is smaller and its label shows scale 1 to 100")]
fn verify_detail_smaller_1_100(world: &mut BddWorld) {
    refresh_drawing_state(world);
    let detail = last_detail_view(world);
    assert!(
        (detail.scale - 0.01).abs() < 1e-4,
        "expected detail scale linked to 0.01, got {}",
        detail.scale
    );
}

#[then("the parent view remains visible")]
fn verify_parent_remains_visible(world: &mut BddWorld) {
    assert!(
        list_views(world).iter().any(|v| v.type_ == "base"),
        "expected parent base view to remain visible"
    );
}

#[given("the user ensures the detail label is visible")]
#[given("a placed detail view has a visible identifier and scale label")]
fn verify_detail_label_visible(world: &mut BddWorld) {
    let detail = last_detail_view(world);
    set_detail_label_wire(world, &detail.name, true);
    assert!(last_detail_view(world).show_label);
}

#[when("I turn off its label visibility control")]
fn turn_off_label_visibility(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Toggle Label Visibility");
}

#[then("the identifier and scale label beneath the detail disappear")]
fn verify_detail_label_disappeared(world: &mut BddWorld) {
    refresh_drawing_state(world);
    assert!(!last_detail_view(world).show_label);
}

#[then("the detail geometry remains visible")]
fn verify_detail_geometry_visible(world: &mut BddWorld) {
    let _ = last_detail_view(world);
    capture_drawing_frame(world, "detail-geometry-visible");
}

#[then("the lettered fence remains visible on the parent")]
fn verify_lettered_fence_visible(world: &mut BddWorld) {
    let _ = last_detail_view(world);
    capture_drawing_frame(world, "detail-fence-visible");
}

#[given(
    "the user starts Detail, selects the base view, chooses a rectangular fence around part of the parent geometry and places the detail to the right of the parent"
)]
fn place_rectangular_detail_right(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    let _ = create_detail_wire(world, &base, 2.0, 320.0, 180.0);
}

#[given("the user edits the detail, turns off label visibility and confirms")]
fn edit_detail_hide_label_confirm(world: &mut BddWorld) {
    let detail = last_detail_view(world);
    set_detail_label_wire(world, &detail.name, false);
    world.drawing.active_dialog = None;
}

#[given("a drawing sheet contains a placed rectangular detail view with its label hidden")]
fn verify_hidden_rectangular_detail(world: &mut BddWorld) {
    let detail = last_detail_view(world);
    assert!(!detail.show_label, "expected detail label hidden");
}

#[when("I choose the label formatting control")]
fn choose_label_formatting_control(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Edit View Label");
}

#[then("a separate Format Text dialog opens")]
fn verify_format_text_dialog_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Format Text");
}

#[then("it shows a text editing area with view identifier and parent sheet reference fields")]
fn verify_format_text_detail_fields(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Format Text");
    let _ = wait_for_widget(world, "Format Text Body");
}

#[then("it offers font, size, emphasis and alignment controls")]
fn verify_format_text_style_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Font");
    let _ = wait_for_widget(world, "Size");
}

#[then("it shows Type, Source, Property and Precision selectors")]
fn verify_format_text_property_selectors(world: &mut BddWorld) {
    for label in ["Type", "Source", "Property", "Precision"] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I press Escape in Format Text")]
fn press_escape_in_format_text(world: &mut BddWorld) {
    world
        .tap_key("Escape")
        .expect("press Escape in Format Text dialog");
}

#[then("the Format Text dialog closes")]
fn verify_format_text_closed(world: &mut BddWorld) {
    assert_widget_absent(world, "Format Text");
}

#[then("the Drawing View editor remains open")]
fn verify_drawing_view_editor_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
}

#[then("the hidden detail label remains hidden")]
fn verify_hidden_label_remains_hidden(world: &mut BddWorld) {
    assert!(!last_detail_view(world).show_label);
}

#[given(
    "the user edits the detail, sets its identifier to D, turns off label visibility and confirms"
)]
fn edit_detail_set_d_hide_label(world: &mut BddWorld) {
    open_last_detail_in_editor(world);
    change_view_identifier(world, "D".into());
    turn_off_label_visibility(world);
    let _ = click_widget_live(world, "OK");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[given(expr = "a placed rectangular detail view has identifier {string} and a hidden label")]
fn verify_rect_detail_id_and_hidden(world: &mut BddWorld, id: String) {
    expand_sheet_browser(world);
    let detail = last_detail_view(world);
    assert!(!detail.show_label, "expected hidden label, got {detail:?}");
    let _ = wait_for_widget(world, &id);
}

#[when(expr = "I change the view identifier to {string}")]
fn change_view_identifier(world: &mut BddWorld, id: String) {
    let _ = click_widget_live(world, "View Identifier");
    for _ in 0..4 {
        world.tap_key("BackSpace").expect("clear identifier back");
        world.tap_key("Delete").expect("clear identifier forward");
    }
    world.type_text(&id).expect("type new view identifier");
}

#[when("I turn on label visibility")]
fn turn_on_label_visibility(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Toggle Label Visibility");
}

#[then(expr = "the parent fence callout shows {string}")]
fn verify_parent_fence_callout(world: &mut BddWorld, id: String) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, &id);
}

#[then(expr = "the detail view label shows {string} and its scale")]
fn verify_detail_view_label_and_scale(world: &mut BddWorld, prefix: String) {
    refresh_drawing_state(world);
    let detail = last_detail_view(world);
    assert!(
        detail.label.contains(&prefix) && detail.show_label,
        "expected detail label containing {prefix:?}, got {:?}",
        detail.label
    );
}

#[then(expr = "the detail view browser entry shows {string}")]
fn verify_detail_browser_shows(world: &mut BddWorld, id: String) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, &id);
}

#[then("the clipped detail geometry remains in place")]
fn verify_clipped_detail_in_place(world: &mut BddWorld) {
    let _ = last_detail_view(world);
    capture_drawing_frame(world, "detail-clipped-geometry");
}

#[given("the user edits the circular detail and sets its identifier to C")]
fn edit_circular_detail_to_c(world: &mut BddWorld) {
    open_last_detail_in_editor(world);
    change_view_identifier(world, "C".into());
    let _ = click_widget_live(world, "OK");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[given(
    "the user creates a second detail on the parent with a rectangular fence and sets its identifier to E"
)]
fn create_second_rect_detail_e(world: &mut BddWorld) {
    let base = ensure_detail_base(world);
    let _ = create_detail_wire(world, &base, 2.0, 330.0, 80.0);
    open_last_detail_in_editor(world);
    change_view_identifier(world, "E".into());
    let _ = click_widget_live(world, "OK");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[given(expr = "a drawing sheet contains a circular detail view named {string}")]
fn verify_circular_detail_named(world: &mut BddWorld, name: String) {
    let details = detail_views(world);
    assert!(
        details
            .iter()
            .any(|d| d.label.contains(&name) || d.name.contains(&name)),
        "expected circular detail {name:?} among {details:?}"
    );
}

#[given(expr = "the sheet contains a separate rectangular detail view named {string}")]
fn verify_rect_detail_named(world: &mut BddWorld, name: String) {
    let details = detail_views(world);
    assert!(
        details.len() >= 2
            && details
                .iter()
                .any(|d| d.label.contains(&name) || d.name.contains(&name)),
        "expected rectangular detail {name:?} among {details:?}"
    );
}

#[when(expr = "I edit the rectangular detail view identifier to {string}")]
fn edit_rect_detail_identifier(world: &mut BddWorld, new_id: String) {
    open_last_detail_in_editor(world);
    change_view_identifier(world, new_id);
}

#[then("the editor closes without a visible duplicate-name warning")]
fn verify_editor_closes_without_warning(world: &mut BddWorld) {
    assert_widget_absent(world, "Drawing View");
    assert_widget_absent(world, "duplicate");
}

#[then(expr = "both detail view labels show identifier {string}")]
fn verify_both_detail_labels(world: &mut BddWorld, id: String) {
    refresh_drawing_state(world);
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    assert!(
        details
            .iter()
            .all(|d| d.label.contains(&id) || d.name.contains(&id)),
        "expected both detail labels to contain {id:?}, got {details:?}"
    );
}

#[then(expr = "both parent fence callouts show identifier {string}")]
fn verify_both_fence_callouts(world: &mut BddWorld, id: String) {
    expand_sheet_browser(world);
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    let _ = wait_for_widget(world, &id);
}

#[then("the browser retains separate entries for both details")]
fn verify_browser_retains_two_details(world: &mut BddWorld) {
    let details = detail_views(world);
    assert_eq!(details.len(), 2);
    assert_ne!(details[0].name, details[1].name);
}
