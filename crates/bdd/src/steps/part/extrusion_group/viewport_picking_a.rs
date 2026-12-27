// SPDX-License-Identifier: GPL-2.0-only
//! Viewport feature picking steps (part A) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_viewport_center, ensure_live_solid_box, open_part_fixture, open_part_panel,
        select_first_body_edge, select_first_body_face,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/body-properties-start.opd` is open in the part modeling workspace")]
fn given_open_body_properties_start(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/body-properties-start.opd");
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("Bend Part is open with its Solid selector active")]
fn given_open_bend_part_with_solid_active(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.BendPart", "Bend Part");
}

#[when("the user clicks the solid body")]
fn when_click_solid_body_for_bend_part(world: &mut BddWorld) {
    click_part_viewport_center(world);
}

#[then("the selector reports 1 Solid")]
fn then_bend_part_selector_reports_one_solid(_world: &mut BddWorld) {
    expect::not_implemented("the selector reports 1 Solid");
}

#[then("the Bend Line selector remains unfilled until a bend line is selected")]
fn then_bend_line_remains_unfilled(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Bend Line selector remains unfilled until a bend line is selected",
    );
}

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open with its rectangular sketch visible")]
fn given_open_revolve_profile_fixture(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("a rectangular boundary contains four connected edges")]
fn given_rectangular_boundary_has_four_edges(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user clicks one boundary edge")]
fn when_click_one_boundary_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the selector collects four connected edges")]
fn then_boundary_patch_collects_four_edges(_world: &mut BddWorld) {
    expect::not_implemented("the selector collects four connected edges");
}

#[then("the preview appears")]
fn then_boundary_patch_preview_appears(_world: &mut BddWorld) {
    expect::not_implemented("the preview appears");
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open")]
fn given_open_solid_10_isometric(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with no face selected")]
fn given_open_solid_10_isometric_2(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with no edge selected")]
fn given_open_solid_10_isometric_3(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is displayed in an isometric view")]
fn given_open_solid_10_isometric_4(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` has one edge selected")]
fn given_open_solid_10_with_one_edge_selected(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/new-sketch/solid-10.opd");
}

#[when("the user clicks its top face")]
fn when_click_top_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[when("the user clicks its front face")]
fn when_click_front_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[when("the user clicks the upper front edge")]
fn when_click_upper_front_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[when("the user clicks its lower front edge")]
fn when_click_lower_front_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the face appears cyan with a bright green outline and a mini-toolbar appears")]
fn then_face_cyan_green_and_mini_toolbar(_world: &mut BddWorld) {
    expect::not_implemented(
        "the face appears cyan with a bright green outline and a mini-toolbar appears",
    );
}

#[then("the face shows a cyan fill with a bright green outline")]
fn then_face_shows_cyan_fill_and_green_outline(_world: &mut BddWorld) {
    expect::not_implemented("the face shows a cyan fill with a bright green outline");
}

#[then("a nearby pick cue identifies 1 Face")]
fn then_nearby_pick_cue_identifies_one_face(_world: &mut BddWorld) {
    expect::not_implemented("a nearby pick cue identifies 1 Face");
}

#[then("a compact contextual toolbar appears beside the picked face")]
fn then_compact_toolbar_beside_picked_face(_world: &mut BddWorld) {
    expect::not_implemented("a compact contextual toolbar appears beside the picked face");
}

#[then("the edge appears bright green and a mini-toolbar appears")]
fn then_edge_bright_green_and_mini_toolbar(_world: &mut BddWorld) {
    expect::not_implemented("the edge appears bright green and a mini-toolbar appears");
}
