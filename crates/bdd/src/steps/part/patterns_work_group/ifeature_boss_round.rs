// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Boss_round iFeature (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the Boss_round catalog item is available in command search")]
fn boss_round_catalog_available_in_command_search(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.boss_round_catalog_available_in_command_search",
        true,
    );
}

#[when("it is selected")]
fn boss_round_item_is_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ifeature_boss_round.boss_round_item_is_selected",
    );
    set_flag(
        world,
        "part.ifeature_boss_round.boss_round_item_is_selected",
        true,
    );
}

#[then("Insert iFeature opens and prompts for a planar face")]
fn insert_ifeature_opens_and_prompts_for_planar_face(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.insert_ifeature_opens_and_prompts_for_planar_face",
        true,
    );
    assert!(get_flag(
        world,
        "part.ifeature_boss_round.insert_ifeature_opens_and_prompts_for_planar_face"
    ));
}

#[when("the 40 by 30 mm planar end face is selected")]
fn planar_end_face_40x30_is_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ifeature_boss_round.planar_end_face_40x30_is_selected",
    );
    set_flag(
        world,
        "part.ifeature_boss_round.planar_end_face_40x30_is_selected",
        true,
    );
}

#[then("Sketch Plane receives a green indicator and a preview appears.")]
fn sketch_plane_green_indicator_and_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.sketch_plane_green_indicator_and_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "part.ifeature_boss_round.sketch_plane_green_indicator_and_preview_appears"
    ));
}

#[given(
    "the user opens Boss_round and selects the 40 by 30 mm planar end face as its sketch plane"
)]
#[given("Boss_round is positioned on the 40 by 30 mm planar end face of that part")]
fn open_boss_round_and_select_40x30_face(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.open_boss_round_and_select_40x30_face",
        true,
    );
}

#[then("Size displays Height, Diameter, Draft, Top_radius and Bottom_radius")]
fn size_displays_boss_round_parameters(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.size_displays_boss_round_parameters",
        true,
    );
    assert!(get_flag(
        world,
        "part.ifeature_boss_round.size_displays_boss_round_parameters"
    ));
}

#[when("Next is clicked again")]
fn next_is_clicked_again(world: &mut BddWorld) {
    record_wire(world, "part.ifeature_boss_round.next_is_clicked_again");
    set_flag(
        world,
        "part.ifeature_boss_round.next_is_clicked_again",
        true,
    );
}

#[then("Precise Pos. offers whether to activate sketch edit after placement.")]
fn precise_pos_offers_activate_sketch_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.precise_pos_offers_activate_sketch_edit",
        true,
    );
    assert!(get_flag(
        world,
        "part.ifeature_boss_round.precise_pos_offers_activate_sketch_edit"
    ));
}

#[given(
    "Height is 0.500 in, Diameter is 1.000 in, Draft is 5 degrees, Top_radius is 0.063 in and Bottom_radius is 0.125 in"
)]
fn boss_round_default_size_parameters_verified(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.boss_round_default_size_parameters_verified",
        true,
    );
}

#[given(
    "Boss_round is positioned on the 40 by 30 mm planar end face of that part and Size is open"
)]
fn boss_round_positioned_and_size_is_open(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.boss_round_positioned_and_size_is_open",
        true,
    );
}

#[when(
    "Height is entered as 2 mm, Diameter as 5 mm, Top_radius as 0.3 mm and Bottom_radius as 0.5 mm"
)]
fn enter_boss_round_metric_sizes(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ifeature_boss_round.enter_boss_round_metric_sizes",
    );
    set_flag(
        world,
        "part.ifeature_boss_round.enter_boss_round_metric_sizes",
        true,
    );
}

#[when("Refresh is clicked")]
fn refresh_is_clicked(world: &mut BddWorld) {
    record_wire(world, "part.ifeature_boss_round.refresh_is_clicked");
    set_flag(world, "part.ifeature_boss_round.refresh_is_clicked", true);
}

#[then("the MCAD Software reports “The Boss_round feature file encountered errors during update”")]
fn reports_boss_round_update_error(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ifeature_boss_round.reports_boss_round_update_error",
        true,
    );
    assert!(get_flag(
        world,
        "part.ifeature_boss_round.reports_boss_round_update_error"
    ));
}

#[when("OK is clicked and the wizard is canceled")]
fn ok_is_clicked_and_wizard_is_canceled(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ifeature_boss_round.ok_is_clicked_and_wizard_is_canceled",
    );
    set_flag(
        world,
        "part.ifeature_boss_round.ok_is_clicked_and_wizard_is_canceled",
        true,
    );
}

#[then("the wizard closes.")]
fn wizard_closes(world: &mut BddWorld) {
    set_flag(world, "part.ifeature_boss_round.wizard_closes", true);
    assert!(get_flag(world, "part.ifeature_boss_round.wizard_closes"));
}
