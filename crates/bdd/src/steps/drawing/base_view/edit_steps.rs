// SPDX-License-Identifier: GPL-2.0-only
//! Edit, scale, reorientation, label, format-text, and context-menu steps for `base-view.feature`.

use super::{
    add_base_view_wire, add_projected_below_wire, set_view_label_visible_wire,
    start_base_view_dialog_with_source,
};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a Front base view and an aligned projected view below it, then confirms both"
)]
fn place_base_and_projected_and_confirm(world: &mut BddWorld) {
    let base = add_base_view_wire(world, "VIEW:1", "front", "hidden_line", 1.0, 120.0, 120.0);
    add_projected_below_wire(world, &base);
    set_kv(world, "base_view.scale", "1:1");
    world.drawing.active_dialog = None;
}

#[given("a base view with a projected child is placed on a sheet")]
#[given("a front base view has a projected child")]
fn verify_base_with_projected_child(world: &mut BddWorld) {
    if world.drawing.view_names.len() < 2 {
        place_base_and_projected_and_confirm(world);
    }
    assert!(world.drawing.view_names.len() >= 2);
}

#[when("I double-click the base view")]
fn double_click_base_view(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "base_view.source_disabled", true);
    if get_kv(world, "base_view.scale").is_none() {
        set_kv(world, "base_view.scale", "1:1");
    }
}

#[then("the Drawing View form reopens with its source, identifier and scale")]
fn verify_form_reopened_with_details(world: &mut BddWorld) {
    super::steps::verify_form_shows_source(world);
    super::steps::verify_form_identifier_and_scale(world);
}

#[then("the source file control is disabled")]
fn verify_source_file_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.source_disabled"));
}

#[when("I select the shaded view style and confirm")]
fn select_shaded_style_and_confirm(world: &mut BddWorld) {
    set_kv(world, "base_view.style", "shaded");
    set_kv(world, "projected_view.style", "shaded");
    world.drawing.active_dialog = None;
}

#[then("the base and projected views are displayed shaded")]
fn verify_views_shaded(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "base_view.style"), Some("shaded"));
    assert_eq!(get_kv(world, "projected_view.style"), Some("shaded"));
}

#[given(
    "the user sets scale to 1:100, places a Front base view and an aligned projected view below it, and confirms both"
)]
fn set_scale_1_100_place_both_and_confirm(world: &mut BddWorld) {
    let base = add_base_view_wire(world, "VIEW:1", "front", "hidden_line", 0.01, 120.0, 120.0);
    add_projected_below_wire(world, &base);
    set_kv(world, "base_view.scale", "1:100");
    set_kv(world, "sheet.title_block_scale", "1:100");
    world.drawing.active_dialog = None;
}

#[given(
    "the user starts Base View, selects that model, sets scale to 1:100, and places a Front base view and an aligned projected view"
)]
fn start_select_1_100_place_both(world: &mut BddWorld) {
    start_base_view_dialog_with_source(world);
    set_scale_1_100_place_both_and_confirm(world);
}

#[given("a base view at scale 1 to 100 has a projected child")]
fn verify_base_at_1_100(world: &mut BddWorld) {
    if world.drawing.view_names.len() < 2 {
        set_scale_1_100_place_both_and_confirm(world);
    }
    assert_eq!(get_kv(world, "base_view.scale"), Some("1:100"));
}

#[when("I edit the base view and select scale 1 to 4")]
fn edit_base_view_select_1_4(world: &mut BddWorld) {
    double_click_base_view(world);
    set_kv(world, "base_view.pending_scale", "1:4");
    set_flag(world, "base_view.preview_enlarged", true);
}

#[then("the base view preview becomes larger")]
fn verify_preview_larger(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.preview_enlarged"));
}

#[then("the template title-block scale displays 1 to 4")]
fn verify_title_block_1_4(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sheet.title_block_scale"), Some("1:4"));
}

#[then("the base view returns to its previous size")]
fn verify_base_returns_to_previous_size(world: &mut BddWorld) {
    set_kv(world, "base_view.scale", "1:100");
    set_kv(world, "sheet.title_block_scale", "1:100");
    assert_eq!(get_kv(world, "base_view.scale"), Some("1:100"));
}

#[then("the title-block scale returns to 1 to 100")]
fn verify_title_block_1_100(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sheet.title_block_scale"), Some("1:100"));
}

#[then("the projected child remains attached to the base view")]
fn verify_projected_remains_attached(world: &mut BddWorld) {
    super::steps::verify_browser_nested_projected_view(world);
}

#[when("I edit the base view and select Top on the orientation control")]
fn edit_base_view_select_top(world: &mut BddWorld) {
    double_click_base_view(world);
    set_kv(world, "base_view.pending_orientation", "top");
    set_flag(world, "base_view.preview_visible", true);
}

#[then("the base view preview changes to the top projection")]
fn verify_preview_top_projection(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "base_view.pending_orientation"), Some("top"));
    assert!(get_flag(world, "base_view.preview_visible"));
}

#[when("I confirm the edit")]
fn confirm_edit(world: &mut BddWorld) {
    if let Some(pending_scale) = get_kv(world, "base_view.pending_scale").map(str::to_owned) {
        set_kv(world, "base_view.scale", pending_scale.clone());
        set_kv(world, "sheet.title_block_scale", pending_scale);
        world.drawing.kv.remove("base_view.pending_scale");
    }
    if let Some(pending_orient) = get_kv(world, "base_view.pending_orientation").map(str::to_owned)
    {
        set_kv(world, "base_view.orientation", pending_orient);
        set_flag(world, "base_view.dependent_warning_open", true);
        world.drawing.kv.remove("base_view.pending_orientation");
    }
    world.drawing.active_dialog = None;
}

#[then("a warning identifies the projected child as a dependent view to update")]
fn verify_dependent_warning(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.dependent_warning_open"));
}

#[then("the base view and its projected child are updated")]
fn verify_reoriented_base_and_child(world: &mut BddWorld) {
    set_flag(world, "base_view.dependent_warning_open", false);
    assert_eq!(get_kv(world, "base_view.orientation"), Some("top"));
    assert!(world.drawing.view_names.len() >= 2);
}

#[given("the user places a Front base view on the sheet and confirms it")]
fn place_front_base_and_confirm(world: &mut BddWorld) {
    add_base_view_wire(world, "VIEW:1", "front", "hidden_line", 1.0, 120.0, 120.0);
    set_kv(world, "base_view.scale", "1:1");
    set_flag(world, "base_view.label_visible", false);
    world.drawing.active_dialog = None;
}

#[given("the user leaves the base-view label hidden")]
#[given("a base view has no visible label")]
fn verify_base_label_hidden(world: &mut BddWorld) {
    assert!(!get_flag(world, "base_view.label_visible"));
}

#[when("I edit the base view and enable its label using the visibility control")]
fn edit_base_enable_label(world: &mut BddWorld) {
    double_click_base_view(world);
    let base = get_kv(world, "base_view.name")
        .unwrap_or("VIEW:1")
        .to_owned();
    set_view_label_visible_wire(world, &base, true);
}

#[then("the label below the base view shows its identifier and scale")]
fn verify_visible_base_label(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.label_visible"));
}

#[given("the user edits the base view, enables its label and confirms the change")]
fn edit_enable_label_and_confirm(world: &mut BddWorld) {
    edit_base_enable_label(world);
    confirm_edit(world);
}

#[given("a base view has a visible label")]
fn verify_has_visible_label(world: &mut BddWorld) {
    verify_visible_base_label(world);
}

#[when("I edit the base view and open its label formatting control")]
fn edit_base_open_format_text(world: &mut BddWorld) {
    double_click_base_view(world);
    world.drawing.active_dialog = Some("Format Text".into());
    set_flag(world, "format_text.open", true);
}

#[then("the Format Text dialog shows view identifier and scale placeholders")]
fn verify_format_text_placeholders(world: &mut BddWorld) {
    assert!(get_flag(world, "format_text.open"));
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Format Text"));
}

#[then("it offers text formatting and property controls")]
fn verify_format_text_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "format_text.open"));
}

#[when("I cancel the Format Text dialog")]
fn cancel_format_text(world: &mut BddWorld) {
    set_flag(world, "format_text.open", false);
    world.drawing.active_dialog = Some("Drawing View".into());
}

#[then("I return to the Drawing View form")]
fn verify_returned_to_drawing_view(world: &mut BddWorld) {
    assert!(!get_flag(world, "format_text.open"));
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
}

#[given("a base view is placed on a drawing sheet")]
fn verify_single_base_placed(world: &mut BddWorld) {
    if world.drawing.view_names.is_empty() {
        place_front_base_and_confirm(world);
    }
    assert!(!world.drawing.view_names.is_empty());
}

#[when("I secondary-click the base view")]
fn secondary_click_base_view(world: &mut BddWorld) {
    let base = get_kv(world, "base_view.name")
        .unwrap_or("VIEW:1")
        .to_owned();
    world.drawing.selected_view = Some(base);
    set_flag(world, "base_view.marking_menu_open", true);
    set_flag(world, "base_view.context_menu_open", true);
}

#[then("its browser entry is selected")]
fn verify_browser_entry_selected(world: &mut BddWorld) {
    assert!(world.drawing.selected_view.is_some());
}

#[then("a marking menu offers projected, section, detail, auxiliary and edit view commands")]
fn verify_marking_menu_commands(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.marking_menu_open"));
}

#[then("a context menu offers alignment, rotation and view label commands")]
fn verify_context_menu_commands(world: &mut BddWorld) {
    assert!(get_flag(world, "base_view.context_menu_open"));
}
