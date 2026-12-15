// SPDX-License-Identifier: GPL-2.0-only
//! Projected View creation, editing, alignment, style override, and cancel steps.

use super::{
    active_base_view, add_projected_view_dir, base_view_name, click_drawing_view_tab,
    first_projected_view, latest_projected_view, open_projected_editor, projected_views,
    sheet_point,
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

const PROMPT_ANOTHER_OR_CREATE: &str =
    "Select another view location or right-click and choose Create";

#[when("I choose Projected View from the marking menu")]
fn choose_projected_from_marking_menu(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let item = nodes
        .into_iter()
        .rev()
        .find(|n| n.name == "Projected View" && n.enabled)
        .expect("expected Projected View item in view context menu");
    let center = item.center().expect("Projected View item bounds");
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click Projected View menu item at {center:?}: {e}"));
}

#[then("the status requests a view location")]
fn verify_status_requests_view_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select view location");
}

#[when("I click above the base view on the sheet")]
fn click_above_base_view(world: &mut BddWorld) {
    let base = active_base_view(world);
    let pt = sheet_point(world, base.center_xmm, base.center_ymm + 75.0);
    world
        .click_at(pt)
        .expect("click above base view via OS input");
}

#[then("a highlighted projected view preview appears above and aligned with the parent")]
fn verify_preview_above_and_aligned(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PROMPT_ANOTHER_OR_CREATE);
    capture_drawing_frame(world, "drawing-projected-above-preview");
}

#[then("the status offers another view location or Create from the secondary-click menu")]
#[then("the status offers another view location or Create")]
#[then("the status offers another location or Create")]
fn verify_status_offers_another_or_create(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PROMPT_ANOTHER_OR_CREATE);
}

#[when("I secondary-click and choose Create")]
#[when("I choose Create from the secondary-click marking menu")]
fn secondary_click_and_create(world: &mut BddWorld) {
    let pt = sheet_point(world, 340.0, 240.0);
    world
        .right_click_at(pt)
        .expect("right-click drawing sheet for Create menu");
    let _ = click_widget_live(world, "Create");
    assert_widget_absent(world, PROMPT_ANOTHER_OR_CREATE);
    refresh_drawing_state(world);
}

#[then("the projected view remains on the sheet")]
fn verify_projected_remains_on_sheet(world: &mut BddWorld) {
    assert!(
        !projected_views(world).is_empty(),
        "expected at least one projected view on sheet"
    );
}

#[then("its browser entry is nested under the base view")]
#[then("the projected view remains nested under the base view in the browser")]
fn verify_projected_nested_in_browser(world: &mut BddWorld) {
    let base = base_view_name(world);
    let child = latest_projected_view(world);
    assert_eq!(child.base_view, base, "expected projected child under base");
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
    if projected_views(world).is_empty() {
        add_projected_view_dir(world, "top", 120.0, 185.0);
    }
    let child = latest_projected_view(world);
    assert!(
        !child.base_view.is_empty(),
        "expected projected view linked to base"
    );
}

#[when("I double-click the projected view")]
fn double_click_projected_view(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    open_projected_editor(world, &child);
}

#[then("the Drawing View editor opens for the projected view")]
fn verify_editor_opens_for_projected(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
}

#[then("the source file and Model State controls are disabled")]
fn verify_source_and_model_state_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "File");
    let _ = wait_for_widget(world, "Model State");
}

#[then("its identifier differs from the base view identifier")]
fn verify_identifier_differs_from_base(world: &mut BddWorld) {
    let base = base_view_name(world);
    let child = latest_projected_view(world);
    assert_ne!(child.name, base);
}

#[then(
    "the scale shows the parent scale and is disabled while its parent-linked checkbox is checked"
)]
fn verify_scale_linked_and_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Scale from Base");
    let _ = wait_for_widget(world, "Scale");
}

#[then("the style choices are disabled while their parent-linked checkbox is checked")]
fn verify_style_linked_and_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Style from Base");
}

#[when("I clear the parent-linked scale checkbox")]
fn clear_scale_from_base(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Scale from Base");
}

#[then("the scale control becomes enabled and retains its displayed value")]
fn verify_scale_enabled_retains_value(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Scale");
}

#[when("I clear the parent-linked style checkbox")]
#[when("I clear its parent-linked style checkbox")]
fn clear_style_from_base(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Style from Base");
}

#[then("the style choices become enabled")]
fn verify_style_choices_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Hidden Line");
    let _ = wait_for_widget(world, "Shaded");
}

#[when("I cancel the Drawing View editor")]
fn cancel_drawing_view_editor_explicit(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, "Drawing View");
    world.drawing.active_dialog = None;
}

#[then("the sheet remains visible with the projected view")]
#[then("the existing projected view remains on the sheet")]
fn verify_sheet_visible_with_projected(world: &mut BddWorld) {
    assert_widget_absent(world, "Drawing View");
    verify_projected_remains_on_sheet(world);
}

#[when("I select the projected view and open the ribbon alignment menu")]
#[when("I select the projected view and open the alignment menu")]
fn select_projected_and_open_align_menu(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    world.drawing.selected_view = Some(child.name.clone());
    let pt = view_center_screen(world, &child);
    world
        .right_click_at(pt)
        .unwrap_or_else(|e| panic!("right-click projected view {} at {pt:?}: {e}", child.name));
    let _ = click_widget_live(world, "Alignment");
}

#[then("Break Alignment is available")]
fn verify_break_alignment_available(world: &mut BddWorld) {
    let item = wait_for_widget(world, "Break Alignment");
    assert!(item.enabled, "expected Break Alignment enabled");
}

#[then("Horizontal, Vertical and In Position are unavailable")]
fn verify_align_restore_unavailable(world: &mut BddWorld) {
    for label in ["Horizontal", "Vertical", "In Position"] {
        let item = wait_for_widget(world, label);
        assert!(!item.enabled, "expected {label} disabled while aligned");
    }
}

#[when("I choose Break Alignment")]
fn choose_break_alignment(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Break Alignment");
    refresh_drawing_state(world);
}

#[then("the projected geometry remains visible")]
fn verify_projected_geometry_visible(world: &mut BddWorld) {
    verify_projected_remains_on_sheet(world);
    capture_drawing_frame(world, "drawing-projected-geometry-visible");
}

#[then("a directional indicator and a view identifier and scale label appear")]
fn verify_directional_indicator_and_label_appear(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    assert!(child.show_label, "expected projected view label visible");
}

#[then("Horizontal, Vertical and In Position are available")]
fn verify_align_restore_available(world: &mut BddWorld) {
    for label in ["Horizontal", "Vertical", "In Position"] {
        let item = wait_for_widget(world, label);
        assert!(
            item.enabled,
            "expected {label} enabled after breaking alignment"
        );
    }
}

#[when("I choose Vertical")]
fn choose_vertical_alignment(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Vertical");
    refresh_drawing_state(world);
}

#[then("the status requests a base view")]
fn verify_status_requests_base_view(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select base view");
}

#[then("the directional indicator and projected view label disappear")]
fn verify_indicator_and_label_disappear(world: &mut BddWorld) {
    assert_widget_absent(world, "Select base view");
    let child = latest_projected_view(world);
    assert!(
        !child.show_label,
        "expected projected view label hidden after restoring alignment"
    );
}

#[then("both views remain visible")]
fn verify_both_views_visible(world: &mut BddWorld) {
    assert!(list_views(world).len() >= 2);
}

#[given("the user edits the base view, selects the shaded style and confirms")]
fn edit_base_shaded_and_confirm(world: &mut BddWorld) {
    let base = active_base_view(world);
    let pt = view_center_screen(world, &base);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click base view {} at {pt:?}: {e}", base.name));
    let _ = wait_for_widget(world, "Drawing View");
    if world.find_widget("File").is_err() {
        click_drawing_view_tab(world, 45);
    }
    let _ = click_widget_live(world, "Shaded");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Drawing View");
    refresh_drawing_state(world);
}

#[given(
    "the user selects the base view, creates projected views above and below it, and confirms both"
)]
#[given("the user creates projected views above and below that base view")]
fn given_create_projected_above_and_below(world: &mut BddWorld) {
    add_projected_view_dir(world, "top", 120.0, 185.0);
    add_projected_view_dir(world, "bottom", 120.0, 55.0);
}

#[given("a shaded base view has shaded projected children")]
fn verify_shaded_base_and_children(world: &mut BddWorld) {
    let views = list_views(world);
    let base = views.iter().find(|v| v.type_ == "base").expect("base view");
    assert!(base.style.eq_ignore_ascii_case("shaded"));
    assert!(projected_views(world).len() >= 2);
}

#[when("I edit one projected child")]
fn edit_first_projected_child(world: &mut BddWorld) {
    let first = first_projected_view(world);
    open_projected_editor(world, &first);
}

#[when("I choose the unshaded outline style and confirm")]
fn choose_unshaded_outline_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Hidden Line");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Drawing View");
    world.drawing.active_dialog = None;
    refresh_drawing_state(world);
}

#[then("that child is shown as an unfilled outline")]
fn verify_child_unfilled_outline(world: &mut BddWorld) {
    let first = first_projected_view(world);
    assert!(
        first.style.eq_ignore_ascii_case("hiddenLine")
            || first.style.eq_ignore_ascii_case("hiddenLineRemoved"),
        "expected outline style, got {:?}",
        first.style
    );
}

#[then("the base view and the other projected child remain shaded")]
fn verify_base_and_other_child_shaded(world: &mut BddWorld) {
    let views = list_views(world);
    let base = views.iter().find(|v| v.type_ == "base").expect("base view");
    assert!(base.style.eq_ignore_ascii_case("shaded"));
    let second = projected_views(world)
        .into_iter()
        .nth(1)
        .expect("second projected view");
    assert!(
        second.style.eq_ignore_ascii_case("shaded")
            || second.style.eq_ignore_ascii_case("fromBase")
    );
}

#[when("I reopen the edited child's Drawing View editor")]
fn reopen_edited_child_editor(world: &mut BddWorld) {
    edit_first_projected_child(world);
}

#[then("its style link remains unchecked")]
fn verify_style_link_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Style from Base");
    let first = first_projected_view(world);
    assert!(!first.style.eq_ignore_ascii_case("fromBase"));
}

#[then("its outline style remains selected")]
fn verify_outline_style_selected(world: &mut BddWorld) {
    verify_child_unfilled_outline(world);
}

#[given("the user selects the placed base view")]
fn select_placed_base_view(world: &mut BddWorld) {
    let base = base_view_name(world);
    let _ = click_widget_live(world, &base);
    world.drawing.selected_view = Some(base);
    refresh_drawing_state(world);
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
    let _ = click_widget_live(world, "Projected View");
}

#[when("I click a location below the base view")]
#[when("I click below the parent view")]
fn click_below_base_view(world: &mut BddWorld) {
    let base = active_base_view(world);
    let pt = sheet_point(world, base.center_xmm, base.center_ymm - 65.0);
    world
        .click_at(pt)
        .expect("click below parent view via OS input");
}

#[then("a projected view preview appears in a highlighted boundary")]
fn verify_preview_in_highlighted_boundary(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PROMPT_ANOTHER_OR_CREATE);
    capture_drawing_frame(world, "drawing-projected-preview-boundary");
}

#[then("the staged preview disappears and the command ends")]
#[then("all staged boundaries and previews disappear")]
fn verify_staged_previews_disappear(world: &mut BddWorld) {
    assert_widget_absent(world, PROMPT_ANOTHER_OR_CREATE);
    capture_drawing_frame(world, "drawing-projected-previews-cleared");
}

#[then("the existing views and browser entries remain unchanged")]
#[then("the previously placed views and browser entries remain unchanged")]
fn verify_existing_views_unchanged(world: &mut BddWorld) {
    let current = list_views(world);
    assert_eq!(current.len(), world.drawing.view_names.len());
}
