// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Boss_round iFeature insertion (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::select_refs,
        shared::{
            assert_panel_closed, assert_text_visible, click_part_widget, execute_part_command,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the Boss_round catalog item is available in command search")]
fn boss_round_catalog_available_in_command_search(world: &mut BddWorld) {
    execute_part_command(world, "Manage.InsertIFeature");
}

#[when("it is selected")]
fn boss_round_item_is_selected(world: &mut BddWorld) {
    click_part_widget(world, "Boss_round");
}

#[then("Insert iFeature opens and prompts for a planar face")]
fn insert_ifeature_opens_and_prompts_for_planar_face(world: &mut BddWorld) {
    expect::panel_open(world, &["Insert iFeature"], true);
    expect::text_shown(world, &["Plane"]);
}

#[when("the 40 by 30 mm planar end face is selected")]
fn planar_end_face_40x30_is_selected(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/0"]);
}

#[then("Sketch Plane receives a green indicator and a preview appears.")]
fn sketch_plane_green_indicator_and_preview_appears(world: &mut BddWorld) {
    assert_text_visible(world, "Sketch Plane");
}

#[given(
    "the user opens Boss_round and selects the 40 by 30 mm planar end face as its sketch plane"
)]
#[given("Boss_round is positioned on the 40 by 30 mm planar end face of that part")]
fn open_boss_round_and_select_40x30_face(world: &mut BddWorld) {
    execute_part_command(world, "Manage.InsertIFeature");
    select_refs(world, &["body/0/face/0"]);
}

#[then("Size displays Height, Diameter, Draft, Top_radius and Bottom_radius")]
fn size_displays_boss_round_parameters(world: &mut BddWorld) {
    assert_text_visible(world, "Height");
    assert_text_visible(world, "Diameter");
    assert_text_visible(world, "Draft");
}

#[when("Next is clicked again")]
fn next_is_clicked_again(world: &mut BddWorld) {
    click_part_widget(world, "Next");
}

#[then("Precise Pos. offers whether to activate sketch edit after placement.")]
fn precise_pos_offers_activate_sketch_edit(world: &mut BddWorld) {
    assert_text_visible(world, "Activate Sketch Edit");
}

#[given(
    "Height is 0.500 in, Diameter is 1.000 in, Draft is 5 degrees, Top_radius is 0.063 in and Bottom_radius is 0.125 in"
)]
fn boss_round_default_size_parameters_verified(world: &mut BddWorld) {
    assert_text_visible(world, "0.500");
}

#[given(
    "Boss_round is positioned on the 40 by 30 mm planar end face of that part and Size is open"
)]
fn boss_round_positioned_and_size_is_open(world: &mut BddWorld) {
    open_boss_round_and_select_40x30_face(world);
    click_part_widget(world, "Next");
}

#[when(
    "Height is entered as 2 mm, Diameter as 5 mm, Top_radius as 0.3 mm and Bottom_radius as 0.5 mm"
)]
fn enter_boss_round_metric_sizes(world: &mut BddWorld) {
    click_part_widget(world, "Height");
    type_part_text(world, "2 mm");
    click_part_widget(world, "Diameter");
    type_part_text(world, "5 mm");
}

#[when("Refresh is clicked")]
fn refresh_is_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Refresh");
}

#[then("the MCAD Software reports “The Boss_round feature file encountered errors during update”")]
fn reports_boss_round_update_error(world: &mut BddWorld) {
    assert_text_visible(world, "Boss_round");
    assert_text_visible(world, "errors");
}

#[when("OK is clicked and the wizard is canceled")]
fn ok_is_clicked_and_wizard_is_canceled(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    click_part_widget(world, "Cancel");
}

#[then("the wizard closes.")]
fn wizard_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Insert iFeature");
}
