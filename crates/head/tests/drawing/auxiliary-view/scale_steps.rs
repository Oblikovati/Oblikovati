// SPDX-License-Identifier: GPL-2.0-only
//! Scale-linking and override BDD steps for `features/drawing/auxiliary-view/auxiliary-view.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};

#[given(
    expr = "the user starts Base View, selects `{word}`, sets scale to 1:100 and places a second Front base view"
)]
fn place_second_large_base_view(world: &mut ApplicationWorld, relative: String) {
    place_base_view_from_fixture(world, &relative, Some("1:100"));
}

#[given("the user uses that large-model view as the parent")]
fn verify_large_model_parent(world: &mut ApplicationWorld) {
    let parent = target_parent_name(world);
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet
        .views
        .iter()
        .find(|v| v.name == parent)
        .expect("large-model parent view");
    assert!((view.scale - 0.01).abs() < 1e-6);
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places a parent-linked auxiliary view"
)]
fn place_parent_linked_aux(world: &mut ApplicationWorld) {
    place_auxiliary_to_side(world, true);
}

#[given("a placed auxiliary view inherits its parent scale of 1 to 100")]
fn verify_aux_inherits_1_100(world: &mut ApplicationWorld) {
    let aux_name = latest_auxiliary_name(world);
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let aux = sheet
        .views
        .iter()
        .find(|v| v.name == aux_name)
        .expect("auxiliary view");
    assert!(aux.scale_from_base());
    assert!((aux.scale - 0.01).abs() < 1e-6);
    let proj = active_projection(world);
    let span = bounds_span_mm(*proj.view_bounds_mm.get(&aux_name).expect("aux bounds"));
    world.observed_counts.push((span * 1000.) as usize);
}

#[then("the scale field shows 1 to 100 and is disabled")]
#[then("the scale field changes to 1 to 100 and is disabled")]
fn verify_scale_1_100_disabled(world: &mut ApplicationWorld) {
    world.expect_text("1:100");
    click_label_in_window(world, "Drawing View", "1:100");
    world.pump(Vec::new());
    assert!(
        !world.frame.runs.iter().any(|r| r.text == "1:50"),
        "expected disabled Scale combo not to open dropdown"
    );
}

#[when("I clear the parent scale link")]
fn clear_parent_scale_link(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Scale from Base");
    world.pump(Vec::new());
}

#[then("the scale field becomes editable")]
fn verify_scale_editable(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "1:100");
    world.pump(Vec::new());
    world.expect_text("1:50");
    // Close the combo popup by clicking the current value so subsequent step opens it cleanly.
    click_text_wayland(world, "1:100");
    world.pump(Vec::new());
}

#[when("I set the scale to 1 to 50 and confirm")]
fn set_scale_1_50_and_confirm(world: &mut ApplicationWorld) {
    select_combo_item(world, "Drawing View", "1:100", "1:50");
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[then("the auxiliary view is twice its previous linear size")]
fn verify_aux_twice_size(world: &mut ApplicationWorld) {
    let before = world.observed_counts.pop().unwrap_or(0) as f64 / 1000.;
    let aux_name = latest_auxiliary_name(world);
    let proj = active_projection(world);
    let after = bounds_span_mm(*proj.view_bounds_mm.get(&aux_name).expect("aux bounds"));
    let ratio = after / before.max(1e-6);
    assert!(
        (ratio - 2.0).abs() < 0.08,
        "expected auxiliary size ratio ~2.0, got {ratio} (before={before}, after={after})"
    );
}

#[then("the parent view retains its 1 to 100 scale")]
fn verify_parent_retains_1_100(world: &mut ApplicationWorld) {
    let parent = target_parent_name(world);
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet
        .views
        .iter()
        .find(|v| v.name == parent)
        .expect("parent view");
    assert!((view.scale - 0.01).abs() < 1e-6);
}

#[given(
    "the user edits the auxiliary view, clears its scale link, sets scale to 1:50 and confirms"
)]
fn given_override_aux_scale_1_50(world: &mut ApplicationWorld) {
    let aux_name = latest_auxiliary_name(world);
    let center = view_center_pixels(world, &aux_name);
    double_click_wayland(world, center);
    world.pump(Vec::new());
    clear_parent_scale_link(world);
    set_scale_1_50_and_confirm(world);
}

#[given("a placed auxiliary view has an independent scale of 1 to 50")]
fn verify_aux_independent_1_50(world: &mut ApplicationWorld) {
    let aux_name = latest_auxiliary_name(world);
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let aux = sheet
        .views
        .iter()
        .find(|v| v.name == aux_name)
        .expect("auxiliary view");
    assert!(!aux.scale_from_base());
    assert!((aux.scale - 0.02).abs() < 1e-6);
}

#[given("its parent view scale is 1 to 100")]
fn verify_parent_is_1_100(world: &mut ApplicationWorld) {
    verify_parent_retains_1_100(world);
}

#[when("I enable the parent scale link")]
fn enable_parent_scale_link(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "Scale from Base");
    world.pump(Vec::new());
}

#[when("I confirm the editor")]
fn confirm_drawing_view_editor(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[then("the auxiliary view shrinks to its parent-linked size")]
#[then("the auxiliary view is half its previous linear size")]
fn verify_aux_half_size(world: &mut ApplicationWorld) {
    let before = world.observed_counts.pop().unwrap_or(0) as f64 / 1000.;
    let aux_name = latest_auxiliary_name(world);
    let proj = active_projection(world);
    let after = bounds_span_mm(*proj.view_bounds_mm.get(&aux_name).expect("aux bounds"));
    let ratio = after / before.max(1e-6);
    assert!(
        (ratio - 0.5).abs() < 0.08,
        "expected auxiliary size ratio ~0.5, got {ratio} (before={before}, after={after})"
    );
}

#[when("I change the parent view scale to 1 to 200 and confirm")]
fn change_parent_scale_to_1_200(world: &mut ApplicationWorld) {
    let parent = target_parent_name(world);
    let center = view_center_pixels(world, &parent);
    double_click_wayland(world, center);
    world.pump(Vec::new());
    select_combo_item(world, "Drawing View", "1:100", "1:200");
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

#[then("it remains linked to the parent scale")]
fn verify_aux_remains_linked(world: &mut ApplicationWorld) {
    let aux_name = latest_auxiliary_name(world);
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let aux = sheet
        .views
        .iter()
        .find(|v| v.name == aux_name)
        .expect("auxiliary view");
    assert!(aux.scale_from_base());
    assert!((aux.scale - 0.005).abs() < 1e-6);
}
