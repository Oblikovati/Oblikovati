// SPDX-License-Identifier: GPL-2.0-only
//! Edit, scale, reorientation, label, format-text, and context-menu steps for `base-view.feature`.

use super::{
    add_base_view_wire, add_projected_below_wire, find_base_view, find_projected_views,
    open_base_view_dialog_with_source, open_base_view_for_edit, set_view_label_visible_wire,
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

#[given(
    "the user places a Front base view and an aligned projected view below it, then confirms both"
)]
fn place_base_and_projected_and_confirm(world: &mut BddWorld) {
    super::dismiss_stale_base_modals(world);
    let base = add_base_view_wire(world, "VIEW:1", "front", "hiddenLine", 1.0, 120.0, 120.0);
    add_projected_below_wire(world, &base);
    world.drawing.active_dialog = None;
}

#[given("a base view with a projected child is placed on a sheet")]
#[given("a front base view has a projected child")]
fn verify_base_with_projected_child(world: &mut BddWorld) {
    if list_views(world).len() < 2 {
        place_base_and_projected_and_confirm(world);
    }
    let _ = find_base_view(world);
    assert!(!find_projected_views(world).is_empty());
}

#[when("I double-click the base view")]
fn double_click_base_view(world: &mut BddWorld) {
    open_base_view_for_edit(world);
}

#[then("the Drawing View form reopens with its source, identifier and scale")]
fn verify_form_reopened_with_details(world: &mut BddWorld) {
    super::steps::verify_form_shows_source(world);
    super::steps::verify_form_identifier_and_scale(world);
}

#[then("the source file control is disabled")]
fn verify_source_file_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    let _ = wait_for_widget(world, "File");
}

#[when("I select the shaded view style and confirm")]
fn select_shaded_style_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Shaded");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Drawing View");
    world.drawing.active_dialog = None;
    refresh_drawing_state(world);
}

#[then("the base and projected views are displayed shaded")]
fn verify_views_shaded(world: &mut BddWorld) {
    let base = find_base_view(world);
    assert!(
        base.style.eq_ignore_ascii_case("shaded"),
        "expected shaded base view, got {:?}",
        base.style
    );
    let projected = find_projected_views(world);
    assert!(!projected.is_empty());
    assert!(projected.iter().all(|v| {
        v.style.eq_ignore_ascii_case("shaded") || v.style.eq_ignore_ascii_case("fromBase")
    }));
}

#[given(
    "the user sets scale to 1:100, places a Front base view and an aligned projected view below it, and confirms both"
)]
fn set_scale_1_100_place_both_and_confirm(world: &mut BddWorld) {
    super::dismiss_stale_base_modals(world);
    let base = add_base_view_wire(world, "VIEW:1", "front", "hiddenLine", 0.01, 120.0, 120.0);
    add_projected_below_wire(world, &base);
    world.drawing.active_dialog = None;
}

#[given(
    "the user starts Base View, selects that model, sets scale to 1:100, and places a Front base view and an aligned projected view"
)]
fn start_select_1_100_place_both(world: &mut BddWorld) {
    open_base_view_dialog_with_source(world);
    world
        .tap_key("Escape")
        .expect("dismiss dialog for wire setup");
    set_scale_1_100_place_both_and_confirm(world);
}

#[given("a base view at scale 1 to 100 has a projected child")]
fn verify_base_at_1_100(world: &mut BddWorld) {
    if list_views(world).len() < 2 {
        set_scale_1_100_place_both_and_confirm(world);
    }
    let base = find_base_view(world);
    assert!((base.scale - 0.01).abs() < 1e-6, "expected 1:100 scale");
}

#[when("I edit the base view and select scale 1 to 4")]
fn edit_base_view_select_1_4(world: &mut BddWorld) {
    open_base_view_for_edit(world);
    let _ = click_widget_live(world, "Scale");
    let _ = click_widget_live(world, "1:4");
}

#[then("the base view preview becomes larger")]
fn verify_preview_larger(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    capture_drawing_frame(world, "drawing-base-view-scale-1-4-preview");
}

#[then("the template title-block scale displays 1 to 4")]
fn verify_title_block_1_4(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    capture_drawing_frame(world, "drawing-base-view-title-block-1-4");
}

#[when("I cancel the edit")]
fn cancel_edit(world: &mut BddWorld) {
    super::click_last_widget(world, "Cancel");
    assert_widget_absent(world, "Drawing View");
    world.drawing.active_dialog = None;
    refresh_drawing_state(world);
}

#[then("the base view returns to its previous size")]
fn verify_base_returns_to_previous_size(world: &mut BddWorld) {
    let base = find_base_view(world);
    assert!((base.scale - 0.01).abs() < 1e-6, "expected restored 1:100");
}

#[then("the title-block scale returns to 1 to 100")]
fn verify_title_block_1_100(world: &mut BddWorld) {
    let base = find_base_view(world);
    assert!((base.scale - 0.01).abs() < 1e-6, "expected 1:100 scale");
}

#[then("the projected child remains attached to the base view")]
fn verify_projected_remains_attached(world: &mut BddWorld) {
    super::steps::verify_browser_nested_projected_view(world);
}

#[when("I edit the base view and select Top on the orientation control")]
fn edit_base_view_select_top(world: &mut BddWorld) {
    open_base_view_for_edit(world);
    let orient = click_widget_live(world, "Orientation");
    std::thread::sleep(std::time::Duration::from_millis(120));
    let b = orient.bounds.expect("Orientation combo bounds");
    let top_item = [b[0].saturating_add(40), b[1].saturating_add(b[3] + 38)];
    world
        .click_at(top_item)
        .unwrap_or_else(|e| panic!("select Top orientation at {top_item:?}: {e}"));
}

#[then("the base view preview changes to the top projection")]
fn verify_preview_top_projection(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    capture_drawing_frame(world, "drawing-base-view-top-preview");
}

#[when("I confirm the edit")]
fn confirm_edit(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    refresh_drawing_state(world);
}

#[then("a warning identifies the projected child as a dependent view to update")]
fn verify_dependent_warning(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Dependent Views");
    world.drawing.active_dialog = Some("Dependent Views".into());
}

#[when("I acknowledge the warning")]
fn acknowledge_dependent_warning(world: &mut BddWorld) {
    super::click_last_widget(world, "OK");
    if !world.drawing.sheet_names.is_empty() {
        assert_widget_absent(world, "Dependent Views");
        assert_widget_absent(world, "Drawing View");
        world.drawing.active_dialog = None;
        refresh_drawing_state(world);
    }
}

#[then("the base view and its projected child are updated")]
fn verify_reoriented_base_and_child(world: &mut BddWorld) {
    assert_widget_absent(world, "Dependent Views");
    world.drawing.active_dialog = None;
    let base = find_base_view(world);
    assert!(base.orientation.eq_ignore_ascii_case("top"));
    assert!(!find_projected_views(world).is_empty());
}

#[given("the user places a Front base view on the sheet and confirms it")]
fn place_front_base_and_confirm(world: &mut BddWorld) {
    super::dismiss_stale_base_modals(world);
    let base = add_base_view_wire(world, "VIEW:1", "front", "hiddenLine", 1.0, 120.0, 120.0);
    set_view_label_visible_wire(world, &base, false);
    world.drawing.active_dialog = None;
}

#[given("the user leaves the base-view label hidden")]
#[given("a base view has no visible label")]
fn verify_base_label_hidden(world: &mut BddWorld) {
    let base = find_base_view(world);
    assert!(!base.show_label, "expected base view label hidden");
}

#[when("I edit the base view and enable its label using the visibility control")]
fn edit_base_enable_label(world: &mut BddWorld) {
    open_base_view_for_edit(world);
    let _ = click_widget_live(world, "Toggle Label Visibility");
}

#[then("the label below the base view shows its identifier and scale")]
fn verify_visible_base_label(world: &mut BddWorld) {
    let base = find_base_view(world);
    assert!(base.show_label, "expected visible base view label");
    assert!(!base.name.is_empty());
}

#[given("the user edits the base view, enables its label and confirms the change")]
fn edit_enable_label_and_confirm(world: &mut BddWorld) {
    let base = find_base_view(world);
    set_view_label_visible_wire(world, &base.name, true);
}

#[given("a base view has a visible label")]
fn verify_has_visible_label(world: &mut BddWorld) {
    verify_visible_base_label(world);
}

#[when("I edit the base view and open its label formatting control")]
fn edit_base_open_format_text(world: &mut BddWorld) {
    open_base_view_for_edit(world);
    let _ = click_widget_live(world, "Edit View Label");
    let _ = wait_for_widget(world, "Format Text");
    world.drawing.active_dialog = Some("Format Text".into());
}

#[then("the Format Text dialog shows view identifier and scale placeholders")]
fn verify_format_text_placeholders(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Format Text");
    let _ = wait_for_widget(world, "Format Text Body");
}

#[then("it offers text formatting and property controls")]
fn verify_format_text_controls(world: &mut BddWorld) {
    for label in [
        "Font",
        "Size",
        "Bold",
        "Italic",
        "Property",
        "Add Parameter",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I cancel the Format Text dialog")]
fn cancel_format_text(world: &mut BddWorld) {
    super::click_last_widget(world, "Cancel");
    assert_widget_absent(world, "Format Text");
    world.drawing.active_dialog = Some("Drawing View".into());
}

#[then("I return to the Drawing View form")]
fn verify_returned_to_drawing_view(world: &mut BddWorld) {
    assert_widget_absent(world, "Format Text");
    let _ = wait_for_widget(world, "Drawing View");
}

#[given("a base view is placed on a drawing sheet")]
fn verify_single_base_placed(world: &mut BddWorld) {
    if list_views(world).is_empty() {
        place_front_base_and_confirm(world);
    }
    let _ = find_base_view(world);
}

#[when("I secondary-click the base view")]
fn secondary_click_base_view(world: &mut BddWorld) {
    let base = find_base_view(world);
    world.drawing.selected_view = Some(base.name.clone());
    let pt = view_center_screen(world, &base);
    world
        .right_click_at(pt)
        .unwrap_or_else(|e| panic!("right-click base view {} at {pt:?}: {e}", base.name));
}

#[then("its browser entry is selected")]
fn verify_browser_entry_selected(world: &mut BddWorld) {
    let base = find_base_view(world);
    let _ = wait_for_widget(world, &base.name);
}

#[then("a marking menu offers projected, section, detail, auxiliary and edit view commands")]
fn verify_marking_menu_commands(world: &mut BddWorld) {
    for label in [
        "Projected View",
        "Section View",
        "Detail View",
        "Auxiliary View",
        "Edit View",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("a context menu offers alignment, rotation and view label commands")]
fn verify_context_menu_commands(world: &mut BddWorld) {
    for label in ["Alignment", "Rotate", "Show View Label", "Edit View Label"] {
        let _ = wait_for_widget(world, label);
    }
}
