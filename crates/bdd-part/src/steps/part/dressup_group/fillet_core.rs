// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet core dialog and advanced options (`solid-model/fillet`, #4305).

use super::fillet_dish::COLUMNS;
use crate::{
    steps::{
        expect,
        part::{
            panel, preview_view,
            shared::{assert_widget_disabled, open_part_fixture},
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(in crate::steps::part) const COMMAND: &str = "Modify.Fillet";
pub(in crate::steps::part) const TITLE: &str = "Fillet";
/// The camera of a new view sees the upper front edge of a block; Y is up.
pub(in crate::steps::part) const UPPER_FRONT: [f64; 3] = [0.0, 1.0, 1.0];

pub(in crate::steps::part) fn pick_front_edge(world: &mut BddWorld) {
    let edge = solid_pick::edge_toward(world, 0, UPPER_FRONT);
    panel::pick_edge_chain(world, "Edges", &edge);
}

#[given("a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open")]
fn open_visible_solid_for_fillet(world: &mut BddWorld) {
    if world.is_sketch3d() {
        let _ = crate::steps::shell::open_pinned_in_live_window(
            world,
            "fixtures/cad/docking-visible-solid-current.opd",
        );
        return;
    }
    open_part_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("a writable copy of `fixtures/cad/fillet-constant-regenerated.opd` is open")]
#[given(
    "a writable copy of `fixtures/cad/fillet-constant-regenerated.opd` is open with Fillet1 at a 2 mm radius"
)]
fn open_fillet_constant_regenerated(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/fillet-constant-regenerated.opd");
    expect::browser_rows(world, &["Fillet1"], true);
}

#[given("a writable copy of `fixtures/cad/fillet-circular-edge-candidate.opd` is open")]
fn open_fillet_circular_candidate(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/fillet-circular-edge-candidate.opd");
}

#[given("a writable copy of `fixtures/cad/fillet-two-bodies-rounded-cylinder.opd` is open")]
fn open_fillet_two_bodies(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/fillet-two-bodies-rounded-cylinder.opd");
}

#[given("the user opens Fillet on its rectangular solid")]
#[given("I open Fillet on its rectangular solid")]
#[given("the user opens Fillet with a 2 mm radius")]
fn open_fillet_on_block(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    expect::field_value(world, "Radius", "2 mm");
}

#[when("I select the edge")]
fn select_one_edge(world: &mut BddWorld) {
    pick_front_edge(world);
}

#[then("the panel shows one edge and a 2 mm radius preview")]
fn panel_shows_one_edge_and_2mm(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "1 (min 1)");
    expect::field_value(world, "Radius", "2 mm");
    preview_view::shown(world);
}

#[then("Fillet1 appears in the model browser")]
fn fillet1_in_model_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Fillet1"], true);
}

#[given("the user opens Fillet and selects an edge of its rectangular solid")]
fn open_fillet_and_select_edge(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    pick_front_edge(world);
}

#[when("I expand Advanced Properties")]
fn expand_advanced_properties(world: &mut BddWorld) {
    panel::press(world, "Advanced Properties", "button");
}

#[then("Roll Along Sharp Edges is unchecked")]
fn roll_along_sharp_unchecked(world: &mut BddWorld) {
    panel::reveal(world, "Roll Along Sharp Edges");
    expect::widget_checked(world, &["Roll Along Sharp Edges"], false);
}

#[then("Rolling Ball Where Possible and Preserve All Features are checked")]
fn rolling_ball_and_preserve_checked(world: &mut BddWorld) {
    panel::reveal(world, "Rolling Ball Where Possible");
    expect::widget_checked(
        world,
        &["Rolling Ball Where Possible", "Preserve All Features"],
        true,
    );
}

#[then("Automatic Edge Chain is disabled")]
fn automatic_edge_chain_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "Automatic Edge Chain");
}

#[when("I edit Fillet1 and change the radius to 1 mm")]
fn edit_fillet1_to_1mm(world: &mut BddWorld) {
    fillet1_open_for_editing(world);
    expect::field_value(world, "Radius", "2 mm");
    panel::enter(world, "Radius", "1 mm");
}

#[when("I accept and reopen the feature")]
fn accept_and_reopen_fillet1(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::healthy(world, "Fillet1");
    fillet1_open_for_editing(world);
}

#[then("the radius field shows 1 mm")]
fn radius_field_shows_1mm(world: &mut BddWorld) {
    expect::field_value(world, "Radius", "1 mm");
}

#[given("Fillet1 is open for editing")]
fn fillet1_open_for_editing(world: &mut BddWorld) {
    panel::reopen(world, "Fillet1", TITLE);
}

#[when("I choose the variable-radius palette icon")]
fn choose_variable_radius_icon(world: &mut BddWorld) {
    panel::choose(world, "Type", "Variable");
}

#[then("a Variable Radius Fillets edge selection row appears")]
fn variable_radius_row_appears(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "1 (min 1)");
    panel::rows_shown(world, COLUMNS, &[["0", "2 mm"], ["1", "2 mm"]]);
}

#[given("Smooth Radius Transition is checked")]
fn smooth_radius_transition_checked(world: &mut BddWorld) {
    panel::reveal(world, "Smooth Radius Transition");
    expect::widget_checked(world, &["Smooth Radius Transition"], true);
}

#[then("Smooth Radius Transition is checked")]
fn smooth_radius_transition_checked_2(world: &mut BddWorld) {
    panel::reveal(world, "Smooth Radius Transition");
    expect::widget_checked(world, &["Smooth Radius Transition"], true);
}

#[when("I choose the corner setback palette icon")]
fn choose_corner_setback_icon(world: &mut BddWorld) {
    panel::choose(world, "Type", "Corner Setback");
}

#[then("the panel displays Corner Setbacks")]
fn panel_displays_corner_setbacks(world: &mut BddWorld) {
    panel::field_holds(world, "Type", "Corner Setback");
    panel::reveal(world, "Setback Vertex");
    expect::text_shown(world, &["Corner Setback", "Setback Vertex"]);
}

#[then("the status bar reports no vertex available")]
fn status_bar_reports_no_vertex_available(world: &mut BddWorld) {
    expect::status(world, &["vertex"]);
}
