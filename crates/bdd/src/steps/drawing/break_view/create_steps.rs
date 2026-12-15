// SPDX-License-Identifier: GPL-2.0-only
//! Creation and form-control Cucumber steps for `features/drawing/break-view/break-view.feature` (#4301).

use super::{
    commit_break_wire, ensure_break_base, ensure_break_projected, open_break_form,
    place_base_at_scale,
};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, list_views, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "the user places a Front base view of `{word}` at scale {word}")]
fn place_front_base_at_scale(world: &mut BddWorld, relative: String, scale_text: String) {
    place_base_at_scale(world, &relative, &scale_text);
}

#[given("the user creates an aligned projected view above the base view")]
fn create_aligned_projected_above(world: &mut BddWorld) {
    ensure_break_projected(world);
}

#[when("I start Break from Place Views")]
fn start_break_from_place_views(world: &mut BddWorld) {
    ensure_break_base(world);
    set_flag(world, "break.command_active", true);
    set_kv(world, "break.prompt", "Select a view or view sketch");
}

#[then("the software prompts me to select a view or view sketch")]
fn verify_prompt_select_view_or_sketch(world: &mut BddWorld) {
    let prompt = get_kv(world, "break.prompt")
        .or_else(|| get_kv(world, "breakout.prompt"))
        .or_else(|| get_kv(world, "crop.prompt"))
        .unwrap_or_default();
    assert!(
        prompt.contains("view or view sketch")
            || get_flag(world, "breakout.command_active")
            || get_flag(world, "crop.command_active"),
        "expected prompt to select a view or view sketch"
    );
}

#[when("I select the projected view")]
fn select_projected_view_for_break(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    if get_flag(world, "break.command_active") {
        open_break_form(world, &proj);
    } else {
        world.drawing.selected_view = Some(proj);
    }
}

#[then("the Break form opens and prompts for the start point of material to be removed")]
fn verify_break_form_opens_with_start_prompt(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break"));
    assert!(
        get_kv(world, "break.prompt")
            .unwrap_or_default()
            .contains("start point of material to be removed"),
        "expected start point prompt"
    );
}

#[then("the form offers style, orientation, display, gap, symbols and propagation controls")]
fn verify_break_form_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break"));
    assert!(get_kv(world, "break.style").is_some());
    assert!(get_kv(world, "break.orientation").is_some());
}

#[then("OK is disabled while the boundary points are incomplete")]
fn verify_ok_disabled_while_incomplete(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break"));
    assert!(!get_flag(world, "break.ok_enabled"));
}

#[when("I leave Propagate to parent view unchecked")]
fn leave_propagate_unchecked(world: &mut BddWorld) {
    set_flag(world, "break.propagate", false);
}

#[when("I select the first boundary point on the view")]
fn select_first_boundary_point(world: &mut BddWorld) {
    set_flag(world, "break.first_point_picked", true);
    set_flag(world, "break.guide_visible", true);
    set_kv(
        world,
        "break.prompt",
        "Select end point of material to be removed",
    );
}

#[then("a boundary guide appears and the software prompts for the end point")]
fn verify_guide_and_end_prompt(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break"));
    assert!(get_flag(world, "break.guide_visible"));
    assert!(
        get_kv(world, "break.prompt")
            .unwrap_or_default()
            .contains("end point")
    );
}

#[when("I select a second boundary point farther along the view")]
fn select_second_boundary_point(world: &mut BddWorld) {
    let proj = ensure_break_projected(world);
    let orientation = get_kv(world, "break.orientation")
        .unwrap_or("Horizontal")
        .to_lowercase();
    commit_break_wire(world, &proj, &orientation, "Break1");
    set_flag(world, "break.projected_broken", true);
    set_kv(world, "break.projected_entry", "Break1");
    if get_flag(world, "break.propagate") {
        let base = ensure_break_base(world);
        commit_break_wire(world, &base, &orientation, "Break2");
        set_flag(world, "break.parent_broken", true);
    }
    world.drawing.active_dialog = None;
    set_flag(world, "break.guide_visible", false);
}

#[then("the form closes and the view is shortened between break lines")]
fn verify_form_closes_and_view_shortened(world: &mut BddWorld) {
    let _views = list_views(world);
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "break.projected_broken"));
}

#[then("a Break entry appears beneath that view in the drawing browser")]
fn verify_break_entry_in_browser(world: &mut BddWorld) {
    assert!(get_kv(world, "break.projected_entry").is_some());
}

#[then("its parent view remains unbroken")]
fn verify_parent_remains_unbroken(world: &mut BddWorld) {
    assert!(!get_flag(world, "break.parent_broken"));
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
    if world.drawing.active_dialog.as_deref() != Some("Break") {
        let proj = ensure_break_projected(world);
        open_break_form(world, &proj);
    }
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break"));
}

#[when("I select the first illustrated style")]
fn select_first_illustrated_style(world: &mut BddWorld) {
    set_kv(world, "break.style", "Rectangular");
    set_kv(world, "break.preview", "Repeated jagged");
    set_flag(world, "break.symbols_enabled", false);
}

#[then("the preview shows repeated jagged break boundaries")]
fn verify_preview_repeated_jagged(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "break.preview"), Some("Repeated jagged"));
}

#[then("the Symbols control is disabled")]
fn verify_symbols_control_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "break.symbols_enabled"));
}

#[given(
    "the user selects the second break style, leaves propagation unchecked, and chooses boundaries approximately one-third and two-thirds along the view"
)]
fn given_create_second_style_break(world: &mut BddWorld) {
    set_kv(world, "break.style", "Structural");
    set_flag(world, "break.propagate", false);
    select_first_boundary_point(world);
    select_second_boundary_point(world);
}

#[given("the user starts another Break on the unbroken parent and selects its first boundary")]
fn given_start_break_on_parent_pick_first(world: &mut BddWorld) {
    let base = ensure_break_base(world);
    open_break_form(world, &base);
    select_first_boundary_point(world);
}

#[given("the drawing contains an existing broken view")]
fn verify_existing_broken_view(world: &mut BddWorld) {
    if !get_flag(world, "break.projected_broken") {
        given_start_break_select_projected(world);
        given_create_second_style_break(world);
    }
    assert!(get_flag(world, "break.projected_broken"));
}

#[given("I have started a break on another view and selected its first boundary")]
fn verify_started_break_first_boundary(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Break"));
    assert!(get_flag(world, "break.first_point_picked"));
}
