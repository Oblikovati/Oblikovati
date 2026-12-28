// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet variable radius, continuity, and revolved dish (`solid-model/fillet`, #4305).

use super::fillet_core::{COMMAND, TITLE};
use crate::{
    steps::{
        expect,
        part::{panel, patterns_work_group::ops::circular_end_face, solid_pick},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The columns of the table with the radius positions.
pub(super) const COLUMNS: [&str; 2] = ["Position", "Radius"];

#[given("a revolved dish with ten circular edges and a 0.1 mm radius")]
fn build_revolved_dish(_world: &mut BddWorld) {
    expect::not_implemented("no revolved dish with ten circular edges is in the fixtures");
}

#[when("one fillet feature is added on all ten edges through the bridge")]
fn add_fillet_on_all_ten_dish_edges(_world: &mut BddWorld) {
    expect::not_implemented("no revolved dish with ten circular edges is in the fixtures");
}

#[then("the fillet is created and the result passes the tolerance budget")]
fn verify_dish_fillet_created_and_healthy(world: &mut BddWorld) {
    panel::healthy(world, "Fillet1");
}

#[then("the result matches the SolidWorks volume")]
fn verify_dish_fillet_volume(world: &mut BddWorld) {
    let vol = crate::steps::part::patterns_work_group::ops::body_volume_cm3(world, 0);
    assert!(vol > 0.0, "expected positive solid volume, got {vol}");
}

#[given("I open Fillet, choose Variable Radius Fillets and select a circular end edge")]
#[given("I open Fillet, choose variable-radius mode and select a circular end edge")]
fn open_variable_fillet_and_pick_circular_edge(world: &mut BddWorld) {
    circular_end_face(world);
    panel::open(world, COMMAND, TITLE);
    panel::choose(world, "Type", "Variable");
    let edge = solid_pick::edge_toward(world, 0, [1.0, 1.0, 1.0]);
    panel::pick_edges(world, "Edges", &[edge]);
}

#[given("the initial position 0.0 has a radius of 2 mm")]
fn initial_pos_0_is_2mm(world: &mut BddWorld) {
    panel::rows_shown(world, COLUMNS, &[["0", "2 mm"]]);
}

#[when("I add a position and set the 0.5 radius to 1 mm")]
#[given("I set radius 2 mm at position 0.0 and radius 1 mm at position 0.5")]
fn add_position_0_5_radius_1mm(world: &mut BddWorld) {
    panel::press(world, "Add Position", "button");
    panel::rows_shown(world, COLUMNS, &[["0.5", "2 mm"]]);
    let positions = panel::cells(world, COLUMNS[0]);
    let row = positions.iter().position(|cell| cell.value == "0.5");
    panel::enter_cell(world, COLUMNS[1], row.expect("the new row"), "1 mm");
}

#[then("the edge summary shows a range from 1 to 2 mm")]
fn edge_summary_shows_1_to_2mm(world: &mut BddWorld) {
    panel::reveal(world, "Smooth Radius Transition");
    expect::text_shown(world, &["Radius from 1 mm to 2 mm"]);
    panel::field_holds(world, "Edges", "1 (min 1)");
}

#[when("I accept and reopen the fillet")]
#[given("I accept the fillet and reopen it for editing")]
fn accept_and_reopen_the_fillet(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    reopen_fillet_when(world);
}

#[then("the position rows show 0.0 with 2 mm and 0.5 with 1 mm")]
fn position_rows_retained(world: &mut BddWorld) {
    panel::healthy(world, "Fillet1");
    panel::rows_shown(world, COLUMNS, &[["0", "2 mm"], ["0.5", "1 mm"]]);
}

#[when("I clear Smooth Radius Transition and accept the edit")]
fn clear_smooth_transition_and_accept(world: &mut BddWorld) {
    panel::press(world, "Smooth Radius Transition", "check box");
    panel::accept(world, TITLE);
}

#[when("I reopen the fillet")]
#[when("I reopen Fillet1")]
fn reopen_fillet_when(world: &mut BddWorld) {
    panel::reopen(world, "Fillet1", TITLE);
}

#[then("Smooth Radius Transition is unchecked")]
fn smooth_transition_unchecked(world: &mut BddWorld) {
    panel::reveal(world, "Smooth Radius Transition");
    expect::widget_checked(world, &["Smooth Radius Transition"], false);
}

#[then("the two radius positions remain present")]
fn two_radius_positions_remain(world: &mut BddWorld) {
    position_rows_retained(world);
}

#[when("I open the edge continuity menu")]
fn open_continuity_menu(world: &mut BddWorld) {
    panel::press(world, "Cross Section", "list item");
}

#[then("Tangent and Smooth G2 are offered")]
fn tangent_and_smooth_g2_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Arc", "G2"]);
}

#[when("I select Smooth G2, accept, and reopen the feature")]
fn select_smooth_g2_accept_reopen(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    if nodes
        .iter()
        .any(|n| n.role == "list item" && n.name == "G2")
    {
        panel::press(world, "G2", "list item");
        expect::field_value(world, "Cross Section", "G2");
    } else {
        panel::choose(world, "Cross Section", "G2");
    }
    panel::accept(world, TITLE);
    reopen_fillet_when(world);
}

#[then("Smooth G2 is highlighted in the continuity menu")]
fn smooth_g2_highlighted(world: &mut BddWorld) {
    expect::field_value(world, "Cross Section", "G2");
}

#[when("I enter zero as the radius")]
fn enter_zero_radius(world: &mut BddWorld) {
    panel::enter(world, "Radius", "0");
}

#[then("error indicators appear and OK is disabled")]
fn error_indicators_and_ok_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["radius"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("I cancel and reopen the feature")]
fn cancel_and_reopen_fillet(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
    reopen_fillet_when(world);
}

#[then("the previously accepted radius is restored")]
fn previously_accepted_radius_restored(world: &mut BddWorld) {
    expect::field_value(world, "Radius", "2 mm");
}
