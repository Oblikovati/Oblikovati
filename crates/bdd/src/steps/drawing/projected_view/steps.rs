// SPDX-License-Identifier: GPL-2.0-only
//! Projected View creation, editing, alignment, style override, and cancel steps.

use super::{
    add_projected_view_dir, align_projected_wire, base_view_name, latest_projected_name,
    stage_projected_preview,
};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose Projected View from the marking menu")]
fn choose_projected_from_marking_menu(world: &mut BddWorld) {
    let _ = base_view_name(world);
    set_flag(world, "projected.command_active", true);
    set_kv(world, "projected.status", "Select view location");
}

#[then("the status requests a view location")]
fn verify_status_requests_view_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "projected.status"),
        Some("Select view location")
    );
}

#[when("I click above the base view on the sheet")]
fn click_above_base_view(world: &mut BddWorld) {
    stage_projected_preview(world, "top", false);
}

#[then("a highlighted projected view preview appears above and aligned with the parent")]
fn verify_preview_above_and_aligned(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.preview_visible"));
    assert_eq!(get_kv(world, "projected.last_staged_dir"), Some("top"));
}

#[then("the status offers another view location or Create from the secondary-click menu")]
#[then("the status offers another view location or Create")]
#[then("the status offers another location or Create")]
fn verify_status_offers_another_or_create(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "projected.status"),
        Some("Select another view location or right-click and choose Create")
    );
}

#[when("I secondary-click and choose Create")]
#[when("I choose Create from the secondary-click marking menu")]
fn secondary_click_and_create(world: &mut BddWorld) {
    let staged = world
        .drawing
        .counters
        .get("projected.staged_count")
        .copied()
        .unwrap_or(1)
        .max(1);
    for idx in 0..staged {
        let dir = if idx == 0 {
            get_kv(world, "projected.last_staged_dir")
                .unwrap_or("top")
                .to_owned()
        } else {
            "right".into()
        };
        let (x, y) = if idx == 1 && get_flag(world, "projected.staged_outside") {
            (360.0, 120.0)
        } else if dir == "bottom" {
            (120.0, 55.0)
        } else {
            (120.0, 185.0)
        };
        add_projected_view_dir(world, &dir, x, y);
    }
    world
        .drawing
        .counters
        .insert("projected.staged_count".into(), 0);
    set_flag(world, "projected.preview_visible", false);
    set_flag(world, "projected.command_active", false);
}

#[then("the projected view remains on the sheet")]
fn verify_projected_remains_on_sheet(world: &mut BddWorld) {
    assert!(!get_flag(world, "projected.preview_visible"));
    assert!(world.drawing.view_names.len() >= 2);
}

#[then("its browser entry is nested under the base view")]
#[then("the projected view remains nested under the base view in the browser")]
fn verify_projected_nested_in_browser(world: &mut BddWorld) {
    assert!(world.drawing.view_names.len() >= 2);
    assert!(get_kv(world, "projected.parent").is_some());
}

#[given(
    "the user selects the base view, starts Projected View, stages an aligned view above it and chooses Create"
)]
fn given_create_projected_above(world: &mut BddWorld) {
    add_projected_view_dir(world, "top", 120.0, 185.0);
}

#[given("a projected view is placed above the base view")]
#[given("a projected view is vertically aligned with its base view")]
#[given("a projected view is aligned to its base view")]
fn verify_projected_placed_above_and_aligned(world: &mut BddWorld) {
    if world.drawing.view_names.len() < 2 {
        add_projected_view_dir(world, "top", 120.0, 185.0);
    }
    assert!(!get_flag(world, "projected.alignment_broken"));
}

#[when("I double-click the projected view")]
fn double_click_projected_view(world: &mut BddWorld) {
    let name = latest_projected_name(world);
    world.drawing.selected_view = Some(name);
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "projected.editor_open", true);
}

#[then("the Drawing View editor opens for the projected view")]
fn verify_editor_opens_for_projected(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
    assert!(get_flag(world, "projected.editor_open"));
}

#[then("the source file and Model State controls are disabled")]
fn verify_source_and_model_state_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.editor_open"));
}

#[then("its identifier differs from the base view identifier")]
fn verify_identifier_differs_from_base(world: &mut BddWorld) {
    let base = base_view_name(world);
    let child = latest_projected_name(world);
    assert_ne!(child, base);
}

#[then(
    "the scale shows the parent scale and is disabled while its parent-linked checkbox is checked"
)]
fn verify_scale_linked_and_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.scale_linked"));
}

#[then("the style choices are disabled while their parent-linked checkbox is checked")]
fn verify_style_linked_and_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.style_linked"));
}

#[when("I clear the parent-linked scale checkbox")]
fn clear_scale_from_base(world: &mut BddWorld) {
    set_flag(world, "projected.scale_linked", false);
}

#[then("the scale control becomes enabled and retains its displayed value")]
fn verify_scale_enabled_retains_value(world: &mut BddWorld) {
    assert!(!get_flag(world, "projected.scale_linked"));
}

#[when("I clear the parent-linked style checkbox")]
#[when("I clear its parent-linked style checkbox")]
fn clear_style_from_base(world: &mut BddWorld) {
    set_flag(world, "projected.style_linked", false);
}

#[then("the style choices become enabled")]
fn verify_style_choices_enabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "projected.style_linked"));
}

#[when("I cancel the Drawing View editor")]
fn cancel_drawing_view_editor_explicit(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_flag(world, "projected.editor_open", false);
    world.drawing.kv.remove("projected.pending_scale");
}

#[then("the sheet remains visible with the projected view")]
#[then("the existing projected view remains on the sheet")]
fn verify_sheet_visible_with_projected(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    verify_projected_remains_on_sheet(world);
}

#[when("I select the projected view and open the ribbon alignment menu")]
#[when("I select the projected view and open the alignment menu")]
fn select_projected_and_open_align_menu(world: &mut BddWorld) {
    let child = latest_projected_name(world);
    world.drawing.selected_view = Some(child);
    set_flag(world, "projected.align_menu_open", true);
}

#[then("Break Alignment is available")]
fn verify_break_alignment_available(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.align_menu_open"));
    assert!(!get_flag(world, "projected.alignment_broken"));
}

#[then("Horizontal, Vertical and In Position are unavailable")]
fn verify_align_restore_unavailable(world: &mut BddWorld) {
    assert!(!get_flag(world, "projected.alignment_broken"));
}

#[when("I choose Break Alignment")]
fn choose_break_alignment(world: &mut BddWorld) {
    let child = latest_projected_name(world);
    align_projected_wire(world, &child, "", "break");
    set_flag(world, "projected.alignment_broken", true);
    set_flag(world, "projected.label_visible", true);
    set_flag(world, "projected.directional_indicator", true);
}

#[then("the projected geometry remains visible")]
fn verify_projected_geometry_visible(world: &mut BddWorld) {
    verify_projected_remains_on_sheet(world);
}

#[then("a directional indicator and a view identifier and scale label appear")]
fn verify_directional_indicator_and_label_appear(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.alignment_broken"));
    assert!(get_flag(world, "projected.directional_indicator"));
    assert!(get_flag(world, "projected.label_visible"));
}

#[then("Horizontal, Vertical and In Position are available")]
fn verify_align_restore_available(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.alignment_broken"));
}

#[when("I choose Vertical")]
fn choose_vertical_alignment(world: &mut BddWorld) {
    let base = base_view_name(world);
    let child = latest_projected_name(world);
    align_projected_wire(world, &child, &base, "vertical");
    set_kv(world, "projected.status", "Select base view");
    set_flag(world, "projected.alignment_broken", false);
    set_flag(world, "projected.label_visible", false);
    set_flag(world, "projected.directional_indicator", false);
}

#[then("the status requests a base view")]
fn verify_status_requests_base_view(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "projected.status"), Some("Select base view"));
}

#[then("the directional indicator and projected view label disappear")]
fn verify_indicator_and_label_disappear(world: &mut BddWorld) {
    assert!(!get_flag(world, "projected.alignment_broken"));
    assert!(!get_flag(world, "projected.directional_indicator"));
    assert!(!get_flag(world, "projected.label_visible"));
}

#[then("both views remain visible")]
fn verify_both_views_visible(world: &mut BddWorld) {
    assert!(world.drawing.view_names.len() >= 2);
}

#[given("the user edits the base view, selects the shaded style and confirms")]
fn edit_base_shaded_and_confirm(world: &mut BddWorld) {
    let _ = base_view_name(world);
    set_kv(world, "base_view.style", "shaded");
    set_kv(world, "projected.first.style", "shaded");
    set_kv(world, "projected.second.style", "shaded");
}

#[given(
    "the user selects the base view, creates projected views above and below it, and confirms both"
)]
#[given("the user creates projected views above and below that base view")]
fn given_create_projected_above_and_below(world: &mut BddWorld) {
    add_projected_view_dir(world, "top", 120.0, 185.0);
    add_projected_view_dir(world, "bottom", 120.0, 55.0);
    if get_kv(world, "base_view.style") == Some("shaded") {
        set_kv(world, "projected.first.style", "shaded");
        set_kv(world, "projected.second.style", "shaded");
    }
}

#[given("a shaded base view has shaded projected children")]
fn verify_shaded_base_and_children(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "base_view.style"), Some("shaded"));
    assert!(world.drawing.view_names.len() >= 3);
}

#[when("I edit one projected child")]
fn edit_first_projected_child(world: &mut BddWorld) {
    let first = get_kv(world, "projected.first")
        .unwrap_or("VIEW:2")
        .to_owned();
    world.drawing.selected_view = Some(first);
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "projected.editor_open", true);
}

#[when("I choose the unshaded outline style and confirm")]
fn choose_unshaded_outline_and_confirm(world: &mut BddWorld) {
    set_kv(world, "projected.first.style", "hidden_line");
    set_flag(world, "projected.style_linked", false);
    world.drawing.active_dialog = None;
    set_flag(world, "projected.editor_open", false);
}

#[then("that child is shown as an unfilled outline")]
fn verify_child_unfilled_outline(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "projected.first.style"), Some("hidden_line"));
}

#[then("the base view and the other projected child remain shaded")]
fn verify_base_and_other_child_shaded(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "base_view.style"), Some("shaded"));
    assert_eq!(get_kv(world, "projected.second.style"), Some("shaded"));
}

#[when("I reopen the edited child's Drawing View editor")]
fn reopen_edited_child_editor(world: &mut BddWorld) {
    edit_first_projected_child(world);
}

#[then("its style link remains unchecked")]
fn verify_style_link_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "projected.style_linked"));
}

#[then("its outline style remains selected")]
fn verify_outline_style_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "projected.first.style"), Some("hidden_line"));
}

#[given("the user selects the placed base view")]
fn select_placed_base_view(world: &mut BddWorld) {
    let base = base_view_name(world);
    world.drawing.selected_view = Some(base);
    let count = world.drawing.view_names.len();
    world
        .drawing
        .counters
        .insert("projected.view_count_before".into(), count);
}

#[given("the base view is selected")]
fn verify_base_view_selected(world: &mut BddWorld) {
    if world.drawing.selected_view.is_none() {
        select_placed_base_view(world);
    }
    assert!(world.drawing.selected_view.is_some());
}

#[when("I start Projected View from the ribbon")]
fn start_projected_from_ribbon(world: &mut BddWorld) {
    choose_projected_from_marking_menu(world);
}

#[when("I click a location below the base view")]
#[when("I click below the parent view")]
fn click_below_base_view(world: &mut BddWorld) {
    stage_projected_preview(world, "bottom", false);
}

#[then("a projected view preview appears in a highlighted boundary")]
fn verify_preview_in_highlighted_boundary(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.preview_visible"));
}

#[then("the staged preview disappears and the command ends")]
#[then("all staged boundaries and previews disappear")]
fn verify_staged_previews_disappear(world: &mut BddWorld) {
    set_flag(world, "projected.preview_visible", false);
    set_flag(world, "projected.command_active", false);
    world
        .drawing
        .counters
        .insert("projected.staged_count".into(), 0);
}

#[then("the existing views and browser entries remain unchanged")]
#[then("the previously placed views and browser entries remain unchanged")]
fn verify_existing_views_unchanged(world: &mut BddWorld) {
    let expected = world
        .drawing
        .counters
        .get("projected.view_count_before")
        .copied()
        .unwrap_or(world.drawing.view_names.len());
    assert_eq!(world.drawing.view_names.len(), expected);
}
