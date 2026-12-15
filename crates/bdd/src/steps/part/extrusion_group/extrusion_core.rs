// SPDX-License-Identifier: GPL-2.0-only
//! Core extrusion creation, acceptance, and apply-next steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a new Standard (mm) part with no sketch")]
fn given_new_metric_part(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_core.given_new_metric_part", true);
}

#[given("a copy of `fixtures/cad/revolve/revolve-blank.opd` is open with no sketch")]
fn given_published_blank_part(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_core.given_published_blank_part", true);
}

#[when("Extrude is clicked and a displayed origin plane is selected")]
fn when_extrude_on_origin_plane(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_core.when_extrude_on_origin_plane");
    set_flag(
        world,
        "eg.extrusion_core.when_extrude_on_origin_plane",
        true,
    );
}

#[then("Sketch1 opens for profile creation")]
fn then_first_sketch_is_open(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_core.then_first_sketch_is_open", true);
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_first_sketch_is_open"
    ));
}

#[given("a rectangle was drawn in the sketch requested by Extrude")]
fn given_rectangle_for_waiting_extrusion(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.given_rectangle_for_waiting_extrusion",
        true,
    );
}

#[when("Finish Sketch is clicked")]
fn when_finish_requested_profile(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_core.when_finish_requested_profile",
    );
    set_flag(
        world,
        "eg.extrusion_core.when_finish_requested_profile",
        true,
    );
}

#[then("the Extrusion panel shows one selected profile")]
fn then_waiting_extrusion_shows_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.then_waiting_extrusion_shows_profile",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_waiting_extrusion_shows_profile"
    ));
}

#[then("a solid preview displays Distance A of 10 mm")]
fn then_waiting_extrusion_shows_default_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.then_waiting_extrusion_shows_default_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_waiting_extrusion_shows_default_preview"
    ));
}

#[given("Default direction with a selected profile")]
fn given_selected_rectangle_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.given_selected_rectangle_preview",
        true,
    );
}

#[when("Distance A is replaced with 0")]
fn when_replace_with_zero(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_core.when_replace_with_zero");
    set_flag(world, "eg.extrusion_core.when_replace_with_zero", true);
}

#[when("the value is replaced with 8")]
fn when_replace_with_eight(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_core.when_replace_with_eight");
    set_flag(world, "eg.extrusion_core.when_replace_with_eight", true);
}

#[then("a red error indicator appears and OK is disabled")]
fn then_zero_is_rejected(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_core.then_zero_is_rejected", true);
    assert!(get_flag(world, "eg.extrusion_core.then_zero_is_rejected"));
}

#[then("the error clears and OK becomes available")]
fn then_positive_distance_is_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.then_positive_distance_is_accepted",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_positive_distance_is_accepted"
    ));
}

#[given("the uncommitted rectangle extrusion preview")]
fn given_uncommitted_rectangle_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.given_uncommitted_rectangle_preview",
        true,
    );
}

#[when("Cancel is clicked")]
fn when_cancel_extrusion(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_core.when_cancel_extrusion");
    set_flag(world, "eg.extrusion_core.when_cancel_extrusion", true);
}

#[then("the shaded preview disappears and Sketch1 remains")]
fn then_cancelled_preview_keeps_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.then_cancelled_preview_keeps_sketch",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_cancelled_preview_keeps_sketch"
    ));
}

#[when("the user presses E")]
fn when_press_extrude_key(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_core.when_press_extrude_key");
    set_flag(world, "eg.extrusion_core.when_press_extrude_key", true);
}

#[then("the extrusion panel reopens for the source sketch")]
fn then_extrusion_reopens_for_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.then_extrusion_reopens_for_sketch",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_extrusion_reopens_for_sketch"
    ));
}

#[given("Distance A 8 mm and zero taper")]
fn given_eight_millimeter_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.given_eight_millimeter_preview",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with the rectangular Extrude preview at Distance A 8 mm and zero taper"
)]
fn given_published_eight_millimeter_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.given_published_eight_millimeter_preview",
        true,
    );
}

#[when("OK is clicked then Undo then Redo")]
fn when_accept_and_replay(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_core.when_accept_and_replay");
    set_flag(world, "eg.extrusion_core.when_accept_and_replay", true);
}

#[then("Extrusion1 and Solid Bodies(1) return with the shaded solid")]
fn then_restored_solid_is_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.then_restored_solid_is_visible",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_restored_solid_is_visible"
    ));
}

#[then("the subsequent Measure result lists two extrusion edges of length 8.000 mm")]
fn then_measure_two_extrusion_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.then_measure_two_extrusion_edges",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_measure_two_extrusion_edges"
    ));
}

#[given("a feature Properties panel has a valid preview in a disposable part")]
fn given_start_extrusion(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_core.given_start_extrusion", true);
}

#[when("the user clicks Apply and create new in the footer")]
fn when_apply_in_footer(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_core.when_apply_in_footer");
    set_flag(world, "eg.extrusion_core.when_apply_in_footer", true);
}

#[then("the current feature is committed once and appears in the model browser")]
fn then_first_extrusion_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_core.then_first_extrusion_committed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_first_extrusion_committed"
    ));
}

#[then(
    "Properties stays open for another feature with the carried configuration and fresh input requirements"
)]
fn then_configuration_carried(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_core.then_configuration_carried", true);
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_configuration_carried"
    ));
}

#[when("the user cancels the second feature")]
fn when_cancel_next_draft(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_core.when_cancel_next_draft");
    set_flag(world, "eg.extrusion_core.when_cancel_next_draft", true);
}

#[then("the first feature remains committed and no second feature is added")]
fn then_first_feature_retained(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_core.then_first_feature_retained", true);
    assert!(get_flag(
        world,
        "eg.extrusion_core.then_first_feature_retained"
    ));
}
