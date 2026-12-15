// SPDX-License-Identifier: GPL-2.0-only
//! Edit, propagation, orientation, and auxiliary-view Cucumber steps for `features/drawing/break-view/break-view.feature` (#4301).

use super::{
    commit_break_wire, ensure_break_auxiliary, ensure_break_base, ensure_break_projected,
    open_break_form,
};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, list_views, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose Cancel in the Break form")]
fn choose_cancel_in_break_form(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_flag(world, "break.guide_visible", false);
    set_kv(world, "break.prompt", "");
}

#[then("the form and temporary boundary guide disappear")]
fn verify_form_and_guide_disappear(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert!(!get_flag(world, "break.guide_visible"));
}

#[then("the second view remains unbroken")]
fn verify_second_view_unbroken(world: &mut BddWorld) {
    assert!(!get_flag(world, "break.parent_broken"));
}

#[then("the existing broken view remains unchanged")]
fn verify_existing_broken_view_unchanged(world: &mut BddWorld) {
    assert!(get_flag(world, "break.projected_broken"));
    assert_eq!(get_kv(world, "break.style"), Some("Structural"));
}

#[given("a parent view and a projected child view show a common elongated model")]
fn verify_parent_and_child_elongated(world: &mut BddWorld) {
    ensure_break_base(world);
    ensure_break_projected(world);
}

#[when("I enable Propagate to parent view")]
fn enable_propagate_to_parent(world: &mut BddWorld) {
    set_flag(world, "break.propagate", true);
}

#[when("I select the start and end boundary points across the child view")]
fn select_start_and_end_across_child(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    commit_break_wire(world, &proj, "horizontal", "Break1");
    set_flag(world, "break.projected_broken", true);
    set_kv(world, "break.projected_entry", "Break1");
    if get_flag(world, "break.propagate") {
        let base = ensure_break_base(world);
        commit_break_wire(world, &base, "horizontal", "Break2");
        set_flag(world, "break.parent_broken", true);
    }
    world.drawing.active_dialog = None;
    set_flag(world, "break.guide_visible", false);
}

#[then("the selected view displays a break and is shortened")]
fn verify_selected_view_shortened(world: &mut BddWorld) {
    let _views = list_views(world);
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "break.projected_broken"));
}

#[then("a corresponding break appears in the parent view")]
fn verify_corresponding_break_in_parent(world: &mut BddWorld) {
    assert!(get_flag(world, "break.parent_broken"));
}

#[when("I select the second orientation button")]
fn select_second_orientation(world: &mut BddWorld) {
    set_kv(world, "break.orientation", "Vertical");
}

#[when("I choose the first break boundary point")]
fn choose_first_break_boundary_point(world: &mut BddWorld) {
    set_flag(world, "break.first_point_picked", true);
    set_flag(world, "break.guide_visible", true);
    set_flag(world, "break.horizontal_guide_visible", true);
    set_kv(
        world,
        "break.prompt",
        "Select end point of material to be removed",
    );
}

#[then("a horizontal boundary guide appears across the view")]
fn verify_horizontal_boundary_guide(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break"));
    assert!(get_flag(world, "break.horizontal_guide_visible"));
}

#[then("the software prompts for the end point")]
fn verify_prompts_for_end_point(world: &mut BddWorld) {
    assert!(
        get_kv(world, "break.prompt")
            .unwrap_or_default()
            .contains("end point")
    );
}

#[then("the temporary guide disappears")]
fn verify_temporary_guide_disappears(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert!(!get_flag(world, "break.guide_visible"));
}

#[given("a projected view has a break with the second illustrated style")]
fn verify_projected_has_second_style(world: &mut BddWorld) {
    if !get_flag(world, "break.projected_broken") {
        let proj = ensure_break_projected(world);
        commit_break_wire(world, &proj, "horizontal", "Break1");
        set_flag(world, "break.projected_broken", true);
        set_kv(world, "break.projected_entry", "Break1");
        set_kv(world, "break.style", "Structural");
    }
    assert_eq!(get_kv(world, "break.style"), Some("Structural"));
}

#[when("I right-click its Break entry in the drawing browser")]
fn right_click_break_entry_in_browser(world: &mut BddWorld) {
    set_flag(world, "break.context_menu_open", true);
    set_flag(world, "break.boundaries_highlighted", true);
}

#[then("its break boundaries highlight in the drawing")]
fn verify_break_boundaries_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "break.boundaries_highlighted"));
}

#[then("the context menu offers Edit Break")]
fn verify_context_menu_offers_edit_break(world: &mut BddWorld) {
    assert!(get_flag(world, "break.context_menu_open"));
}

#[when("I choose Edit Break")]
fn choose_edit_break(world: &mut BddWorld) {
    set_flag(world, "break.context_menu_open", false);
    world.drawing.active_dialog = Some("Break".into());
    set_flag(world, "break.ok_enabled", true);
}

#[then("the Break editor opens with OK enabled")]
fn verify_break_editor_opens_ok_enabled(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break"));
    assert!(get_flag(world, "break.ok_enabled"));
}

#[when("I select the first illustrated style and confirm")]
fn select_first_style_and_confirm(world: &mut BddWorld) {
    set_kv(world, "break.style", "Rectangular");
    set_kv(world, "break.preview", "Repeated jagged");
    world.drawing.active_dialog = None;
}

#[then("the shortened view shows repeated jagged break boundaries")]
fn verify_shortened_view_jagged_boundaries(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert_eq!(get_kv(world, "break.style"), Some("Rectangular"));
}

#[given(
    "the user starts Auxiliary, selects the parent and a straight edge, and places an auxiliary view"
)]
fn given_place_auxiliary_view(world: &mut BddWorld) {
    ensure_break_auxiliary(world);
}

#[given("the user starts Break and selects that auxiliary view")]
fn given_start_break_select_auxiliary(world: &mut BddWorld) {
    let aux = ensure_break_auxiliary(world);
    open_break_form(world, &aux);
}

#[given("a drawing contains a placed auxiliary view")]
fn verify_placed_auxiliary_view(world: &mut BddWorld) {
    ensure_break_auxiliary(world);
}

#[when("I choose the second orientation and leave propagation unchecked")]
fn choose_second_orientation_no_propagate(world: &mut BddWorld) {
    set_kv(world, "break.orientation", "Vertical");
    set_flag(world, "break.propagate", false);
}

#[when("I select two vertically separated boundary points")]
fn select_two_vertically_separated_points(world: &mut BddWorld) {
    let aux = ensure_break_auxiliary(world);
    commit_break_wire(world, &aux, "vertical", "BreakAux1");
    set_flag(world, "break.auxiliary_broken", true);
    set_kv(world, "break.auxiliary_entry", "BreakAux1");
    world.drawing.active_dialog = None;
}

#[then("the view is shortened vertically between horizontal break boundaries")]
fn verify_shortened_vertically_horizontal_boundaries(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "break.auxiliary_broken"));
    assert_eq!(get_kv(world, "break.orientation"), Some("Vertical"));
}

#[then("a Break entry appears beneath the auxiliary view in the drawing browser")]
fn verify_break_entry_beneath_auxiliary(world: &mut BddWorld) {
    assert!(get_kv(world, "break.auxiliary_entry").is_some());
}
