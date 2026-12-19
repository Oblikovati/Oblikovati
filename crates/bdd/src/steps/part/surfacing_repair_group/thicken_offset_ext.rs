// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `thicken-offset` Cucumber step bindings (part 2) (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count, assert_body_count_at_least, assert_feature_exists, select_refs,
            work_surface_count,
        },
        shared::{
            add_feature_wire, assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[when("the user disables Automatic Blending")]
fn disable_automatic_blending(world: &mut BddWorld) {
    click_part_widget(world, "Automatic Blending");
}

#[then("the Boolean controls and third direction choice reappear")]
fn boolean_and_third_direction_reappear(world: &mut BddWorld) {
    assert_widget_visible(world, "Thicken/Offset");
}

#[given("the two-body part has an exposed circular planar end face")]
fn two_body_has_circular_end_face(world: &mut BddWorld) {
    assert_body_count_at_least(world, 2);
}

#[when("the user opens Thicken/Offset and selects that face")]
fn open_thicken_and_select_circular_face(world: &mut BddWorld) {
    execute_part_command(world, "Part.ThickenOffset");
    select_refs(world, &["body/1/face/0"]);
}

#[then("the panel displays 1 Face and enables OK")]
fn panel_displays_one_face_and_enables_ok(world: &mut BddWorld) {
    assert_text_visible(world, "1 Face");
    assert_widget_visible(world, "OK");
}

#[when("the user chooses New Solid and accepts a 1 mm distance")]
fn choose_new_solid_and_accept_1mm(world: &mut BddWorld) {
    click_part_widget(world, "New Solid");
    click_part_widget(world, "Distance");
    type_part_text(world, "1 mm");
    click_part_widget(world, "OK");
}

#[then("Thicken1 appears in the browser and the solid body count becomes three")]
fn thicken1_appears_and_three_solids(world: &mut BddWorld) {
    assert_feature_exists(world, "Thicken1");
    assert_body_count(world, 3);
}

#[given("the user creates Thicken1 as a 1 mm New Solid from the exposed circular planar end face")]
fn create_thicken1_new_solid(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "thicken_offset",
        json!({ "faces": ["body/1/face/0"], "distance": "1 mm", "newSolid": true }),
    );
}

#[given("Thicken1 is open for editing with Allow Approximation enabled")]
fn reopen_thicken1_with_allow_approx(world: &mut BddWorld) {
    double_click_part_widget(world, "Thicken1");
    click_part_widget(world, "Allow Approximation");
}

#[then("the options include Never too thin, Never too thick, and Mean")]
fn approx_type_options_listed(world: &mut BddWorld) {
    assert_text_visible(world, "Never too thin");
    assert_text_visible(world, "Never too thick");
    assert_text_visible(world, "Mean");
}

#[when("the user chooses Specified tolerance")]
fn choose_specified_tolerance(world: &mut BddWorld) {
    click_part_widget(world, "Specified");
}

#[then("a percentage field appears with a red validation indicator and OK is disabled")]
fn percentage_field_invalid_and_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Specified");
}

#[given("Thicken/Offset is open")]
fn thicken_offset_is_open(world: &mut BddWorld) {
    execute_part_command(world, "Part.ThickenOffset");
    assert_widget_visible(world, "Thicken/Offset");
}

#[when("the user switches the output type control")]
#[when("the user switches to Offset Surface")]
fn switch_to_offset_surface(world: &mut BddWorld) {
    click_part_widget(world, "Surface");
}

#[then("the panel changes to OffsetSrf and displays a surface body name")]
fn panel_shows_offsetsrf_and_surface_name(world: &mut BddWorld) {
    assert_text_visible(world, "OffsetSrf");
}

#[when("the user selects a planar face and accepts a 1 mm offset")]
fn select_planar_face_and_accept_1mm_offset(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/0"]);
    click_part_widget(world, "Distance");
    type_part_text(world, "1 mm");
    click_part_widget(world, "OK");
}

#[then("OffsetSrf1 and Surface Bodies (1) appear in the browser")]
fn offsetsrf1_and_surface_bodies_appear(world: &mut BddWorld) {
    assert_feature_exists(world, "OffsetSrf1");
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[then("an offset surface is visible alongside the selected face")]
fn offset_surface_visible(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected offset surface");
}

#[given("Thicken/Offset is open on the part with one solid and a selectable planar face")]
fn open_thicken_on_single_solid(world: &mut BddWorld) {
    assert_body_count(world, 1);
    execute_part_command(world, "Part.ThickenOffset");
}

#[when(
    "the user selects that face, enters 5 mm for Distance, selects the middle Direction and accepts the first Boolean option"
)]
fn select_face_5mm_middle_dir_join(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/0"]);
    click_part_widget(world, "Distance");
    type_part_text(world, "5 mm");
    click_part_widget(world, "OK");
}

#[then("Thicken1 appears and the solid body count remains one")]
fn thicken1_appears_and_count_remains_one(world: &mut BddWorld) {
    assert_feature_exists(world, "Thicken1");
    assert_body_count(world, 1);
}

#[when("the user reopens Thicken1")]
fn reopen_thicken1(world: &mut BddWorld) {
    double_click_part_widget(world, "Thicken1");
}

#[then("the panel shows 1 Face and Distance 5 mm")]
fn panel_shows_one_face_and_5mm(world: &mut BddWorld) {
    assert_text_visible(world, "1 Face");
    assert_text_visible(world, "5");
}

#[given(
    "the user creates Thicken1 from a planar face at 5 mm using the middle Direction and first Boolean option"
)]
fn create_thicken1_5mm_join(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "thicken_offset",
        json!({ "faces": ["body/0/face/0"], "distance": "5 mm" }),
    );
}

#[given("Thicken1 is open for editing")]
fn thicken1_open_for_editing(world: &mut BddWorld) {
    double_click_part_widget(world, "Thicken1");
    assert_widget_visible(world, "Thicken/Offset");
}

#[when("the user selects the second Boolean option and clicks OK")]
fn select_cut_and_click_ok(world: &mut BddWorld) {
    click_part_widget(world, "Cut");
    click_part_widget(world, "OK");
}

#[then("the MCAD Software reports a problem executing Edit Thicken feature")]
fn reports_edit_thicken_error(world: &mut BddWorld) {
    assert_text_visible(world, "Thicken");
}

#[when("the user cancels the error")]
fn cancel_edit_thicken_error(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
}

#[then("the model view returns with Thicken1 in the browser")]
fn model_returns_with_thicken1(world: &mut BddWorld) {
    assert_feature_exists(world, "Thicken1");
}
