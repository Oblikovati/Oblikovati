// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/auxiliary-view/auxiliary-view.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{DRAWING_VIEW_AUXILIARY, FROM_BASE_VIEW_STYLE};

mod helpers;
mod scale_steps;
use helpers::*;

#[given(expr = "the user places a Front base view of `{word}` on the sheet")]
fn place_front_base_of_fixture(world: &mut ApplicationWorld, relative: String) {
    place_base_view_from_fixture(world, &relative, None);
}

#[given("the parent view has a visible straight model edge")]
fn verify_parent_has_straight_edge(world: &mut ApplicationWorld) {
    let parent = target_parent_name(world);
    let _ = parent_straight_edge_pixels(world, &parent);
}

#[when("I start Auxiliary from Place Views")]
fn when_start_auxiliary(world: &mut ApplicationWorld) {
    start_auxiliary(world);
}

#[then("the software prompts me to select a view")]
fn verify_prompt_select_view(world: &mut ApplicationWorld) {
    world.expect_text("Select a parent view");
}

#[when("I select the parent view")]
fn when_select_parent_view(world: &mut ApplicationWorld) {
    select_parent_view(world);
}

#[then("the Auxiliary View form opens with view identifier, scale, label and style controls")]
fn verify_auxiliary_form_controls(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Auxiliary View").is_some(),
        "expected Auxiliary View form open"
    );
    world.expect_text("View Identifier");
    world.expect_text("Scale");
    world.expect_text("Toggle Label Visibility");
    world.expect_text("Style");
}

#[then("the software prompts me to select a linear model edge for view orientation")]
fn verify_prompt_select_edge(world: &mut ApplicationWorld) {
    world.expect_text("Select a linear model edge for view orientation");
}

#[when("I select a straight edge of the parent view")]
fn when_select_straight_edge(world: &mut ApplicationWorld) {
    select_parent_straight_edge(world);
}

#[then("an auxiliary view preview and an alignment guide appear")]
fn verify_auxiliary_preview_and_guide(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    assert!(
        proj.lines.iter().any(|l| l.preview),
        "expected auxiliary preview lines on sheet"
    );
    assert!(
        proj.auxiliary_guide.is_some(),
        "expected auxiliary alignment guide on sheet"
    );
}

#[then("the software prompts me to select the view location")]
fn verify_prompt_select_location(world: &mut ApplicationWorld) {
    world.expect_text("Select the view location");
}

#[when("I click a location to the left of the sheet")]
fn click_left_location(world: &mut ApplicationWorld) {
    click_auxiliary_location_side(world, false);
}

#[then("the form closes and the auxiliary view is placed at that location")]
fn verify_auxiliary_placed_left(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Auxiliary View").is_none(),
        "expected Auxiliary View form closed after placement"
    );
    let aux_name = latest_auxiliary_name(world);
    let parent_name = target_parent_name(world);
    let aux_center = view_center_mm(world, &aux_name);
    let parent_center = view_center_mm(world, &parent_name);
    assert!(
        aux_center[0] < parent_center[0],
        "expected auxiliary view ({aux_center:?}) to be placed to the left of parent ({parent_center:?})"
    );
}

#[then("a child view entry appears beneath the parent in the drawing browser")]
fn verify_auxiliary_browser_child(world: &mut ApplicationWorld) {
    let aux_name = latest_auxiliary_name(world);
    let parent_name = target_parent_name(world);
    world.expect_text(&parent_name);
    world.expect_text(&aux_name);
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let aux = sheet
        .views
        .iter()
        .find(|v| v.name == aux_name && v.kind == DRAWING_VIEW_AUXILIARY)
        .expect("placed auxiliary view definition");
    assert_eq!(aux.parent_view.as_deref(), Some(parent_name.as_str()));
}

#[given(
    "the user starts Auxiliary, selects the parent view and a straight edge, and places the auxiliary view to the right of the parent"
)]
fn given_place_auxiliary_right(world: &mut ApplicationWorld) {
    place_auxiliary_to_side(world, true);
}

#[given("the sheet contains a placed auxiliary view")]
#[given("the drawing contains an existing auxiliary view")]
fn verify_placed_auxiliary_exists(world: &mut ApplicationWorld) {
    assert_eq!(count_auxiliary_views(world), 1);
}

#[when("I double-click the auxiliary view")]
#[when("I open the auxiliary view in the Drawing View editor")]
fn double_click_auxiliary_view(world: &mut ApplicationWorld) {
    let aux_name = latest_auxiliary_name(world);
    let proj = active_projection(world);
    if let Some(bounds) = proj.view_bounds_mm.get(&aux_name) {
        world
            .observed_counts
            .push((bounds_span_mm(*bounds) * 1000.) as usize);
    }
    let center = view_center_pixels(world, &aux_name);
    double_click_wayland(world, center);
    world.pump(Vec::new());
}

#[then("the Drawing View editor opens with its identifier and scale")]
fn verify_editor_opens_with_id_and_scale(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing View").is_some(),
        "expected Drawing View editor open"
    );
    world.expect_text("View Identifier");
    world.expect_text("Scale");
}

#[then("parent-linked style and scale controls are checked")]
fn verify_parent_linked_controls_checked(world: &mut ApplicationWorld) {
    world.expect_text("Scale from Base");
    world.expect_text("Style from Base");
    let aux_name = latest_auxiliary_name(world);
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let aux = sheet
        .views
        .iter()
        .find(|v| v.name == aux_name)
        .expect("auxiliary view");
    assert!(aux.scale_from_base());
    assert_eq!(aux.style, FROM_BASE_VIEW_STYLE);
}

#[given("the user starts another Auxiliary, selects the parent view and a straight edge")]
fn given_start_another_aux_and_pick_edge(world: &mut ApplicationWorld) {
    start_auxiliary(world);
    select_parent_view(world);
    select_parent_straight_edge(world);
}

#[given("I have started another auxiliary view from the parent")]
#[given("I have selected a straight model edge")]
fn verify_second_aux_edge_selected(_world: &mut ApplicationWorld) {
    assert!(window_geometry("Auxiliary View").is_some());
}

#[given("the pending auxiliary view preview is awaiting a location")]
fn verify_pending_aux_preview(world: &mut ApplicationWorld) {
    verify_auxiliary_preview_and_guide(world);
    world.expect_text("Select the view location");
}

#[then("the preview and Auxiliary View form disappear")]
fn verify_preview_and_aux_form_gone(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Auxiliary View").is_none(),
        "expected Auxiliary View form closed after Escape"
    );
    let proj = active_projection(world);
    assert!(
        !proj.lines.iter().any(|l| l.preview),
        "expected preview lines cleared"
    );
    assert!(
        proj.auxiliary_guide.is_none(),
        "expected alignment guide cleared"
    );
}

#[then("no additional auxiliary view is placed")]
fn verify_no_additional_aux(world: &mut ApplicationWorld) {
    assert_eq!(count_auxiliary_views(world), 1);
}

#[then("the existing auxiliary view remains visible")]
fn verify_existing_aux_visible(world: &mut ApplicationWorld) {
    let aux_name = latest_auxiliary_name(world);
    let proj = active_projection(world);
    assert!(
        proj.view_bounds_mm.contains_key(&aux_name),
        "expected existing auxiliary view {aux_name:?} to remain visible"
    );
}

#[given("the user starts another Auxiliary and selects the parent view")]
fn given_start_another_aux_select_parent(world: &mut ApplicationWorld) {
    start_auxiliary(world);
    select_parent_view(world);
}

#[given("I have started another auxiliary view and selected its parent view")]
fn verify_second_aux_parent_selected(_world: &mut ApplicationWorld) {
    assert!(window_geometry("Auxiliary View").is_some());
}

#[given("the Auxiliary View form is prompting for a linear model edge")]
fn verify_aux_prompting_for_edge(world: &mut ApplicationWorld) {
    world.expect_text("Select a linear model edge for view orientation");
}

#[when("I choose Cancel in the form")]
fn choose_cancel_in_aux_form(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Auxiliary View", "Cancel");
    world.pump(Vec::new());
}

#[then("the form closes")]
fn verify_aux_form_closes(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Auxiliary View").is_none()
            && window_geometry("Detail View").is_none()
            && window_geometry("Break Out").is_none()
            && window_geometry("Slice").is_none()
            && window_geometry("Overlay View").is_none(),
        "expected Auxiliary View / Detail View / Break Out / Slice / Overlay View form closed"
    );
}
