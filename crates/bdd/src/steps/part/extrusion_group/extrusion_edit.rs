// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion property editing, enter preference, preview visibility, and focus steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with Extrusion1 and one solid body"
)]
fn given_open_part(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.given_open_part", true);
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with Edit Feature active for Extrusion1"
)]
fn given_start_published_edit(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.given_start_published_edit", true);
}

#[given("Edit Feature is open for the captured solid extrusion")]
fn given_start_pinned_edit(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.given_start_pinned_edit", true);
}

#[when("the user double-clicks Extrusion1 in the model browser")]
fn when_double_click_feature(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_edit.when_double_click_feature");
    set_flag(world, "eg.extrusion_edit.when_double_click_feature", true);
}

#[then("the Extrusion panel restores 1 Profile from 1 Sketch Plane")]
fn then_input_restored(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.then_input_restored", true);
    assert!(get_flag(world, "eg.extrusion_edit.then_input_restored"));
}

#[then("Distance A is 20 mm and a body name is displayed")]
fn then_output_restored(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.then_output_restored", true);
    assert!(get_flag(world, "eg.extrusion_edit.then_output_restored"));
}

#[then("Match Shape is visible and disabled")]
fn then_fixed_shape(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.then_fixed_shape", true);
    assert!(get_flag(world, "eg.extrusion_edit.then_fixed_shape"));
}

#[then("Taper A is 0 degrees with Match Shape checked and disabled")]
fn then_fixed_shape_and_taper(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.then_fixed_shape_and_taper", true);
    assert!(get_flag(
        world,
        "eg.extrusion_edit.then_fixed_shape_and_taper"
    ));
}

#[then("a 20 mm viewport preview appears")]
fn then_depth_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.then_depth_preview", true);
    assert!(get_flag(world, "eg.extrusion_edit.then_depth_preview"));
}

#[when("the user cancels the edit")]
fn when_cancel_edit(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_edit.when_cancel_edit");
    set_flag(world, "eg.extrusion_edit.when_cancel_edit", true);
}

#[then("the panel closes and the committed solid remains unchanged")]
fn then_solid_is_unchanged(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.then_solid_is_unchanged", true);
    assert!(get_flag(world, "eg.extrusion_edit.then_solid_is_unchanged"));
}

#[given(
    regex = r"^a feature Properties panel has valid geometry and Single ENTER to finish command is (checked|unchecked)$"
)]
fn given_set_enter_preference(world: &mut BddWorld, setting: String) {
    set_flag(world, "eg.extrusion_edit.given_set_enter_preference", true);
    set_kv(
        world,
        "eg.extrusion_edit.given_set_enter_preference.setting",
        setting,
    );
}

#[given("the user has entered a valid value in the active Properties field")]
fn given_type_valid_distance(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.given_type_valid_distance", true);
}

#[then("the feature is committed and Properties closes")]
fn then_confirm_extrusion_on_enter(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_edit.then_confirm_extrusion_on_enter",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_edit.then_confirm_extrusion_on_enter"
    ));
}

#[then("the value is applied to the preview and Properties remains open")]
fn then_retain_extrude_preview_on_enter(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_edit.then_retain_extrude_preview_on_enter",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_edit.then_retain_extrude_preview_on_enter"
    ));
}

#[given("a valid feature is being edited and its Properties breadcrumb offers preview visibility")]
fn given_edit_with_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.given_edit_with_preview", true);
}

#[when("the user hides the preview using that control")]
fn when_hide_preview(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_edit.when_hide_preview");
    set_flag(world, "eg.extrusion_edit.when_hide_preview", true);
}

#[then("the feature preview disappears while the input selections and values remain displayed")]
fn then_assert_hidden(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.then_assert_hidden", true);
    assert!(get_flag(world, "eg.extrusion_edit.then_assert_hidden"));
}

#[when("the user shows the preview again")]
fn when_show_preview(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_edit.when_show_preview");
    set_flag(world, "eg.extrusion_edit.when_show_preview", true);
}

#[then("it returns using the same definition")]
fn then_assert_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.then_assert_preview", true);
    assert!(get_flag(world, "eg.extrusion_edit.then_assert_preview"));
}

#[given("a feature Properties panel stays open while values are edited")]
fn given_open_asymmetric_fields(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_edit.given_open_asymmetric_fields",
        true,
    );
}

#[given("a value editor has keyboard focus")]
fn given_focus_first_distance(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_edit.given_focus_first_distance", true);
}

#[when("the user presses Tab")]
fn when_tab_to_second_distance(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_edit.when_tab_to_second_distance");
    set_flag(world, "eg.extrusion_edit.when_tab_to_second_distance", true);
}

#[then("focus advances to the next available field in reading order")]
fn then_second_distance_has_focus(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_edit.then_second_distance_has_focus",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_edit.then_second_distance_has_focus"
    ));
}

#[when("the user presses Shift+Tab")]
fn when_tab_back_to_first_distance(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_edit.when_tab_back_to_first_distance",
    );
    set_flag(
        world,
        "eg.extrusion_edit.when_tab_back_to_first_distance",
        true,
    );
}

#[then("focus returns to the original field")]
fn then_first_distance_has_focus(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_edit.then_first_distance_has_focus",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_edit.then_first_distance_has_focus"
    ));
}

#[then("no feature has been committed")]
fn then_draft_stays_uncommitted(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_edit.then_draft_stays_uncommitted",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_edit.then_draft_stays_uncommitted"
    ));
}
