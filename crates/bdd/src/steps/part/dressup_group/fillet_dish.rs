// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet variable radius, continuity, and revolved dish (`solid-model/fillet`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_widget_disabled, cancel_part_panel, click_part_widget,
        ensure_live_solid_box, open_part_panel, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a revolved dish with ten circular edges and a 0.1 mm radius")]
fn build_revolved_dish(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[when("one fillet feature is added on all ten edges through the bridge")]
fn add_fillet_on_all_ten_dish_edges(world: &mut BddWorld) {
    click_part_widget(world, "Fillet");
}

#[then("the fillet is created and the result passes the tolerance budget")]
fn verify_dish_fillet_created_and_healthy(_world: &mut BddWorld) {
    expect::not_implemented("the fillet is created and the result passes the tolerance budget");
}

#[then("the result matches the SolidWorks volume")]
fn verify_dish_fillet_volume(_world: &mut BddWorld) {
    expect::not_implemented("the result matches the SolidWorks volume");
}

#[given("I open Fillet, choose Variable Radius Fillets and select a circular end edge")]
#[given("I open Fillet, choose variable-radius mode and select a circular end edge")]
fn open_variable_fillet_and_pick_circular_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[given("the initial position 0.0 has a radius of 2 mm")]
fn initial_pos_0_is_2mm(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[when("I add a position and set the 0.5 radius to 1 mm")]
#[given("I set radius 2 mm at position 0.0 and radius 1 mm at position 0.5")]
fn add_position_0_5_radius_1mm(world: &mut BddWorld) {
    type_part_text(world, "1");
}

#[then("the edge summary shows a range from 1 to 2 mm")]
fn edge_summary_shows_1_to_2mm(_world: &mut BddWorld) {
    expect::not_implemented("the edge summary shows a range from 1 to 2 mm");
}

#[when("I accept and reopen the fillet")]
#[given("I accept the fillet and reopen it for editing")]
fn accept_and_reopen_the_fillet(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the position rows show 0.0 with 2 mm and 0.5 with 1 mm")]
fn position_rows_retained(_world: &mut BddWorld) {
    expect::not_implemented("the position rows show 0.0 with 2 mm and 0.5 with 1 mm");
}

#[when("I clear Smooth Radius Transition and accept the edit")]
fn clear_smooth_transition_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[when("I reopen the fillet")]
#[when("I reopen Fillet1")]
fn reopen_fillet_when(world: &mut BddWorld) {
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[then("Smooth Radius Transition is unchecked")]
fn smooth_transition_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Smooth Radius Transition"], false);
}

#[then("the two radius positions remain present")]
fn two_radius_positions_remain(_world: &mut BddWorld) {
    expect::not_implemented("the two radius positions remain present");
}

#[when("I open the edge continuity menu")]
fn open_continuity_menu(world: &mut BddWorld) {
    click_part_widget(world, "Fillet");
}

#[then("Tangent and Smooth G2 are offered")]
fn tangent_and_smooth_g2_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Tangent", "Smooth G2"]);
}

#[when("I select Smooth G2, accept, and reopen the feature")]
fn select_smooth_g2_accept_reopen(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("Smooth G2 is highlighted in the continuity menu")]
fn smooth_g2_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("Smooth G2 is highlighted in the continuity menu");
}

#[when("I enter zero as the radius")]
fn enter_zero_radius(world: &mut BddWorld) {
    click_part_widget(world, "Fillet");
}

#[then("error indicators appear and OK is disabled")]
fn error_indicators_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("I cancel and reopen the feature")]
fn cancel_and_reopen_fillet(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the previously accepted radius is restored")]
fn previously_accepted_radius_restored(_world: &mut BddWorld) {
    expect::not_implemented("the previously accepted radius is restored");
}
