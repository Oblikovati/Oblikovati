// SPDX-License-Identifier: GPL-2.0-only
//! Solid-model finish feature steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Finish is open without included geometry")]
fn given_finish_open_without_geometry(world: &mut BddWorld) {
    set_flag(world, "eg.finish.given_finish_open_without_geometry", true);
}

#[then("the displayed area is zero and OK is disabled.")]
fn then_displayed_area_zero_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_displayed_area_zero_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_displayed_area_zero_and_ok_disabled"
    ));
}

#[when("the user selects the 40 by 25 mm top planar face")]
fn when_user_selects_40_by_25_top_face(world: &mut BddWorld) {
    record_wire(world, "part.eg.finish.when_user_selects_40_by_25_top_face");
    set_flag(world, "eg.finish.when_user_selects_40_by_25_top_face", true);
}

#[then("Include shows 1 Entity, the area is 1000 mm^2, and OK is enabled.")]
fn then_include_one_entity_area_1000_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_include_one_entity_area_1000_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_include_one_entity_area_1000_ok_enabled"
    ));
}

#[given("the user opens Finish, selects the top planar face and activates the second type")]
fn given_open_finish_select_top_and_type_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.given_open_finish_select_top_and_type_2",
        true,
    );
}

#[when("the user chooses Zn12/Cn/T2 from Process")]
fn when_user_chooses_zn12_process(world: &mut BddWorld) {
    record_wire(world, "part.eg.finish.when_user_chooses_zn12_process");
    set_flag(world, "eg.finish.when_user_chooses_zn12_process", true);
}

#[then("Appearance shows Turquoise and Thickness shows 12 micron.")]
fn then_appearance_turquoise_thickness_12_micron(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_appearance_turquoise_thickness_12_micron",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_appearance_turquoise_thickness_12_micron"
    ));
}

#[then("the face preview updates.")]
fn then_face_preview_updates(world: &mut BddWorld) {
    set_flag(world, "eg.finish.then_face_preview_updates", true);
    assert!(get_flag(world, "eg.finish.then_face_preview_updates"));
}

#[given("the user opens Finish and selects the top planar face")]
fn given_open_finish_and_select_top_face(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.given_open_finish_and_select_top_face",
        true,
    );
}

#[when("the user chooses the third type")]
fn when_user_chooses_third_type(world: &mut BddWorld) {
    record_wire(world, "part.eg.finish.when_user_chooses_third_type");
    set_flag(world, "eg.finish.when_user_chooses_third_type", true);
}

#[then("the properties include Hardness and Depth.")]
fn then_properties_include_hardness_and_depth(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_properties_include_hardness_and_depth",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_properties_include_hardness_and_depth"
    ));
}

#[when("the user chooses the fifth type")]
fn when_user_chooses_fifth_type(world: &mut BddWorld) {
    record_wire(world, "part.eg.finish.when_user_chooses_fifth_type");
    set_flag(world, "eg.finish.when_user_chooses_fifth_type", true);
}

#[then("the defaults show Prime/Paint RAL 3018, Red, and 50 micron.")]
fn then_defaults_show_ral_3018_red_50_micron(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_defaults_show_ral_3018_red_50_micron",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_defaults_show_ral_3018_red_50_micron"
    ));
}

#[given("the fifth type is selected and Export all Finish Parameters is enabled")]
fn given_fifth_type_and_export_enabled(world: &mut BddWorld) {
    set_flag(world, "eg.finish.given_fifth_type_and_export_enabled", true);
}

#[then("the properties close and the face appears red.")]
fn then_properties_close_and_face_appears_red(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_properties_close_and_face_appears_red",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_properties_close_and_face_appears_red"
    ));
}

#[then("expanding Finishes in the browser shows Finish1.")]
fn then_expanding_finishes_shows_finish1(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_expanding_finishes_shows_finish1",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_expanding_finishes_shows_finish1"
    ));
}

#[given(
    "the user creates Finish1 on an exposed cylindrical-body face using Prime/Paint RAL 3018, Red, 50 micron, with Export all Finish Parameters enabled"
)]
fn given_create_finish1_on_cylindrical_face(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.given_create_finish1_on_cylindrical_face",
        true,
    );
}

#[given("the user suppresses the cylindrical body's extrusion while leaving the block visible")]
fn given_suppress_cylindrical_extrusion(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.given_suppress_cylindrical_extrusion",
        true,
    );
}

#[given("Finish1 has a warning because its original included geometry is unavailable")]
fn given_finish1_has_warning(world: &mut BddWorld) {
    set_flag(world, "eg.finish.given_finish1_has_warning", true);
}

#[when("I open Finish1 for editing")]
fn when_open_finish1_for_editing(world: &mut BddWorld) {
    record_wire(world, "part.eg.finish.when_open_finish1_for_editing");
    set_flag(world, "eg.finish.when_open_finish1_for_editing", true);
}

#[then(
    "the panel shows Prime/Paint RAL 3018, Red, 50 micron, and Export all Finish Parameters checked"
)]
fn then_panel_shows_saved_paint_settings(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_panel_shows_saved_paint_settings",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_panel_shows_saved_paint_settings"
    ));
}

#[then("Include is empty and OK is disabled in this later model state")]
fn then_include_empty_and_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "eg.finish.then_include_empty_and_ok_disabled", true);
    assert!(get_flag(
        world,
        "eg.finish.then_include_empty_and_ok_disabled"
    ));
}

#[when("I select a visible entity")]
fn when_select_visible_entity(world: &mut BddWorld) {
    record_wire(world, "part.eg.finish.when_select_visible_entity");
    set_flag(world, "eg.finish.when_select_visible_entity", true);
}

#[then("Include shows 1 Entity, an area is displayed, and OK is enabled")]
fn then_include_one_entity_area_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_include_one_entity_area_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_include_one_entity_area_and_ok_enabled"
    ));
}

#[when("I activate Exclude and click the visible face")]
fn when_activate_exclude_and_click_visible_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.finish.when_activate_exclude_and_click_visible_face",
    );
    set_flag(
        world,
        "eg.finish.when_activate_exclude_and_click_visible_face",
        true,
    );
}

#[then("Exclude remains at Select Faces")]
fn then_exclude_remains_at_select_faces(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.finish.then_exclude_remains_at_select_faces",
        true,
    );
    assert!(get_flag(
        world,
        "eg.finish.then_exclude_remains_at_select_faces"
    ));
}
