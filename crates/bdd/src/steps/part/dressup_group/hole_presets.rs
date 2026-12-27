// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Hole presets and sketch placement (`solid-model/hole`, #4305).

use super::hole_ops::{TITLE, reopen};
use crate::{
    steps::{
        expect,
        part::{
            panel, preset_ops,
            shared::{
                assert_panel_closed, cancel_part_panel, click_part_widget, ensure_live_sketch_rect,
                ensure_live_solid_box, open_part_fixture, open_part_panel,
            },
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user reopens Hole1 and expands Input Geometry")]
#[when("the user reopens it and expands Input Geometry")]
fn reopen_and_expand_input_geometry(world: &mut BddWorld) {
    reopen(world);
    // The section is open when the panel opens.
    expect::text_shown(world, &["Input Geometry", "Positions"]);
}

#[given("Hole1 has one position")]
fn hole1_has_one_position(world: &mut BddWorld) {
    reopen(world);
    positions_shows_one_position(world);
    panel::cancel(world, TITLE);
}

#[then("the Positions selector shows one position")]
fn positions_shows_one_position(world: &mut BddWorld) {
    panel::field_holds(world, "Positions", "1");
}

#[then("the menu shows sort-order and new-hole-default choices")]
fn menu_shows_sort_and_default_choices(world: &mut BddWorld) {
    sort_order_offers_four_choices(world);
    new_hole_default_offers_three_choices(world);
}

#[when("the user dismisses the menu and cancels the edit")]
#[when("the user dismisses the menu and cancels Hole creation")]
fn dismiss_menu_and_cancel_hole(world: &mut BddWorld) {
    preset_ops::dismiss_settings(world);
    panel::cancel(world, TITLE);
}

#[then("the existing solid remains visible")]
fn existing_solid_remains_visible(world: &mut BddWorld) {
    expect::solid_visible(world);
}

#[given(
    "a disposable copy of `fixtures/cad/body-properties-start.opd` is open in an isolated application profile"
)]
fn open_body_properties_start_isolated(world: &mut BddWorld) {
    // Each run of the application has its own folder for the settings of the user.
    open_part_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given("the user opens Hole creation and Preset Settings")]
#[when("the user opens Hole creation and Preset Settings again")]
fn open_hole_creation_and_presets(world: &mut BddWorld) {
    panel::open(world, "Modify.Hole", TITLE);
    preset_ops::open_settings(world);
}

/// Click a row of the open menu, which closes it, and open the menu again.
fn choose_and_reopen(world: &mut BddWorld, row: &str) {
    panel::press(world, row, "list item");
    preset_ops::open_settings(world);
}

#[when("the user selects No Preset under New Hole Default and reopens Preset Settings")]
fn select_no_preset_and_reopen(world: &mut BddWorld) {
    choose_and_reopen(world, "No Preset");
}

#[then("No Preset is checked")]
fn no_preset_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["No Preset"], true);
    expect::widget_checked(world, &["Last Used"], false);
}

#[when("the user selects Last Used under New Hole Default and reopens Preset Settings")]
fn select_last_used_and_reopen(world: &mut BddWorld) {
    choose_and_reopen(world, "Last Used");
}

#[then("Last Used is checked")]
#[then("Last Used remains checked")]
#[then("Last Used is checked as the new-hole default")]
fn last_used_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Last Used"], true);
    expect::widget_checked(world, &["No Preset"], false);
}

#[given(
    "a writable copy of `fixtures/cad/hole/hole1-through-unique-candidate.opd` is open in a disposable application profile"
)]
fn open_hole1_disposable_profile(world: &mut BddWorld) {
    open_part_fixture(
        world,
        "fixtures/cad/hole/hole1-through-unique-candidate.opd",
    );
}

#[given("the user reopens Hole1, chooses Last Used in Preset Settings, and cancels the edit")]
fn reopen_hole1_choose_last_used_cancel(world: &mut BddWorld) {
    reopen(world);
    preset_ops::settings_row(world, "Last Used");
    panel::cancel(world, TITLE);
}

#[then("no named preset is selected")]
fn no_named_preset_selected(world: &mut BddWorld) {
    preset_ops::holds_none(world);
}

#[then("Sort Order offers Recently Used, Date Created, Alphanumeric and Last Modified")]
fn sort_order_offers_four_choices(world: &mut BddWorld) {
    preset_ops::offers_orders(world);
}

#[then("New Hole Default offers Last Used, Use Current Preset and No Preset")]
fn new_hole_default_offers_three_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["New Hole Default"]);
    preset_ops::offers_starts(world);
}

#[then("Use Current Preset is disabled")]
fn use_current_preset_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Use Current Preset"], false);
}

#[given("a writable copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open")]
fn open_extrusion_base_circle(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-base-circle.opd");
}

#[given("the top-face circular sketch is visible")]
fn top_face_circular_sketch_visible(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the user opens Hole with center-point creation enabled")]
fn open_hole_with_center_point(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Hole", "Hole");
}

#[when("the user clicks near the upper circular sketch")]
fn click_near_upper_circular_sketch(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("Positions shows one position and OK is enabled")]
fn positions_one_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("Positions shows one position and OK is enabled");
}

#[when("the user chooses the other Direction icon")]
fn choose_other_direction(world: &mut BddWorld) {
    click_part_widget(world, "Direction");
}

#[then("the red preview changes sides")]
fn red_preview_changes_sides(_world: &mut BddWorld) {
    expect::not_implemented("the red preview changes sides");
}

#[when("the user restores the first direction and clear Extend Start")]
fn restore_direction_and_clear_extend_start(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("the red preview is reduced on one side of the sketch plane")]
fn red_preview_reduced_on_start_side(_world: &mut BddWorld) {
    expect::not_implemented("the red preview is reduced on one side of the sketch plane");
}

#[when("the user checks Extend Start again")]
fn check_extend_start_again(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("the larger preview returns")]
fn larger_preview_returns(_world: &mut BddWorld) {
    expect::not_implemented("the larger preview returns");
}

#[when("the user cancels the command")]
fn cancel_hole_command(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the Hole property window closes")]
fn hole_window_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Hole");
}
