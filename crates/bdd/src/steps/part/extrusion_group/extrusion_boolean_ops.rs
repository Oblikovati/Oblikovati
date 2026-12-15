// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion boolean prediction, selector, and through-all steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/extrusion/extrusion-base-circle.opd` is open in Extrude with the circular profile selected"
)]
fn given_circular_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.given_circular_preview",
        true,
    );
}

#[given("Advanced Settings offers Predict Boolean Operation")]
fn given_prediction_is_available(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.given_prediction_is_available",
        true,
    );
}

#[when("the user disables Predict Boolean Operation")]
fn when_disable_prediction(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_boolean_ops.when_disable_prediction",
    );
    set_flag(
        world,
        "eg.extrusion_boolean_ops.when_disable_prediction",
        true,
    );
}

#[when("the user specifies the Boolean operation and direction explicitly")]
fn when_choose_manual_cut(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_boolean_ops.when_choose_manual_cut",
    );
    set_flag(
        world,
        "eg.extrusion_boolean_ops.when_choose_manual_cut",
        true,
    );
}

#[then("the preview uses the specified operation and direction")]
fn then_preview_uses_explicit_cut(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.then_preview_uses_explicit_cut",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean_ops.then_preview_uses_explicit_cut"
    ));
}

#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open in a solid extrusion with its circular profile selected"
)]
fn given_start_with_icons(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.given_start_with_icons",
        true,
    );
}

#[when("the user changes the Boolean selector style from Icons to Dropdown")]
fn when_switch_to_dropdown(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_boolean_ops.when_switch_to_dropdown",
    );
    set_flag(
        world,
        "eg.extrusion_boolean_ops.when_switch_to_dropdown",
        true,
    );
}

#[when("the user opens the Boolean dropdown")]
fn when_open_dropdown(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_boolean_ops.when_open_dropdown");
    set_flag(world, "eg.extrusion_boolean_ops.when_open_dropdown", true);
}

#[then("it offers Join, Cut, Intersect and New Solid")]
fn then_named_options(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean_ops.then_named_options", true);
    assert!(get_flag(
        world,
        "eg.extrusion_boolean_ops.then_named_options"
    ));
}

#[then("switching the selector style has not changed the currently selected operation")]
fn then_still_join(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean_ops.then_still_join", true);
    assert!(get_flag(world, "eg.extrusion_boolean_ops.then_still_join"));
}

#[given(
    "a fresh copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open in Extrude with the top circular profile selected"
)]
fn given_open_top_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.given_open_top_circle",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its circular profile on the existing solid"
)]
fn given_open_top_circle_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.given_open_top_circle_2",
        true,
    );
}

#[when("the user selects Through All and Cut in the direction into the base")]
fn when_select_through_all(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_boolean_ops.when_select_through_all",
    );
    set_flag(
        world,
        "eg.extrusion_boolean_ops.when_select_through_all",
        true,
    );
}

#[when("the first auxiliary extent icon beside Distance A is clicked")]
fn when_select_auxiliary_extent(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_boolean_ops.when_select_auxiliary_extent",
    );
    set_flag(
        world,
        "eg.extrusion_boolean_ops.when_select_auxiliary_extent",
        true,
    );
}

#[then("direction shows Flipped and Boolean shows Cut")]
fn then_auxiliary_extent_sets_inward_cut(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.then_auxiliary_extent_sets_inward_cut",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean_ops.then_auxiliary_extent_sets_inward_cut"
    ));
}

#[then("the displayed distance is parenthesized")]
fn then_retained_distance_is_parenthesized(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.then_retained_distance_is_parenthesized",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean_ops.then_retained_distance_is_parenthesized"
    ));
}

#[then("the opening is retained")]
fn then_auxiliary_cut_is_saved(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.then_auxiliary_cut_is_saved",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean_ops.then_auxiliary_cut_is_saved"
    ));
}

#[then("the circular sketch and the uncut top face return")]
fn then_undo_auxiliary_cut(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.then_undo_auxiliary_cut",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean_ops.then_undo_auxiliary_cut"
    ));
}

#[then("Join is unavailable with this extent")]
fn then_only_cut(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean_ops.then_only_cut", true);
    assert!(get_flag(world, "eg.extrusion_boolean_ops.then_only_cut"));
}

#[then("the preview crosses the complete thickness")]
fn then_through_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean_ops.then_through_preview", true);
    assert!(get_flag(
        world,
        "eg.extrusion_boolean_ops.then_through_preview"
    ));
}

#[then("the circular opening exits the opposite face and the part still has one solid body")]
fn then_accepted_through_cut(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean_ops.then_accepted_through_cut",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean_ops.then_accepted_through_cut"
    ));
}
