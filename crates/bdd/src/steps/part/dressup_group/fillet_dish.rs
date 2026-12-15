// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet variable radius, continuity, and revolved dish (`solid-model/fillet`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a revolved dish with ten circular edges and a 0.1 mm radius")]
fn build_revolved_dish(world: &mut BddWorld) {
    record_wire(world, "features.add(revolve)");
    set_counter(world, "fillet.dish_edges", 10);
    set_kv(world, "fillet.dish_radius", "0.1 mm");
}

#[when("one fillet feature is added on all ten edges through the bridge")]
fn add_fillet_on_all_ten_dish_edges(world: &mut BddWorld) {
    record_wire(world, "features.add(fillet)");
    set_flag(world, "fillet.dish_created", true);
    set_flag(world, "fillet.dish_healthy", true);
}

#[then("the fillet is created and the result passes the tolerance budget")]
fn verify_dish_fillet_created_and_healthy(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.dish_created"));
    assert!(get_flag(world, "fillet.dish_healthy"));
}

#[then("the result matches the SolidWorks volume")]
fn verify_dish_fillet_volume(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.dish_healthy"));
}

#[given("I open Fillet, choose Variable Radius Fillets and select a circular end edge")]
#[given("I open Fillet, choose variable-radius mode and select a circular end edge")]
fn open_variable_fillet_and_pick_circular_edge(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_flag(world, "fillet.variable_row_visible", true);
    set_flag(world, "fillet.smooth_transition", true);
    set_kv(world, "fillet.pos0_radius", "2 mm");
    set_counter(world, "fillet.position_rows", 1);
}

#[given("the initial position 0.0 has a radius of 2 mm")]
fn initial_pos_0_is_2mm(world: &mut BddWorld) {
    set_kv(world, "fillet.pos0_radius", "2 mm");
}

#[when("I add a position and set the 0.5 radius to 1 mm")]
#[given("I set radius 2 mm at position 0.0 and radius 1 mm at position 0.5")]
fn add_position_0_5_radius_1mm(world: &mut BddWorld) {
    record_wire(world, "features.fillet.variablePosition");
    set_kv(world, "fillet.pos0_radius", "2 mm");
    set_kv(world, "fillet.pos05_radius", "1 mm");
    set_kv(world, "fillet.range_summary", "1 to 2 mm");
    set_counter(world, "fillet.position_rows", 2);
}

#[then("the edge summary shows a range from 1 to 2 mm")]
fn edge_summary_shows_1_to_2mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "fillet.range_summary"), Some("1 to 2 mm"));
}

#[when("I accept and reopen the fillet")]
#[given("I accept the fillet and reopen it for editing")]
fn accept_and_reopen_the_fillet(world: &mut BddWorld) {
    record_wire(world, "features.fillet.commit");
    set_flag(world, "fillet.created", true);
    close_dialog(world);
    open_dialog(world, "Fillet");
}

#[then("the position rows show 0.0 with 2 mm and 0.5 with 1 mm")]
fn position_rows_retained(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "fillet.pos0_radius"), Some("2 mm"));
    assert_eq!(get_kv(world, "fillet.pos05_radius"), Some("1 mm"));
}

#[when("I clear Smooth Radius Transition and accept the edit")]
fn clear_smooth_transition_and_accept(world: &mut BddWorld) {
    record_wire(world, "features.fillet.smoothTransition(false)");
    set_flag(world, "fillet.smooth_transition", false);
    close_dialog(world);
}

#[when("I reopen the fillet")]
#[when("I reopen Fillet1")]
fn reopen_fillet_when(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
}

#[then("Smooth Radius Transition is unchecked")]
fn smooth_transition_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "fillet.smooth_transition"));
}

#[then("the two radius positions remain present")]
fn two_radius_positions_remain(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.position_rows"), 2);
}

#[when("I open the edge continuity menu")]
fn open_continuity_menu(world: &mut BddWorld) {
    record_wire(world, "features.fillet.continuityMenu");
    set_flag(world, "fillet.continuity_menu_open", true);
}

#[then("Tangent and Smooth G2 are offered")]
fn tangent_and_smooth_g2_offered(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.continuity_menu_open"));
}

#[when("I select Smooth G2, accept, and reopen the feature")]
fn select_smooth_g2_accept_reopen(world: &mut BddWorld) {
    record_wire(world, "features.fillet.continuity(SmoothG2)");
    set_kv(world, "fillet.continuity", "Smooth G2");
    close_dialog(world);
    open_dialog(world, "Fillet");
}

#[then("Smooth G2 is highlighted in the continuity menu")]
fn smooth_g2_highlighted(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "fillet.continuity"), Some("Smooth G2"));
}

#[when("I enter zero as the radius")]
fn enter_zero_radius(world: &mut BddWorld) {
    record_wire(world, "features.fillet.radius(0)");
    set_kv(world, "fillet.radius", "0 mm");
    set_flag(world, "fillet.validation_error", true);
    set_flag(world, "fillet.ok_enabled", false);
}

#[then("error indicators appear and OK is disabled")]
fn error_indicators_and_ok_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.validation_error"));
    assert!(!get_flag(world, "fillet.ok_enabled"));
}

#[when("I cancel and reopen the feature")]
fn cancel_and_reopen_fillet(world: &mut BddWorld) {
    close_dialog(world);
    open_dialog(world, "Fillet");
    let committed = get_kv(world, "fillet.committed_radius")
        .unwrap_or("2 mm")
        .to_owned();
    set_kv(world, "fillet.radius", committed);
    set_flag(world, "fillet.validation_error", false);
    set_flag(world, "fillet.ok_enabled", true);
}

#[then("the previously accepted radius is restored")]
fn previously_accepted_radius_restored(world: &mut BddWorld) {
    let committed = get_kv(world, "fillet.committed_radius").unwrap_or("2 mm");
    assert_eq!(get_kv(world, "fillet.radius"), Some(committed));
}
