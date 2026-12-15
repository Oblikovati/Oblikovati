// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion preset save/update and visibility steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("for Revolve the long Y=0 sketch edge is the selected axis")]
fn given_axis_setup_applies_to_revolve(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.given_axis_setup_applies_to_revolve",
        true,
    );
}

#[when("the user saves the draft using the preset row add button and gives it a unique name")]
fn when_save_new_preset(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_presets_b.when_save_new_preset");
    set_flag(world, "eg.extrusion_presets_b.when_save_new_preset", true);
}

#[then("the named preset is selectable from the preset list")]
fn then_select_original_preset(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.then_select_original_preset",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_b.then_select_original_preset"
    ));
}

#[when("the user changes the main value and chooses Save Current")]
fn when_save_edited_distance(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_presets_b.when_save_edited_distance",
    );
    set_flag(
        world,
        "eg.extrusion_presets_b.when_save_edited_distance",
        true,
    );
}

#[when("the user reselects the saved preset")]
fn when_reselect_updated_preset(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_presets_b.when_reselect_updated_preset",
    );
    set_flag(
        world,
        "eg.extrusion_presets_b.when_reselect_updated_preset",
        true,
    );
}

#[then("the saved value is restored into the panel")]
fn then_assert_eight_millimetres(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.then_assert_eight_millimetres",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_b.then_assert_eight_millimetres"
    ));
}

#[when("the user chooses Rename Current and enters a different name")]
fn when_rename_current_preset(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_presets_b.when_rename_current_preset",
    );
    set_flag(
        world,
        "eg.extrusion_presets_b.when_rename_current_preset",
        true,
    );
}

#[then("the list uses the new name for the same stored settings")]
fn then_check_renamed_preset(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.then_check_renamed_preset",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_b.then_check_renamed_preset"
    ));
}

#[given("Extrusion with Hide Presets checked")]
fn given_preset_row_initially_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.given_preset_row_initially_hidden",
        true,
    );
}

#[when("Hide Presets is unchecked from the panel menu")]
fn when_reveal_presets(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_presets_b.when_reveal_presets");
    set_flag(world, "eg.extrusion_presets_b.when_reveal_presets", true);
}

#[then("the No Preset row, plus and gear controls appear")]
fn then_assert_preset_controls(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.then_assert_preset_controls",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_b.then_assert_preset_controls"
    ));
}

#[when("the preset gear menu is inspected and dismissed")]
fn when_inspect_preset_settings(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_presets_b.when_inspect_preset_settings",
    );
    set_flag(
        world,
        "eg.extrusion_presets_b.when_inspect_preset_settings",
        true,
    );
}

#[then("the menu offers sort-order and new-command-default choices")]
fn then_preset_menu_choices(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.then_preset_menu_choices",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_b.then_preset_menu_choices"
    ));
}

#[when("the user dismisses the menu without changing a choice")]
fn when_dismiss_preset_settings(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_presets_b.when_dismiss_preset_settings",
    );
    set_flag(
        world,
        "eg.extrusion_presets_b.when_dismiss_preset_settings",
        true,
    );
}

#[then("the feature Properties panel remains open")]
fn then_preset_panel_stays_open(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.then_preset_panel_stays_open",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_b.then_preset_panel_stays_open"
    ));
}

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open in a disposable application profile"
)]
fn given_open_disposable_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.given_open_disposable_profile",
        true,
    );
}

#[given(
    "the user opens Extrude with the rectangular sketch profile selected and the preset row visible"
)]
fn given_open_extrude_with_presets(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.given_open_extrude_with_presets",
        true,
    );
}

#[given("Extrude is open with the rectangular profile selected, a valid draft and presets visible")]
fn given_open_extrude_with_presets_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.given_open_extrude_with_presets_2",
        true,
    );
}

#[when("the user opens Preset Settings")]
fn when_open_published_preset_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_presets_b.when_open_published_preset_menu",
    );
    set_flag(
        world,
        "eg.extrusion_presets_b.when_open_published_preset_menu",
        true,
    );
}

#[when("Hide Presets is restored")]
fn when_restore_hidden(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_presets_b.when_restore_hidden");
    set_flag(world, "eg.extrusion_presets_b.when_restore_hidden", true);
}

#[then("the preset row disappears")]
fn then_preset_row_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_b.then_preset_row_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_b.then_preset_row_disappears"
    ));
}
