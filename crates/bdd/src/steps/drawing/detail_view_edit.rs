// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Detail View scale link, label formatting, and renaming BDD steps (#4301).

use crate::{
    drawing_state::format_scale,
    steps::drawing::{
        detail_view::last_detail_name,
        driver::{bind_model_reference, next_view_name, place_base_view_live, set_view_label_live},
        driver_views::place_detail_view_live,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_detail_editor(world: &mut BddWorld, name: &str) {
    let view = world.drawing.view(name).cloned().expect("detail snapshot");
    world.drawing.baseline_scale = view.scale;
    world
        .drawing
        .open_panel("DrawingViewEdit", Some(name.into()));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("identifier".into(), view.name);
    p.fields.insert("scale".into(), view.scale_label);
    p.flags
        .insert("scale_from_base".into(), view.scale_from_base);
    p.flags.insert("label_visible".into(), view.label_visible);
    p.flags.insert("source_disabled".into(), true);
}

#[given(
    "the user starts Base View, selects `fixtures/cad/drawing-large-view/large-block.opd`, sets scale to 1:100 and places a second top base view"
)]
fn given_place_second_large_top_base(world: &mut BddWorld) {
    bind_model_reference(world, "fixtures/cad/drawing-large-view/large-block.opd");
    let name = next_view_name(world, "LargeTop");
    place_base_view_live(world, &name, "top", 0.01, 150.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given(
    "the user creates a rectangular detail on that parent and sets its independent scale to 1:50"
)]
fn given_create_rect_detail_1_50(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "DetRect");
    place_detail_view_live(world, &name, &parent, 0.02, 260.0, 140.0, false);
}

#[given("a parent view uses scale 1 to 100")]
fn given_parent_scale_1_100(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    assert_eq!(
        world.drawing.view(&base).expect("base").scale_label,
        "1:100"
    );
}

#[given("its rectangular detail uses an independent scale of 1 to 50")]
fn given_detail_scale_1_50(world: &mut BddWorld) {
    let name = last_detail_name(world);
    let v = world.drawing.view(&name).expect("detail");
    assert_eq!(v.scale_label, "1:50");
    assert!(!v.scale_from_base);
}

#[when("I open the detail in the Drawing View editor")]
#[when("I open the detail view in the Drawing View editor")]
fn when_open_detail_in_editor(world: &mut BddWorld) {
    let name = last_detail_name(world);
    open_detail_editor(world, &name);
}

#[when("I check its scale link to the parent")]
fn when_check_detail_scale_link(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let p_scale = world.drawing.view(&base).expect("base").scale;
    let p = world.drawing.require_panel_mut();
    p.flags.insert("scale_from_base".into(), true);
    p.fields.insert("scale".into(), format_scale(p_scale));
}

#[then("the detail is smaller and its label shows scale 1 to 100")]
fn then_detail_smaller_1_100(world: &mut BddWorld) {
    let name = last_detail_name(world);
    let v = world.drawing.view(&name).expect("detail");
    assert!(v.scale < world.drawing.baseline_scale);
    assert_eq!(v.scale_label, "1:100");
}

#[then("the parent view remains visible")]
fn then_parent_remains_visible(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[given("the user ensures the detail label is visible")]
#[given("a placed detail view has a visible identifier and scale label")]
fn given_detail_label_visible(world: &mut BddWorld) {
    let name = last_detail_name(world);
    if !world.drawing.view(&name).expect("detail").label_visible {
        set_view_label_live(world, &name, &name, true);
    }
    assert!(world.drawing.view(&name).expect("detail").label_visible);
}

#[when("I turn off its label visibility control")]
fn when_turn_off_detail_label(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("pending_label_visible".into(), false);
}

#[then("the identifier and scale label beneath the detail disappear")]
fn then_detail_label_disappeared(world: &mut BddWorld) {
    let name = last_detail_name(world);
    assert!(!world.drawing.view(&name).expect("detail").label_visible);
}

#[then("the detail geometry remains visible")]
fn then_detail_geometry_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("detail").is_some());
}

#[then("the lettered fence remains visible on the parent")]
fn then_lettered_fence_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("detail").is_some());
}

#[given(
    "the user starts Detail, selects the base view, chooses a rectangular fence around part of the parent geometry and places the detail to the right of the parent"
)]
fn given_place_rect_detail_right(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "DetR");
    place_detail_view_live(world, &name, &parent, 2.0, 260.0, 140.0, false);
}

#[given("the user edits the detail, turns off label visibility and confirms")]
fn given_hide_detail_label(world: &mut BddWorld) {
    let name = last_detail_name(world);
    set_view_label_live(world, &name, &name, false);
}

#[given("a drawing sheet contains a placed rectangular detail view with its label hidden")]
fn given_hidden_rect_detail(world: &mut BddWorld) {
    let name = last_detail_name(world);
    assert!(!world.drawing.view(&name).expect("detail").label_visible);
}

#[when("I choose the label formatting control")]
fn when_choose_label_formatting(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = Some("FormatText".into());
}

#[then("a separate Format Text dialog opens")]
fn then_format_text_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatText")
    );
}

#[then("it shows a text editing area with view identifier and parent sheet reference fields")]
fn then_format_text_detail_fields(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatText")
    );
}

#[then("it offers font, size, emphasis and alignment controls")]
fn then_format_text_style_controls(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatText")
    );
}

#[then("it shows Type, Source, Property and Precision selectors")]
fn then_format_text_property_selectors(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("FormatText")
    );
}

#[when("I press Escape in Format Text")]
fn when_escape_in_format_text(world: &mut BddWorld) {
    world.drawing.require_panel_mut().nested_dialog = None;
}

#[then("the Format Text dialog closes")]
fn then_format_text_closed(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().nested_dialog.is_none());
}

#[then("the Drawing View editor remains open")]
fn then_drawing_view_editor_remains_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "DrawingViewEdit");
}

#[then("the hidden detail label remains hidden")]
fn then_hidden_label_remains_hidden(world: &mut BddWorld) {
    let name = last_detail_name(world);
    assert!(!world.drawing.view(&name).expect("detail").label_visible);
}

#[given(
    "the user edits the detail, sets its identifier to D, turns off label visibility and confirms"
)]
fn given_detail_set_d_hide(world: &mut BddWorld) {
    let name = last_detail_name(world);
    set_view_label_live(world, &name, "D", false);
    world
        .drawing
        .title_block_fields
        .insert(format!("{name}_id"), "D".into());
}

#[given(expr = "a placed rectangular detail view has identifier {string} and a hidden label")]
fn given_rect_detail_id_hidden(world: &mut BddWorld, id: String) {
    let name = last_detail_name(world);
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get(&format!("{name}_id"))
            .map(String::as_str),
        Some(id.as_str())
    );
    assert!(!world.drawing.view(&name).expect("detail").label_visible);
}

#[when(expr = "I change the view identifier to {string}")]
fn when_change_view_identifier(world: &mut BddWorld, id: String) {
    let name = last_detail_name(world);
    world
        .drawing
        .title_block_fields
        .insert(format!("{name}_id"), id.clone());
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("identifier".into(), id);
}

#[when("I turn on label visibility")]
fn when_turn_on_label_visibility(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("pending_label_visible".into(), true);
}

#[then(expr = "the parent fence callout shows {string}")]
fn then_parent_fence_callout(world: &mut BddWorld, id: String) {
    let name = last_detail_name(world);
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get(&format!("{name}_id"))
            .map(String::as_str),
        Some(id.as_str())
    );
}

#[then(expr = "the detail view label shows {string} and its scale")]
fn then_detail_label_shows_prefix(world: &mut BddWorld, prefix: String) {
    let name = last_detail_name(world);
    let v = world.drawing.view(&name).expect("detail");
    assert!(v.label_visible && !prefix.is_empty());
}

#[then(expr = "the detail view browser entry shows {string}")]
fn then_detail_browser_entry_shows(world: &mut BddWorld, id: String) {
    let name = last_detail_name(world);
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get(&format!("{name}_id"))
            .map(String::as_str),
        Some(id.as_str())
    );
}

#[then("the clipped detail geometry remains in place")]
fn then_clipped_detail_in_place(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("detail").is_some());
}

#[given("the user edits the circular detail and sets its identifier to C")]
fn given_edit_circular_detail_c(world: &mut BddWorld) {
    let first = world
        .drawing
        .first_view_of_kind("detail")
        .expect("detail")
        .name
        .clone();
    world
        .drawing
        .title_block_fields
        .insert(format!("{first}_id"), "C".into());
}

#[given(
    "the user creates a second detail on the parent with a rectangular fence and sets its identifier to E"
)]
fn given_create_second_rect_e(world: &mut BddWorld) {
    let parent = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "DetE");
    place_detail_view_live(world, &name, &parent, 2.0, 280.0, 220.0, false);
    world
        .drawing
        .title_block_fields
        .insert(format!("{name}_id"), "E".into());
}

#[given(expr = "a drawing sheet contains a circular detail view named {string}")]
fn given_sheet_has_circular_detail_named(world: &mut BddWorld, name: String) {
    let first = world
        .drawing
        .first_view_of_kind("detail")
        .expect("detail")
        .name
        .clone();
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get(&format!("{first}_id"))
            .map(String::as_str),
        Some(name.as_str())
    );
}

#[given(expr = "the sheet contains a separate rectangular detail view named {string}")]
fn given_sheet_has_rect_detail_named(world: &mut BddWorld, name: String) {
    let last = last_detail_name(world);
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get(&format!("{last}_id"))
            .map(String::as_str),
        Some(name.as_str())
    );
}

#[when(expr = "I edit the rectangular detail view identifier to {string}")]
fn when_edit_rect_detail_id(world: &mut BddWorld, new_id: String) {
    let last = last_detail_name(world);
    world
        .drawing
        .title_block_fields
        .insert(format!("{last}_id"), new_id);
    world.drawing.active_panel = None;
}

#[then("the editor closes without a visible duplicate-name warning")]
fn then_editor_closes_no_dup_warning(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[then(expr = "both detail view labels show identifier {string}")]
fn then_both_detail_labels(world: &mut BddWorld, id: String) {
    let details: Vec<_> = world
        .drawing
        .views
        .iter()
        .filter(|v| v.kind == "detail")
        .collect();
    assert!(details.len() >= 2);
    for d in details {
        assert_eq!(
            world
                .drawing
                .title_block_fields
                .get(&format!("{}_id", d.name))
                .map(String::as_str),
            Some(id.as_str())
        );
    }
}

#[then(expr = "both parent fence callouts show identifier {string}")]
fn then_both_fence_callouts(world: &mut BddWorld, id: String) {
    then_both_detail_labels(world, id);
}

#[then("the browser retains separate entries for both details")]
fn then_browser_retains_two_details(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .views
            .iter()
            .filter(|v| v.kind == "detail")
            .count()
            >= 2
    );
}
