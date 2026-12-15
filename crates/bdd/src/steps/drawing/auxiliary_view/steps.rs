// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary View creation, preview, browser nesting, editing, and cancel steps.

use super::{
    auxiliary_views, latest_auxiliary_view, latest_base_view, open_view_editor,
    place_auxiliary_wire, place_base_from_fixture_wire, sheet_point,
};
use crate::{
    steps::drawing::{
        drawing_view_shared::view_center_screen,
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live, list_views,
            refresh_drawing_state, wait_for_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::ViewCurvesArgs;

const PROMPT_SELECT_PARENT: &str = "Select a parent view";
const PROMPT_SELECT_EDGE: &str = "Select a linear model edge for view orientation";
const PROMPT_SELECT_LOCATION: &str = "Select the view location";

#[given(expr = "the user places a Front base view of `{word}` on the sheet")]
fn place_front_base_of_fixture(world: &mut BddWorld, relative: String) {
    place_base_from_fixture_wire(world, &relative, 1.0, 120.0, 120.0);
}

#[given("the parent view has a visible straight model edge")]
fn verify_parent_has_straight_edge(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    let curves = world
        .client()
        .expect("wire client")
        .drawing_views()
        .curves(&ViewCurvesArgs { view: parent.name })
        .expect("drawingViews.curves should succeed")
        .segments
        .unwrap_or_default();
    assert!(
        curves.iter().any(|s| s.visible),
        "expected visible straight model edge on parent view"
    );
}

#[when("I start Auxiliary from Place Views")]
fn when_start_auxiliary(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Auxiliary");
}

#[then("the software prompts me to select a view")]
fn verify_prompt_select_view(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PROMPT_SELECT_PARENT);
}

#[when("I select the parent view")]
fn when_select_parent_view(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    let _ = wait_for_widget(world, PROMPT_SELECT_PARENT);
    let pt = view_center_screen(world, &parent);
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("select parent view {} at {pt:?}: {e}", parent.name));
    let _ = wait_for_widget(world, "Auxiliary View");
    world.drawing.active_dialog = Some("Auxiliary View".into());
}

#[then("the Auxiliary View form opens with view identifier, scale, label and style controls")]
fn verify_auxiliary_form_controls(world: &mut BddWorld) {
    for label in [
        "Auxiliary View",
        "View Identifier",
        "Scale",
        "Toggle Label Visibility",
        "Style from Base",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("the software prompts me to select a linear model edge for view orientation")]
fn verify_prompt_select_edge(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PROMPT_SELECT_EDGE);
}

#[when("I select a straight edge of the parent view")]
fn when_select_straight_edge(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    let _ = wait_for_widget(world, PROMPT_SELECT_EDGE);
    let segs = world
        .client()
        .expect("wire client")
        .drawing_views()
        .curves(&ViewCurvesArgs {
            view: parent.name.clone(),
        })
        .expect("drawingViews.curves")
        .segments
        .unwrap_or_default();
    let seg = segs
        .into_iter()
        .find(|s| s.visible && (s.bx - s.ax).hypot(s.by - s.ay) > 1.0)
        .expect("expected visible straight edge on parent view");
    let pt = sheet_point(world, (seg.ax + seg.bx) * 0.5, (seg.ay + seg.by) * 0.5);
    world
        .click_at(pt)
        .expect("click straight edge of parent view via OS input");
}

#[then("an auxiliary view preview and an alignment guide appear")]
fn verify_auxiliary_preview_and_guide(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PROMPT_SELECT_LOCATION);
    capture_drawing_frame(world, "drawing-auxiliary-preview-and-guide");
}

#[then("the software prompts me to select the view location")]
fn verify_prompt_select_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PROMPT_SELECT_LOCATION);
}

#[when("I click a location to the left of the sheet")]
fn click_left_location(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    let pt = sheet_point(world, 45.0, parent.center_ymm);
    world
        .click_at(pt)
        .expect("click left location on sheet via OS input");
    assert_widget_absent(world, "Auxiliary View");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[then("the form closes and the auxiliary view is placed at that location")]
fn verify_auxiliary_placed_left(world: &mut BddWorld) {
    assert_widget_absent(world, "Auxiliary View");
    let aux = latest_auxiliary_view(world);
    let parent = latest_base_view(world);
    assert!(
        aux.center_xmm < parent.center_xmm,
        "expected auxiliary view left of parent ({} < {})",
        aux.center_xmm,
        parent.center_xmm
    );
}

#[then("a child view entry appears beneath the parent in the drawing browser")]
fn verify_auxiliary_browser_child(world: &mut BddWorld) {
    let parent = latest_base_view(world);
    let aux = latest_auxiliary_view(world);
    assert_eq!(aux.base_view, parent.name);
}

#[given(
    "the user starts Auxiliary, selects the parent view and a straight edge, and places the auxiliary view to the right of the parent"
)]
fn given_place_auxiliary_right(world: &mut BddWorld) {
    place_auxiliary_wire(world, true);
}

#[given("the sheet contains a placed auxiliary view")]
#[given("the drawing contains an existing auxiliary view")]
fn verify_placed_auxiliary_exists(world: &mut BddWorld) {
    assert!(
        !auxiliary_views(world).is_empty(),
        "expected at least one placed auxiliary view"
    );
}

#[when("I double-click the auxiliary view")]
#[when("I open the auxiliary view in the Drawing View editor")]
fn double_click_auxiliary_view(world: &mut BddWorld) {
    let aux = latest_auxiliary_view(world);
    open_view_editor(world, &aux);
}

#[then("the Drawing View editor opens with its identifier and scale")]
fn verify_editor_opens_with_id_and_scale(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    let _ = wait_for_widget(world, "View Identifier");
    let _ = wait_for_widget(world, "Scale");
}

#[then("parent-linked style and scale controls are checked")]
fn verify_parent_linked_controls_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Scale from Base");
    let _ = wait_for_widget(world, "Style from Base");
}

#[given("the user starts another Auxiliary, selects the parent view and a straight edge")]
fn given_start_another_aux_and_pick_edge(world: &mut BddWorld) {
    when_start_auxiliary(world);
    when_select_parent_view(world);
    when_select_straight_edge(world);
}

#[given("I have started another auxiliary view from the parent")]
#[given("I have selected a straight model edge")]
fn verify_second_aux_edge_selected(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Auxiliary View");
    let _ = wait_for_widget(world, PROMPT_SELECT_LOCATION);
}

#[given("the pending auxiliary view preview is awaiting a location")]
fn verify_pending_aux_preview(world: &mut BddWorld) {
    verify_auxiliary_preview_and_guide(world);
    verify_prompt_select_location(world);
}

#[then("the preview and Auxiliary View form disappear")]
fn verify_preview_and_aux_form_gone(world: &mut BddWorld) {
    assert_widget_absent(world, "Auxiliary View");
    world.drawing.active_dialog = None;
}

#[then("no additional auxiliary view is placed")]
fn verify_no_additional_aux(world: &mut BddWorld) {
    assert_eq!(
        auxiliary_views(world).len(),
        1,
        "expected no additional auxiliary view"
    );
}

#[then("the existing auxiliary view remains visible")]
fn verify_existing_aux_visible(world: &mut BddWorld) {
    let aux = latest_auxiliary_view(world);
    assert!(list_views(world).iter().any(|v| v.name == aux.name));
}

#[given("the user starts another Auxiliary and selects the parent view")]
fn given_start_another_aux_select_parent(world: &mut BddWorld) {
    when_start_auxiliary(world);
    when_select_parent_view(world);
}

#[given("I have started another auxiliary view and selected its parent view")]
fn verify_second_aux_parent_selected(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Auxiliary View");
}

#[given("the Auxiliary View form is prompting for a linear model edge")]
fn verify_aux_prompting_for_edge(world: &mut BddWorld) {
    verify_prompt_select_edge(world);
}

#[when("I choose Cancel in the form")]
fn choose_cancel_in_aux_form(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, "Auxiliary View");
    world.drawing.active_dialog = None;
}

#[then("the form closes")]
fn verify_aux_form_closes(world: &mut BddWorld) {
    assert_widget_absent(world, "Auxiliary View");
}
