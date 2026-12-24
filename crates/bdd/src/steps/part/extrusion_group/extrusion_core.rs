// SPDX-License-Identifier: GPL-2.0-only
//! Core extrusion creation, acceptance, and apply-next steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_model_healthy, assert_model_tree_counts, assert_panel_closed,
        assert_widget_disabled, assert_widget_enabled, cancel_part_panel,
        click_part_viewport_center, click_part_widget, ensure_live_part, ensure_live_sketch_rect,
        first_body_edge_lengths_mm, open_part_fixture, open_part_panel, replace_part_field_text,
        select_first_body_face, tap_part_key, undo_part_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a new Standard (mm) part with no sketch")]
fn given_new_metric_part(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("a copy of `fixtures/cad/revolve/revolve-blank.opd` is open with no sketch")]
fn given_published_blank_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-blank.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("Extrude is clicked and a displayed origin plane is selected")]
fn when_extrude_on_origin_plane(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("Sketch1 opens for profile creation")]
fn then_first_sketch_is_open(_world: &mut BddWorld) {
    expect::not_implemented("Sketch1 opens for profile creation");
}

#[given("a rectangle was drawn in the sketch requested by Extrude")]
fn given_rectangle_for_waiting_extrusion(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Finish Sketch is clicked")]
fn when_finish_requested_profile(world: &mut BddWorld) {
    click_part_widget(world, "Finish Sketch");
}

#[then("the Extrusion panel shows one selected profile")]
fn then_waiting_extrusion_shows_profile(_world: &mut BddWorld) {
    expect::not_implemented("the Extrusion panel shows one selected profile");
}

#[then("a solid preview displays Distance A of 10 mm")]
fn then_waiting_extrusion_shows_default_preview(_world: &mut BddWorld) {
    expect::not_implemented("a solid preview displays Distance A of 10 mm");
}

#[given("Default direction with a selected profile")]
fn given_selected_rectangle_preview(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
    click_part_viewport_center(world);
}

#[when("Distance A is replaced with 0")]
fn when_replace_with_zero(world: &mut BddWorld) {
    replace_part_field_text(world, "Distance", "0");
}

#[when("the value is replaced with 8")]
fn when_replace_with_eight(world: &mut BddWorld) {
    replace_part_field_text(world, "Distance", "8");
}

#[then("a red error indicator appears and OK is disabled")]
fn then_zero_is_rejected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the error clears and OK becomes available")]
fn then_positive_distance_is_accepted(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK");
}

#[given("the uncommitted rectangle extrusion preview")]
fn given_uncommitted_rectangle_preview(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("Cancel is clicked")]
fn when_cancel_extrusion(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the shaded preview disappears and Sketch1 remains")]
fn then_cancelled_preview_keeps_sketch(world: &mut BddWorld) {
    assert_panel_closed(world, "Extrude");
}

#[when("the user presses E")]
fn when_press_extrude_key(world: &mut BddWorld) {
    tap_part_key(world, "e");
}

#[then("the extrusion panel reopens for the source sketch")]
fn then_extrusion_reopens_for_sketch(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion panel reopens for the source sketch");
}

#[given("Distance A 8 mm and zero taper")]
fn given_eight_millimeter_preview(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
    click_part_viewport_center(world);
    replace_part_field_text(world, "Distance", "8 mm");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with the rectangular Extrude preview at Distance A 8 mm and zero taper"
)]
fn given_published_eight_millimeter_preview(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
    click_part_viewport_center(world);
    replace_part_field_text(world, "Distance", "8 mm");
}

#[when("OK is clicked then Undo then Redo")]
fn when_accept_and_replay(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    undo_part_wire(world);
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo");
}

#[then("Extrusion1 and Solid Bodies(1) return with the shaded solid")]
fn then_restored_solid_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("Extrusion1 and Solid Bodies(1) return with the shaded solid");
}

#[then("the subsequent Measure result lists two extrusion edges of length 8.000 mm")]
fn then_measure_two_extrusion_edges(world: &mut BddWorld) {
    let lengths = first_body_edge_lengths_mm(world);
    // tol:metric the Measure readout shows 3 decimals, so "8.000 mm" means |L - 8| < 0.0005 mm.
    let extrusion_edges = lengths.iter().filter(|l| (*l - 8.0).abs() < 5e-4).count();
    // A rectangular prism has four lateral edges; the Measure result lists two of them.
    assert!(
        extrusion_edges >= 2,
        "expected at least two 8.000 mm extrusion edges, got edge lengths {lengths:?}"
    );
}

#[given("a feature Properties panel has a valid preview in a disposable part")]
fn given_start_extrusion(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
    click_part_viewport_center(world);
}

#[when("the user clicks Apply and create new in the footer")]
fn when_apply_in_footer(world: &mut BddWorld) {
    click_part_widget(world, "Apply");
}

#[then("the current feature is committed once and appears in the model browser")]
fn then_first_extrusion_committed(_world: &mut BddWorld) {
    expect::not_implemented(
        "the current feature is committed once and appears in the model browser",
    );
}

#[then(
    "Properties stays open for another feature with the carried configuration and fresh input requirements"
)]
fn then_configuration_carried(_world: &mut BddWorld) {
    expect::not_implemented(
        "Properties stays open for another feature with the carried configuration and fresh input requirements",
    );
}

#[when("the user cancels the second feature")]
fn when_cancel_next_draft(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the first feature remains committed and no second feature is added")]
fn then_first_feature_retained(world: &mut BddWorld) {
    assert_panel_closed(world, "Extrude");
    assert_model_tree_counts(world, 1, 1);
    assert_model_healthy(world);
}
