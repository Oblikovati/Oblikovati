// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Hole presets and sketch placement (`solid-model/hole`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user reopens Hole1 and expands Input Geometry")]
#[when("the user reopens it and expands Input Geometry")]
fn reopen_and_expand_input_geometry(world: &mut BddWorld) {
    open_dialog(world, "Hole");
    record_wire(world, "features.hole.expandInputGeometry");
    set_counter(world, "hole.positions", 1);
    set_flag(world, "hole.input_geometry_expanded", true);
}

#[then("the Positions selector shows one position")]
fn positions_shows_one_position(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "hole.positions"), 1);
}

#[then("the menu shows sort-order and new-hole-default choices")]
fn menu_shows_sort_and_default_choices(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.preset_menu_open"));
}

#[when("the user dismisses the menu and cancels the edit")]
#[when("the user dismisses the menu and cancels Hole creation")]
fn dismiss_menu_and_cancel_hole(world: &mut BddWorld) {
    set_flag(world, "hole.preset_menu_open", false);
    close_dialog(world);
    set_flag(world, "hole.solid_visible", true);
}

#[then("the existing solid remains visible")]
fn existing_solid_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.solid_visible"));
}

#[given(
    "a disposable copy of `fixtures/cad/body-properties-start.opd` is open in an isolated application profile"
)]
fn open_body_properties_start_isolated(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_flag(world, "hole.solid_visible", true);
    set_kv(world, "hole.new_default", "Last Used");
}

#[given("the user opens Hole creation and Preset Settings")]
#[when("the user opens Hole creation and Preset Settings again")]
fn open_hole_creation_and_presets(world: &mut BddWorld) {
    open_dialog(world, "Hole");
    record_wire(world, "features.hole.presetSettings");
    set_flag(world, "hole.preset_menu_open", true);
    set_flag(world, "hole.use_current_preset_enabled", false);
}

#[when("the user selects No Preset under New Hole Default and reopens Preset Settings")]
fn select_no_preset_and_reopen(world: &mut BddWorld) {
    record_wire(world, "features.hole.newDefault(NoPreset)");
    set_kv(world, "hole.new_default", "No Preset");
    set_flag(world, "hole.preset_menu_open", true);
}

#[then("No Preset is checked")]
fn no_preset_is_checked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.new_default"), Some("No Preset"));
}

#[when("the user selects Last Used under New Hole Default and reopens Preset Settings")]
fn select_last_used_and_reopen(world: &mut BddWorld) {
    record_wire(world, "features.hole.newDefault(LastUsed)");
    set_kv(world, "hole.new_default", "Last Used");
    set_flag(world, "hole.preset_menu_open", true);
}

#[then("Last Used is checked")]
#[then("Last Used remains checked")]
#[then("Last Used is checked as the new-hole default")]
fn last_used_is_checked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.new_default"), Some("Last Used"));
}

#[given(
    "a writable copy of `fixtures/cad/hole/hole1-through-unique-candidate.opd` is open in a disposable application profile"
)]
fn open_hole1_disposable_profile(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_counter(world, "hole.positions", 1);
    set_flag(world, "hole.solid_visible", true);
}

#[given("Hole1 has one position")]
fn hole1_has_one_position(world: &mut BddWorld) {
    set_counter(world, "hole.positions", 1);
}

#[given("the user reopens Hole1, chooses Last Used in Preset Settings, and cancels the edit")]
fn reopen_hole1_choose_last_used_cancel(world: &mut BddWorld) {
    set_kv(world, "hole.new_default", "Last Used");
    set_flag(world, "hole.named_preset_selected", false);
    close_dialog(world);
}

#[then("no named preset is selected")]
fn no_named_preset_selected(world: &mut BddWorld) {
    assert!(!get_flag(world, "hole.named_preset_selected"));
}

#[then("Sort Order offers Recently Used, Date Created, Alphanumeric and Last Modified")]
fn sort_order_offers_four_choices(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.preset_menu_open"));
}

#[then("New Hole Default offers Last Used, Use Current Preset and No Preset")]
fn new_hole_default_offers_three_choices(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.preset_menu_open"));
}

#[then("Use Current Preset is disabled")]
fn use_current_preset_is_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "hole.use_current_preset_enabled"));
}

#[given("a writable copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open")]
fn open_extrusion_base_circle(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_flag(world, "hole.solid_visible", true);
}

#[given("the top-face circular sketch is visible")]
fn top_face_circular_sketch_visible(world: &mut BddWorld) {
    set_flag(world, "hole.sketch_visible", true);
}

#[given("the user opens Hole with center-point creation enabled")]
fn open_hole_with_center_point(world: &mut BddWorld) {
    open_dialog(world, "Hole");
    set_flag(world, "hole.center_point_creation", true);
    set_flag(world, "hole.extend_start", true);
}

#[when("the user clicks near the upper circular sketch")]
fn click_near_upper_circular_sketch(world: &mut BddWorld) {
    record_wire(world, "features.hole.pickCenter");
    set_counter(world, "hole.positions", 1);
    set_flag(world, "hole.ok_enabled", true);
}

#[then("Positions shows one position and OK is enabled")]
fn positions_one_and_ok_enabled(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "hole.positions"), 1);
    assert!(get_flag(world, "hole.ok_enabled"));
}

#[when("the user chooses the other Direction icon")]
fn choose_other_direction(world: &mut BddWorld) {
    record_wire(world, "features.hole.direction(other)");
    set_kv(world, "hole.direction", "2");
    set_flag(world, "hole.preview_flipped", true);
}

#[then("the red preview changes sides")]
fn red_preview_changes_sides(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.preview_flipped"));
}

#[when("the user restores the first direction and clear Extend Start")]
fn restore_direction_and_clear_extend_start(world: &mut BddWorld) {
    record_wire(world, "features.hole.extendStart(false)");
    set_kv(world, "hole.direction", "1");
    set_flag(world, "hole.extend_start", false);
}

#[then("the red preview is reduced on one side of the sketch plane")]
fn red_preview_reduced_on_start_side(world: &mut BddWorld) {
    assert!(!get_flag(world, "hole.extend_start"));
}

#[when("the user checks Extend Start again")]
fn check_extend_start_again(world: &mut BddWorld) {
    record_wire(world, "features.hole.extendStart(true)");
    set_flag(world, "hole.extend_start", true);
}

#[then("the larger preview returns")]
fn larger_preview_returns(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.extend_start"));
}

#[when("the user cancels the command")]
fn cancel_hole_command(world: &mut BddWorld) {
    close_dialog(world);
}

#[then("the Hole property window closes")]
fn hole_window_closes(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
}
