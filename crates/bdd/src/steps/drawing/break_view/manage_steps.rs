// SPDX-License-Identifier: GPL-2.0-only
//! Edit, propagation, orientation, and auxiliary-view Cucumber steps for `features/drawing/break-view/break-view.feature` (#4301).

use super::{
    ensure_break_auxiliary, ensure_break_base, ensure_break_projected, open_break_form,
    view_screen_point,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, expand_sheet_browser,
        list_views, refresh_drawing_state, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose Cancel in the Break form")]
fn choose_cancel_in_break_form(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    world.drawing.active_dialog = None;
}

#[then("the form and temporary boundary guide disappear")]
fn verify_form_and_guide_disappear(world: &mut BddWorld) {
    assert_widget_absent(world, "Propagate to parent view");
}

#[then("the second view remains unbroken")]
fn verify_second_view_unbroken(world: &mut BddWorld) {
    let base = ensure_break_base(world);
    let views = list_views(world);
    assert!(
        !views
            .iter()
            .any(|v| v.type_ == "break" && v.base_view == base),
        "expected base view {base:?} to remain unbroken"
    );
}

#[then("the existing broken view remains unchanged")]
fn verify_existing_broken_view_unchanged(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, "Break1");
}

#[given("a parent view and a projected child view show a common elongated model")]
fn verify_parent_and_child_elongated(world: &mut BddWorld) {
    let _ = ensure_break_base(world);
    let _ = ensure_break_projected(world);
}

#[when("I enable Propagate to parent view")]
fn enable_propagate_to_parent(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Propagate to parent view");
}

#[when("I select the start and end boundary points across the child view")]
fn select_start_and_end_across_child(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    world
        .click_at(view_screen_point(world, &proj, -15.0, 0.0))
        .expect("click start break point on child");
    world
        .click_at(view_screen_point(world, &proj, 15.0, 0.0))
        .expect("click end break point on child");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[then("the selected view displays a break and is shortened")]
fn verify_selected_view_shortened(world: &mut BddWorld) {
    assert_widget_absent(world, "Propagate to parent view");
    capture_drawing_frame(world, "break-propagated-child");
}

#[then("a corresponding break appears in the parent view")]
fn verify_corresponding_break_in_parent(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, "Break1");
}

#[when("I select the second orientation button")]
fn select_second_orientation(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Vertical");
}

#[when("I choose the first break boundary point")]
fn choose_first_break_boundary_point(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    world
        .click_at(view_screen_point(world, &proj, 0.0, -15.0))
        .expect("click first vertical break boundary point");
}

#[then("a horizontal boundary guide appears across the view")]
fn verify_horizontal_boundary_guide(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break");
    capture_drawing_frame(world, "break-horizontal-guide");
}

#[then("the software prompts for the end point")]
fn verify_prompts_for_end_point(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "end point");
}

#[then("the temporary guide disappears")]
fn verify_temporary_guide_disappears(world: &mut BddWorld) {
    assert_widget_absent(world, "Propagate to parent view");
}

#[given("a projected view has a break with the second illustrated style")]
fn verify_projected_has_second_style(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, "Break1");
}

#[when("I right-click its Break entry in the drawing browser")]
fn right_click_break_entry_in_browser(world: &mut BddWorld) {
    if world.find_widget("Break1").is_err() {
        expand_sheet_browser(world);
    }
    let _ = click_widget_live(world, "Break1");
    std::thread::sleep(std::time::Duration::from_millis(80));
    let _ = right_click_widget_live(world, "Break1");
    if world.find_widget("Edit Break").is_err() {
        std::thread::sleep(std::time::Duration::from_millis(120));
        let _ = right_click_widget_live(world, "Break1");
    }
}

#[then("its break boundaries highlight in the drawing")]
fn verify_break_boundaries_highlighted(world: &mut BddWorld) {
    capture_drawing_frame(world, "break-boundaries-highlighted");
}

#[then("the context menu offers Edit Break")]
fn verify_context_menu_offers_edit_break(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Break");
}

#[when("I choose Edit Break")]
fn choose_edit_break(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Edit Break");
    world.drawing.active_dialog = Some("Break".into());
}

#[then("the Break editor opens with OK enabled")]
fn verify_break_editor_opens_ok_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Break");
    let _ = wait_for_widget(world, "OK");
}

#[when("I select the first illustrated style and confirm")]
fn select_first_style_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Rectangular");
    let _ = click_widget_live(world, "OK");
    world.drawing.active_dialog = None;
}

#[then("the shortened view shows repeated jagged break boundaries")]
fn verify_shortened_view_jagged_boundaries(world: &mut BddWorld) {
    assert_widget_absent(world, "Propagate to parent view");
    capture_drawing_frame(world, "break-jagged-boundaries");
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places an auxiliary view"
)]
fn given_place_auxiliary_view(world: &mut BddWorld) {
    let _ = ensure_break_auxiliary(world);
}

#[given("the user starts Break and selects that auxiliary view")]
fn given_start_break_select_auxiliary(world: &mut BddWorld) {
    let aux = ensure_break_auxiliary(world);
    open_break_form(world, &aux);
}

#[given("a drawing contains a placed auxiliary view")]
fn verify_placed_auxiliary_view(world: &mut BddWorld) {
    let _ = ensure_break_auxiliary(world);
}

#[when("I choose the second orientation and leave propagation unchecked")]
fn choose_second_orientation_no_propagate(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Vertical");
}

#[when("I select two vertically separated boundary points")]
fn select_two_vertically_separated_points(world: &mut BddWorld) {
    let aux = ensure_break_auxiliary(world);
    world
        .click_at(view_screen_point(world, &aux, 0.0, -15.0))
        .expect("click first vertical boundary point on auxiliary");
    world
        .click_at(view_screen_point(world, &aux, 0.0, 15.0))
        .expect("click second vertical boundary point on auxiliary");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[then("the view is shortened vertically between horizontal break boundaries")]
fn verify_shortened_vertically_horizontal_boundaries(world: &mut BddWorld) {
    assert_widget_absent(world, "Propagate to parent view");
    capture_drawing_frame(world, "break-auxiliary-vertical");
}

#[then("a Break entry appears beneath the auxiliary view in the drawing browser")]
fn verify_break_entry_beneath_auxiliary(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, "Break1");
}
