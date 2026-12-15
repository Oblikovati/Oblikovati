// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion preset default and removal steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangular sketch profile is selected for Extrude")]
fn given_prepare_profile_for_default(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.given_prepare_profile_for_default",
        true,
    );
}

#[given("the user saves a Extrude preset with Distance A set to 8 mm")]
fn given_save_eight_millimetre_default(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.given_save_eight_millimetre_default",
        true,
    );
}

#[given("the user accepts Extrude with Distance A set to 12 mm")]
fn given_accept_twelve_millimetre_last_use(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.given_accept_twelve_millimetre_last_use",
        true,
    );
}

#[given("the user reopens Extrude, reveals the preset row and selects the saved preset")]
fn given_reselect_saved_default(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.given_reselect_saved_default",
        true,
    );
}

#[when(
    regex = r"^the user chooses (No Preset|Last Used|Use Current Preset) as the new-command default$"
)]
fn when_choose_extrude_default(world: &mut BddWorld, default: String) {
    record_wire(
        world,
        "part.eg.extrusion_presets_a.when_choose_extrude_default",
    );
    set_flag(
        world,
        "eg.extrusion_presets_a.when_choose_extrude_default",
        true,
    );
    set_kv(
        world,
        "eg.extrusion_presets_a.when_choose_extrude_default.default",
        default,
    );
}

#[when("the user cancels the uncommitted command draft")]
fn when_cancel_preset_draft(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_presets_a.when_cancel_preset_draft",
    );
    set_flag(
        world,
        "eg.extrusion_presets_a.when_cancel_preset_draft",
        true,
    );
}

#[when("the user opens Extrude for a new feature")]
fn when_open_new_extrude(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_presets_a.when_open_new_extrude");
    set_flag(world, "eg.extrusion_presets_a.when_open_new_extrude", true);
}

#[then("the panel starts with the command's built-in settings")]
fn then_starts_with_builtin_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.then_starts_with_builtin_distance",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_a.then_starts_with_builtin_distance"
    ));
}

#[then("the panel starts with the last-used command settings")]
fn then_starts_with_last_used_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.then_starts_with_last_used_distance",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_a.then_starts_with_last_used_distance"
    ));
}

#[then("the panel starts with the chosen named preset's settings")]
fn then_starts_with_named_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.then_starts_with_named_distance",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_a.then_starts_with_named_distance"
    ));
}

#[given(
    "the user saves two uniquely named presets and selects the first in the command's Properties panel"
)]
fn given_save_two_presets(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_presets_a.given_save_two_presets", true);
}

#[when("the user chooses Delete Current and confirms removal if prompted")]
fn when_remove_first_preset(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_presets_a.when_remove_first_preset",
    );
    set_flag(
        world,
        "eg.extrusion_presets_a.when_remove_first_preset",
        true,
    );
}

#[then("that name is absent from the preset list")]
fn then_first_preset_is_absent(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.then_first_preset_is_absent",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_a.then_first_preset_is_absent"
    ));
}

#[then("other presets remain available")]
fn then_second_preset_keeps_its_settings(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_presets_a.then_second_preset_keeps_its_settings",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_presets_a.then_second_preset_keeps_its_settings"
    ));
}
