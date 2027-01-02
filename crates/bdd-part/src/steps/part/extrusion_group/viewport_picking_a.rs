// SPDX-License-Identifier: GPL-2.0-only
//! Click a body, a sketch line, a face, and an edge in the view (#4305, #4432).

use super::viewport_selection::{
    LOWER_FRONT, UPPER_FRONT, click_edge, click_face, has_cue, has_toolbar, is_selected,
};
use crate::{
    steps::{
        expect,
        part::{drawn_part, panel, preview_view, shared::open_part_fixture, solid_pick},
        shell::verify,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const BLOCK: &str = "fixtures/cad/new-sketch/solid-10.opd";
const EDGES: &str = "Edges or Profile";

#[given("`fixtures/cad/body-properties-start.opd` is open in the part modeling workspace")]
fn given_open_body_properties_start(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/body-properties-start.opd");
    expect::solid_count(world, 1);
}

#[given("Bend Part is open with its Solid selector active")]
fn given_open_bend_part_with_solid_active(world: &mut BddWorld) {
    panel::open(world, "Modify.BendPart", "Bend Part");
    panel::make_empty(world, "Solid");
    panel::press(world, "Solid", "button");
    panel::field_holds(world, "Solid", "0/1");
}

#[when("the user clicks the solid body")]
fn when_click_solid_body_for_bend_part(world: &mut BddWorld) {
    solid_pick::click_body(world, 0);
}

#[then("the selector reports 1 Solid")]
fn then_bend_part_selector_reports_one_solid(world: &mut BddWorld) {
    panel::field_holds(world, "Solid", "1/1");
}

#[then("the Bend Line selector remains unfilled until a bend line is selected")]
fn then_bend_line_remains_unfilled(world: &mut BddWorld) {
    panel::field_holds(world, "Bend Line", "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open with its rectangular sketch visible")]
fn given_open_revolve_profile_fixture(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    assert!(drawn_part::sketch_info(world, 0).visible, "Sketch1 in view");
}

#[given("a rectangular boundary contains four connected edges")]
fn given_rectangular_boundary_has_four_edges(world: &mut BddWorld) {
    let regions = drawn_part::profiles(world, 0);
    assert_eq!(regions.len(), 1, "regions of the rectangle: {regions:?}");
    panel::field_holds(world, EDGES, "0 (min 1)");
}

#[when("the user clicks one boundary edge")]
fn when_click_one_boundary_edge(world: &mut BddWorld) {
    let [x, y] = drawn_part::middle_of_first_line(world, 0);
    panel::press(world, EDGES, "button");
    solid_pick::click_space(world, [x, y, 0.0]);
}

#[then("the selector collects four connected edges")]
fn then_boundary_patch_collects_four_edges(world: &mut BddWorld) {
    panel::field_holds(world, EDGES, "4 (min 1)");
}

#[then("the preview appears")]
fn then_boundary_patch_preview_appears(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open")]
#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with no face selected")]
#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with no edge selected")]
#[given("`fixtures/cad/new-sketch/solid-10.opd` is displayed in an isometric view")]
fn given_open_solid_10(world: &mut BddWorld) {
    open_part_fixture(world, BLOCK);
    expect::solid_count(world, 1);
    verify::selection_count(world, 0);
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` has one edge selected")]
fn given_open_solid_10_with_one_edge_selected(world: &mut BddWorld) {
    given_open_solid_10(world);
    when_click_upper_front_edge(world);
    is_selected(world, "edge");
}

#[when("the user clicks its top face")]
fn when_click_top_face(world: &mut BddWorld) {
    click_face(world, [0.0, 1.0, 0.0]);
}

#[when("the user clicks its front face")]
fn when_click_front_face(world: &mut BddWorld) {
    click_face(world, [0.0, 0.0, 1.0]);
}

#[when("the user clicks the upper front edge")]
fn when_click_upper_front_edge(world: &mut BddWorld) {
    click_edge(world, UPPER_FRONT);
}

#[when("the user clicks its lower front edge")]
fn when_click_lower_front_edge(world: &mut BddWorld) {
    click_edge(world, LOWER_FRONT);
}

#[then("the face appears cyan with a bright green outline and a mini-toolbar appears")]
fn then_face_is_marked_with_toolbar(world: &mut BddWorld) {
    is_selected(world, "face");
    has_toolbar(world);
}

#[then("the face shows a cyan fill with a bright green outline")]
fn then_face_is_marked(world: &mut BddWorld) {
    is_selected(world, "face");
}

#[then("a nearby pick cue identifies 1 Face")]
fn then_nearby_pick_cue_identifies_one_face(world: &mut BddWorld) {
    has_cue(world, "1. Face");
}

#[then("a compact contextual toolbar appears beside the picked face")]
#[then("a compact contextual toolbar appears beside the picked edge")]
fn then_compact_toolbar(world: &mut BddWorld) {
    has_toolbar(world);
}

#[then("the edge appears bright green and a mini-toolbar appears")]
fn then_edge_is_marked_with_toolbar(world: &mut BddWorld) {
    is_selected(world, "edge");
    has_toolbar(world);
}
