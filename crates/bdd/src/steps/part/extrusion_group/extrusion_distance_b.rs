// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion plane offset, handle, driven distance, dimension pick, and cone offset steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box,
        open_part_fixture, open_part_panel, select_first_body_face, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a fresh copy of `fixtures/cad/extrusion/profile-from-plane-3mm.opd` is open")]
fn given_open_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/profile-from-plane-3mm.opd");
}

#[given(
    "the user makes Sketch1 and Work Plane1 visible and selects the sketch's rectangular profile"
)]
fn given_start_from_rectangle(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("Work Plane1 is parallel to and 3 mm from the sketch plane in the default direction")]
fn given_offset_plane_is_visible(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user selects that work plane as From and specifies a distance of 8 mm")]
fn when_select_eight_millimeter_extent(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("a valid extrusion starts at the work plane")]
fn then_preview_starts_at_plane(_world: &mut BddWorld) {
    expect::not_implemented("a valid extrusion starts at the work plane");
}

#[then("the other cap is 8 mm farther in the default direction")]
fn then_preview_ends_at_distance(_world: &mut BddWorld) {
    expect::not_implemented("the other cap is 8 mm farther in the default direction");
}

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open in Extrude with a distance preview")]
fn given_open_preview(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("the user drags the distance manipulator along the extrusion direction")]
fn when_drag_distance_a(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Distance A changes with the viewport dimension and the preview depth")]
fn then_distance_fields_follow_drag(_world: &mut BddWorld) {
    expect::not_implemented("Distance A changes with the viewport dimension and the preview depth");
}

#[when("the user enters 8 mm in Distance A")]
fn when_set_distance_a_from_panel(world: &mut BddWorld) {
    type_part_text(world, "8");
}

#[then("the viewport dimension reads 8 mm and the preview returns to that depth")]
fn then_handle_follows_typed_distance(_world: &mut BddWorld) {
    expect::not_implemented(
        "the viewport dimension reads 8 mm and the preview returns to that depth",
    );
}

#[given("a fresh copy of `fixtures/cad/extrusion/profile-depth-4mm.opd` is open")]
fn given_open_driven_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/profile-depth-4mm.opd");
}

#[given("the user makes Sketch1 visible and selects its rectangular profile")]
fn given_choose_rectangular_profile(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user starts a fixed-distance extrusion and enters Depth * 2 into Distance A")]
fn when_enter_expression(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the preview has a depth of 8 mm and OK is enabled")]
fn then_expression_preview(_world: &mut BddWorld) {
    expect::not_implemented("the preview has a depth of 8 mm and OK is enabled");
}

#[when("the user accepts the feature and changes Depth to 5 mm in the part parameters")]
fn when_update_driver(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the extrusion updates to a depth of 10 mm")]
fn then_feature_tracks_driver(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion updates to a depth of 10 mm");
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-dimension-pick.opd` is open with a rectangle and separate 3 mm circle dimensioned as d2"
)]
fn given_open_dimension_fixture(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-dimension-pick.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given("two disjoint closed loops and one rectangle selected for extrusion")]
fn given_pinned_dimension_fixture(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the rectangular profile is selected in an active Extrude preview")]
fn given_open_rectangle_preview(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("the user opens the Distance A editor menu and chooses Measure")]
fn when_choose_measure(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the status area asks the user to select a dimension to reference the parameter")]
fn then_measure_prompt(_world: &mut BddWorld) {
    expect::not_implemented(
        "the status area asks the user to select a dimension to reference the parameter",
    );
}

#[when("the circle dimension annotation is picked")]
fn when_click_circle_dimension(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Distance A references d2 instead of adding another profile")]
fn then_preview_uses_measured_parameter(_world: &mut BddWorld) {
    expect::not_implemented("Distance A references d2 instead of adding another profile");
}

#[then("a later pick produces invalid d2d2 and disabled OK")]
fn then_repeated_pick_validates_as_authored(_world: &mut BddWorld) {
    expect::not_implemented("a later pick produces invalid d2d2 and disabled OK");
}

#[then("no new extrusion is accepted")]
fn then_cancel_keeps_source_only(_world: &mut BddWorld) {
    expect::not_implemented("no new extrusion is accepted");
}

#[given("a 6 mm diameter cylinder 8 mm long with a 60 deg conical dimple cut into its end face")]
fn given_cylinder_with_conical_dimple(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "a hexagon pocket is cut from the end face with offset-from-surface 3 mm from the conical face"
)]
fn when_cut_hexagon_pocket_offset_from_cone(world: &mut BddWorld) {
    type_part_text(world, "3");
}

#[then("the pocket floor lies 3 mm beyond the cone apex")]
fn then_assert_pocket_floor_beyond_cone_apex(_world: &mut BddWorld) {
    expect::not_implemented("the pocket floor lies 3 mm beyond the cone apex");
}

#[then("the volume removed is about 27 mm3 for a 1.732 mm circumradius hexagon")]
fn then_assert_offset_cone_volume_removed(_world: &mut BddWorld) {
    expect::not_implemented(
        "the volume removed is about 27 mm3 for a 1.732 mm circumradius hexagon",
    );
}
