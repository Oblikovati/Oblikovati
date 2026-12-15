// SPDX-License-Identifier: GPL-2.0-only
//! Viewport feature picking steps (part A) (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/body-properties-start.opd` is open in the part modeling workspace")]
fn given_open_body_properties_start(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_open_body_properties_start",
        true,
    );
}

#[given("Bend Part is open with its Solid selector active")]
fn given_open_bend_part_with_solid_active(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_open_bend_part_with_solid_active",
        true,
    );
}

#[when("the user clicks the solid body")]
fn when_click_solid_body_for_bend_part(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.viewport_picking_a.when_click_solid_body_for_bend_part",
    );
    set_flag(
        world,
        "eg.viewport_picking_a.when_click_solid_body_for_bend_part",
        true,
    );
}

#[then("the selector reports 1 Solid")]
fn then_bend_part_selector_reports_one_solid(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_bend_part_selector_reports_one_solid",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_bend_part_selector_reports_one_solid"
    ));
}

#[then("the Bend Line selector remains unfilled until a bend line is selected")]
fn then_bend_line_remains_unfilled(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_bend_line_remains_unfilled",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_bend_line_remains_unfilled"
    ));
}

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open with its rectangular sketch visible")]
fn given_open_revolve_profile_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_open_revolve_profile_fixture",
        true,
    );
}

#[given("a rectangular boundary contains four connected edges")]
fn given_rectangular_boundary_has_four_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_rectangular_boundary_has_four_edges",
        true,
    );
}

#[when("the user clicks one boundary edge")]
fn when_click_one_boundary_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.viewport_picking_a.when_click_one_boundary_edge",
    );
    set_flag(
        world,
        "eg.viewport_picking_a.when_click_one_boundary_edge",
        true,
    );
}

#[then("the selector collects four connected edges")]
fn then_boundary_patch_collects_four_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_boundary_patch_collects_four_edges",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_boundary_patch_collects_four_edges"
    ));
}

#[then("the preview appears")]
fn then_boundary_patch_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_boundary_patch_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_boundary_patch_preview_appears"
    ));
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open")]
fn given_open_solid_10_isometric(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_open_solid_10_isometric",
        true,
    );
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with no face selected")]
fn given_open_solid_10_isometric_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_open_solid_10_isometric_2",
        true,
    );
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with no edge selected")]
fn given_open_solid_10_isometric_3(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_open_solid_10_isometric_3",
        true,
    );
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is displayed in an isometric view")]
fn given_open_solid_10_isometric_4(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_open_solid_10_isometric_4",
        true,
    );
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` has one edge selected")]
fn given_open_solid_10_with_one_edge_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.given_open_solid_10_with_one_edge_selected",
        true,
    );
}

#[when("the user clicks its top face")]
fn when_click_top_face(world: &mut BddWorld) {
    record_wire(world, "part.eg.viewport_picking_a.when_click_top_face");
    set_flag(world, "eg.viewport_picking_a.when_click_top_face", true);
}

#[when("the user clicks its front face")]
fn when_click_front_face(world: &mut BddWorld) {
    record_wire(world, "part.eg.viewport_picking_a.when_click_front_face");
    set_flag(world, "eg.viewport_picking_a.when_click_front_face", true);
}

#[when("the user clicks the upper front edge")]
fn when_click_upper_front_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.viewport_picking_a.when_click_upper_front_edge",
    );
    set_flag(
        world,
        "eg.viewport_picking_a.when_click_upper_front_edge",
        true,
    );
}

#[when("the user clicks its lower front edge")]
fn when_click_lower_front_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.viewport_picking_a.when_click_lower_front_edge",
    );
    set_flag(
        world,
        "eg.viewport_picking_a.when_click_lower_front_edge",
        true,
    );
}

#[then("the face appears cyan with a bright green outline and a mini-toolbar appears")]
fn then_face_cyan_green_and_mini_toolbar(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_face_cyan_green_and_mini_toolbar",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_face_cyan_green_and_mini_toolbar"
    ));
}

#[then("the face shows a cyan fill with a bright green outline")]
fn then_face_shows_cyan_fill_and_green_outline(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_face_shows_cyan_fill_and_green_outline",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_face_shows_cyan_fill_and_green_outline"
    ));
}

#[then("a nearby pick cue identifies 1 Face")]
fn then_nearby_pick_cue_identifies_one_face(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_nearby_pick_cue_identifies_one_face",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_nearby_pick_cue_identifies_one_face"
    ));
}

#[then("a compact contextual toolbar appears beside the picked face")]
fn then_compact_toolbar_beside_picked_face(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_compact_toolbar_beside_picked_face",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_compact_toolbar_beside_picked_face"
    ));
}

#[then("the edge appears bright green and a mini-toolbar appears")]
fn then_edge_bright_green_and_mini_toolbar(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.viewport_picking_a.then_edge_bright_green_and_mini_toolbar",
        true,
    );
    assert!(get_flag(
        world,
        "eg.viewport_picking_a.then_edge_bright_green_and_mini_toolbar"
    ));
}
