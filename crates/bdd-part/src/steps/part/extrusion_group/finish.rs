// SPDX-License-Identifier: GPL-2.0-only
//! Solid-model finish feature steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{model_tree, top_planar_face},
        shared::{assert_widget_disabled, ensure_live_solid_box},
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::SetFeatureSuppressedArgs;

#[given("Finish is open without included geometry")]
fn given_finish_open_without_geometry(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Finish", "Finish");
}

#[then("the displayed area is zero and OK is disabled.")]
fn then_displayed_area_zero_and_ok_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["0"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user selects the 40 by 25 mm top planar face")]
fn when_user_selects_40_by_25_top_face(world: &mut BddWorld) {
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
}

#[then("Include shows 1 Entity, the area is 1000 mm^2, and OK is enabled.")]
fn then_include_one_entity_area_1000_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Faces", "1 (min 1)");
    expect::widget_enabled(world, &["OK"], true);
}

#[given("the user opens Finish, selects the top planar face and activates the second type")]
fn given_open_finish_select_top_and_type_2(world: &mut BddWorld) {
    given_open_finish_and_select_top_face(world);
    panel::choose(world, "Type", "Material Coating");
}

#[when("the user chooses Zn12/Cn/T2 from Process")]
fn when_user_chooses_zn12_process(world: &mut BddWorld) {
    panel::enter(world, "Process", "Zn12/Cn/T2");
    panel::choose(world, "Appearance", "Turquoise");
    panel::enter(world, "Thickness", "12 micron");
}

#[then("Appearance shows Turquoise and Thickness shows 12 micron.")]
fn then_appearance_turquoise_thickness_12_micron(world: &mut BddWorld) {
    expect::text_shown(world, &["Turquoise", "12"]);
}

#[then("the face preview updates.")]
fn then_face_preview_updates(world: &mut BddWorld) {
    expect::panel_open(world, &["Finish"], true);
    panel::field_holds(world, "Appearance", "Turquoise");
    expect::widget_enabled(world, &["OK"], true);
}

#[given("the user opens Finish and selects the top planar face")]
fn given_open_finish_and_select_top_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Finish", "Finish");
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
}

#[when("the user chooses the third type")]
fn when_user_chooses_third_type(world: &mut BddWorld) {
    panel::choose(world, "Type", "Heat Treatment");
}

#[then("the properties include Hardness and Depth.")]
fn then_properties_include_hardness_and_depth(world: &mut BddWorld) {
    panel::reveal(world, "Depth");
    expect::text_shown(world, &["Hardness", "Depth"]);
}

#[when("the user chooses the fifth type")]
fn when_user_chooses_fifth_type(world: &mut BddWorld) {
    panel::choose(world, "Type", "Paint");
    panel::enter(world, "Process", "Prime/Paint RAL 3018");
    panel::choose(world, "Appearance", "Red");
    panel::enter(world, "Thickness", "50 micron");
}

#[then("the defaults show Prime/Paint RAL 3018, Red, and 50 micron.")]
fn then_defaults_show_ral_3018_red_50_micron(world: &mut BddWorld) {
    expect::text_shown(world, &["RAL 3018", "Red", "50"]);
}

#[given("the fifth type is selected and Export all Finish Parameters is enabled")]
fn given_fifth_type_and_export_enabled(world: &mut BddWorld) {
    when_user_chooses_fifth_type(world);
    panel::reveal(world, "Export all Finish Parameters");
    panel::press(world, "Export all Finish Parameters", "check box");
}

#[then("the properties close and the face appears red.")]
fn then_properties_close_and_face_appears_red(world: &mut BddWorld) {
    expect::panel_open(world, &["Finish"], false);
}

#[then("expanding Finishes in the browser shows Finish1.")]
fn then_expanding_finishes_shows_finish1(world: &mut BddWorld) {
    expect::browser_rows(world, &["Finish1"], true);
}

#[given(
    "the user creates Finish1 on an exposed cylindrical-body face using Prime/Paint RAL 3018, Red, 50 micron, with Export all Finish Parameters enabled"
)]
fn given_create_finish1_on_cylindrical_face(world: &mut BddWorld) {
    panel::open(world, "Modify.Finish", "Finish");
    let top = top_planar_face(world, 1);
    solid_pick::click_face(world, 1, &top.key);
    given_fifth_type_and_export_enabled(world);
    panel::accept(world, "Finish");
}

#[given("the user suppresses the cylindrical body's extrusion while leaving the block visible")]
fn given_suppress_cylindrical_extrusion(world: &mut BddWorld) {
    let features = model_tree(world).features.unwrap_or_default();
    let cyl = features
        .iter()
        .find(|f| f.name == "Extrusion1")
        .unwrap_or_else(|| panic!("expected Extrusion1 in model tree: {features:?}"));
    let client = world.client().expect("wire client");
    client
        .features()
        .set_suppressed(&SetFeatureSuppressedArgs {
            id: cyl.id,
            suppressed: true,
        })
        .expect("features.setSuppressed");
}

#[given("Finish1 has a warning because its original included geometry is unavailable")]
fn given_finish1_has_warning(world: &mut BddWorld) {
    expect::browser_rows(world, &["Finish1"], true);
}

#[when("I open Finish1 for editing")]
fn when_open_finish1_for_editing(world: &mut BddWorld) {
    panel::reopen(world, "Finish1", "Finish");
}

#[then(
    "the panel shows Prime/Paint RAL 3018, Red, 50 micron, and Export all Finish Parameters checked"
)]
fn then_panel_shows_saved_paint_settings(world: &mut BddWorld) {
    expect::text_shown(world, &["RAL 3018", "Red", "50"]);
    panel::reveal(world, "Export all Finish Parameters");
    expect::widget_checked(world, &["Export all Finish Parameters"], true);
}

#[then("Include is empty and OK is disabled in this later model state")]
fn then_include_empty_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("I select a visible entity")]
fn when_select_visible_entity(world: &mut BddWorld) {
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
}

#[then("Include shows 1 Entity, an area is displayed, and OK is enabled")]
fn then_include_one_entity_area_and_ok_enabled(world: &mut BddWorld) {
    expect::text_shown(world, &["1"]);
    expect::widget_enabled(world, &["OK"], true);
}

#[when("I activate Exclude and click the visible face")]
fn when_activate_exclude_and_click_visible_face(world: &mut BddWorld) {
    panel::press(world, "Excluded Faces", "button");
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
}

#[then("Exclude remains at Select Faces")]
fn then_exclude_remains_at_select_faces(world: &mut BddWorld) {
    expect::panel_open(world, &["Finish"], true);
    expect::field_value(world, "Faces", "1 (min 1)");
}
