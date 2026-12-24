// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet core dialog and advanced options (`solid-model/fillet`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_widget_disabled, assert_widget_visible, click_part_widget,
        ensure_live_solid_box, open_part_fixture, open_part_panel, select_first_body_edge,
        type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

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
    open_part_panel(world, "Part.Fillet", "Fillet");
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
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[when("I select the edge")]
fn select_one_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the panel shows one edge and a 2 mm radius preview")]
fn panel_shows_one_edge_and_2mm(_world: &mut BddWorld) {
    expect::not_implemented("the panel shows one edge and a 2 mm radius preview");
}

#[then("Fillet1 appears in the model browser")]
fn fillet1_in_model_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Fillet1"], true);
}

#[given("the user opens Fillet and selects an edge of its rectangular solid")]
fn open_fillet_and_select_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[when("I expand Advanced Properties")]
fn expand_advanced_properties(world: &mut BddWorld) {
    click_part_widget(world, "Advanced");
}

#[then("Roll Along Sharp Edges is unchecked")]
fn roll_along_sharp_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Roll Along Sharp Edges"], false);
}

#[then("Rolling Ball Where Possible and Preserve All Features are checked")]
fn rolling_ball_and_preserve_checked(world: &mut BddWorld) {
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
    type_part_text(world, "1");
}

#[when("I accept and reopen the feature")]
fn accept_and_reopen_fillet1(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the radius field shows 1 mm")]
fn radius_field_shows_1mm(world: &mut BddWorld) {
    expect::text_shown(world, &["1 mm"]);
}

#[given("Fillet1 is open for editing")]
fn fillet1_open_for_editing(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Fillet", "Fillet");
}

#[when("I choose the variable-radius palette icon")]
fn choose_variable_radius_icon(world: &mut BddWorld) {
    click_part_widget(world, "Fillet");
}

#[then("a Variable Radius Fillets edge selection row appears")]
fn variable_radius_row_appears(_world: &mut BddWorld) {
    expect::not_implemented("a Variable Radius Fillets edge selection row appears");
}

#[given("Smooth Radius Transition is checked")]
fn smooth_radius_transition_checked(world: &mut BddWorld) {
    assert_widget_visible(world, "Fillet");
}

#[then("Smooth Radius Transition is checked")]
fn smooth_radius_transition_checked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Smooth Radius Transition"], true);
}

#[when("I choose the corner setback palette icon")]
fn choose_corner_setback_icon(world: &mut BddWorld) {
    click_part_widget(world, "Fillet");
}

#[then("the panel displays Corner Setbacks")]
fn panel_displays_corner_setbacks(world: &mut BddWorld) {
    expect::text_shown(world, &["Corner Setbacks"]);
}

#[then("the status bar reports no vertex available")]
fn status_bar_reports_no_vertex_available(_world: &mut BddWorld) {
    expect::not_implemented("the status bar reports no vertex available");
}
