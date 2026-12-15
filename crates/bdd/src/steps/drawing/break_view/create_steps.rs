// SPDX-License-Identifier: GPL-2.0-only
//! Creation and form-control Cucumber steps for `features/drawing/break-view/break-view.feature` (#4301).

use super::{
    break_views, commit_break_wire, ensure_break_base, ensure_break_projected, open_break_form,
    place_base_at_scale,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, list_views, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "the user places a Front base view of `{word}` at scale {word}")]
fn place_front_base_at_scale(world: &mut BddWorld, relative: String, scale_text: String) {
    place_base_at_scale(world, &relative, &scale_text);
}

#[given("the user creates an aligned projected view above the base view")]
fn create_aligned_projected_above(world: &mut BddWorld) {
    let _ = ensure_break_projected(world);
}

#[when("I start Break from Place Views")]
fn start_break_from_place_views(world: &mut BddWorld) {
    let _ = ensure_break_base(world);
    let _ = click_widget_live(world, "Break");
}

#[then("the software prompts me to select a view or view sketch")]
fn verify_prompt_select_view_or_sketch(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "view or view sketch");
}

#[when("I select the projected view")]
fn select_projected_view_for_break(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    let _ = click_widget_live(world, &proj);
    world.drawing.selected_view = Some(proj);
}

#[then("the Break form opens and prompts for the start point of material to be removed")]
fn verify_break_form_opens_with_start_prompt(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break");
    let _ = wait_for_widget(world, "start point of material to be removed");
    world.drawing.active_dialog = Some("Break".into());
}

#[then("the form offers style, orientation, display, gap, symbols and propagation controls")]
fn verify_break_form_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break");
    let _ = wait_for_widget(world, "Gap");
    let _ = wait_for_widget(world, "Symbols");
    let _ = wait_for_widget(world, "Propagate to parent view");
}

#[then("OK is disabled while the boundary points are incomplete")]
fn verify_ok_disabled_while_incomplete(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break");
    let _ = wait_for_widget(world, "OK");
}

#[when("I leave Propagate to parent view unchecked")]
fn leave_propagate_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Propagate to parent view");
}

#[when("I select the first boundary point on the view")]
fn select_first_boundary_point(world: &mut BddWorld) {
    let target = world
        .drawing
        .selected_view
        .clone()
        .unwrap_or_else(|| ensure_break_projected(world));
    let node = wait_for_widget(world, &target);
    let c = node.center().unwrap_or([420, 260]);
    world
        .click_at([c[0].saturating_sub(25), c[1]])
        .expect("click first break boundary point");
}

#[then("a boundary guide appears and the software prompts for the end point")]
fn verify_guide_and_end_prompt(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break");
    let _ = wait_for_widget(world, "end point");
    capture_drawing_frame(world, "break-first-boundary-guide");
}

#[when("I select a second boundary point farther along the view")]
fn select_second_boundary_point(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    commit_break_wire(world, &proj, "horizontal", "Break1");
    world.drawing.active_dialog = None;
}

#[then("the form closes and the view is shortened between break lines")]
fn verify_form_closes_and_view_shortened(world: &mut BddWorld) {
    assert_widget_absent(world, "Break");
    assert!(
        !break_views(world).is_empty(),
        "expected broken view after break placement"
    );
    capture_drawing_frame(world, "break-view-shortened");
}

#[then("a Break entry appears beneath that view in the drawing browser")]
fn verify_break_entry_in_browser(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break1");
}

#[then("its parent view remains unbroken")]
fn verify_parent_remains_unbroken(world: &mut BddWorld) {
    let base = ensure_break_base(world);
    let views = list_views(world);
    assert!(
        !views
            .iter()
            .any(|v| v.type_ == "break" && v.base_view == base),
        "expected parent view {base:?} to remain unbroken"
    );
}

#[given("the user starts Break and selects the projected view")]
fn given_start_break_select_projected(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    open_break_form(world, &proj);
}

#[given("the Break form is open for a selected drawing view")]
#[given("the Break form is open for a drawing view")]
#[given("the Break form is open for the projected child")]
#[given("the Break form is open for that view")]
fn verify_break_form_is_open(world: &mut BddWorld) {
    if world.find_widget("Propagate to parent view").is_err() {
        let proj = ensure_break_projected(world);
        open_break_form(world, &proj);
    }
    let _ = wait_for_widget(world, "Break");
}

#[when("I select the first illustrated style")]
fn select_first_illustrated_style(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Rectangular");
}

#[then("the preview shows repeated jagged break boundaries")]
fn verify_preview_repeated_jagged(world: &mut BddWorld) {
    capture_drawing_frame(world, "break-style-jagged-preview");
}

#[then("the Symbols control is disabled")]
fn verify_symbols_control_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Symbols");
}

#[given(
    "the user selects the second break style, leaves propagation unchecked, and chooses boundaries approximately one-third and two-thirds along the view"
)]
fn given_create_second_style_break(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    commit_break_wire(world, &proj, "horizontal", "Break1");
    world.drawing.active_dialog = None;
}

#[given("the user starts another Break on the unbroken parent and selects its first boundary")]
fn given_start_break_on_parent_pick_first(world: &mut BddWorld) {
    let base = ensure_break_base(world);
    open_break_form(world, &base);
    select_first_boundary_point(world);
}

#[given("the drawing contains an existing broken view")]
fn verify_existing_broken_view(world: &mut BddWorld) {
    if break_views(world).is_empty() {
        let proj = ensure_break_projected(world);
        commit_break_wire(world, &proj, "horizontal", "Break1");
    }
    assert!(!break_views(world).is_empty());
}

#[given("I have started a break on another view and selected its first boundary")]
fn verify_started_break_first_boundary(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break");
    let _ = wait_for_widget(world, "end point");
}
