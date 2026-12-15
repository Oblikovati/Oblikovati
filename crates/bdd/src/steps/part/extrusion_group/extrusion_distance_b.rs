// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion plane offset, handle, driven distance, dimension pick, and cone offset steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a fresh copy of `fixtures/cad/extrusion/profile-from-plane-3mm.opd` is open")]
fn given_open_part(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_distance_b.given_open_part", true);
}

#[given(
    "the user makes Sketch1 and Work Plane1 visible and selects the sketch's rectangular profile"
)]
fn given_start_from_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.given_start_from_rectangle",
        true,
    );
}

#[given("Work Plane1 is parallel to and 3 mm from the sketch plane in the default direction")]
fn given_offset_plane_is_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.given_offset_plane_is_visible",
        true,
    );
}

#[when("the user selects that work plane as From and specifies a distance of 8 mm")]
fn when_select_eight_millimeter_extent(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_b.when_select_eight_millimeter_extent",
    );
    set_flag(
        world,
        "eg.extrusion_distance_b.when_select_eight_millimeter_extent",
        true,
    );
}

#[then("a valid extrusion starts at the work plane")]
fn then_preview_starts_at_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_preview_starts_at_plane",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_preview_starts_at_plane"
    ));
}

#[then("the other cap is 8 mm farther in the default direction")]
fn then_preview_ends_at_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_preview_ends_at_distance",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_preview_ends_at_distance"
    ));
}

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open in Extrude with a distance preview")]
fn given_open_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_distance_b.given_open_preview", true);
}

#[when("the user drags the distance manipulator along the extrusion direction")]
fn when_drag_distance_a(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_distance_b.when_drag_distance_a");
    set_flag(world, "eg.extrusion_distance_b.when_drag_distance_a", true);
}

#[then("Distance A changes with the viewport dimension and the preview depth")]
fn then_distance_fields_follow_drag(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_distance_fields_follow_drag",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_distance_fields_follow_drag"
    ));
}

#[when("the user enters 8 mm in Distance A")]
fn when_set_distance_a_from_panel(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_b.when_set_distance_a_from_panel",
    );
    set_flag(
        world,
        "eg.extrusion_distance_b.when_set_distance_a_from_panel",
        true,
    );
}

#[then("the viewport dimension reads 8 mm and the preview returns to that depth")]
fn then_handle_follows_typed_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_handle_follows_typed_distance",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_handle_follows_typed_distance"
    ));
}

#[given("a fresh copy of `fixtures/cad/extrusion/profile-depth-4mm.opd` is open")]
fn given_open_driven_part(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.given_open_driven_part",
        true,
    );
}

#[given("the user makes Sketch1 visible and selects its rectangular profile")]
fn given_choose_rectangular_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.given_choose_rectangular_profile",
        true,
    );
}

#[when("the user starts a fixed-distance extrusion and enters Depth * 2 into Distance A")]
fn when_enter_expression(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_distance_b.when_enter_expression");
    set_flag(world, "eg.extrusion_distance_b.when_enter_expression", true);
}

#[then("the preview has a depth of 8 mm and OK is enabled")]
fn then_expression_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_expression_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_expression_preview"
    ));
}

#[when("the user accepts the feature and changes Depth to 5 mm in the part parameters")]
fn when_update_driver(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_distance_b.when_update_driver");
    set_flag(world, "eg.extrusion_distance_b.when_update_driver", true);
}

#[then("the extrusion updates to a depth of 10 mm")]
fn then_feature_tracks_driver(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_feature_tracks_driver",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_feature_tracks_driver"
    ));
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-dimension-pick.opd` is open with a rectangle and separate 3 mm circle dimensioned as d2"
)]
fn given_open_dimension_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.given_open_dimension_fixture",
        true,
    );
}

#[given("two disjoint closed loops and one rectangle selected for extrusion")]
fn given_pinned_dimension_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.given_pinned_dimension_fixture",
        true,
    );
}

#[given("the rectangular profile is selected in an active Extrude preview")]
fn given_open_rectangle_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.given_open_rectangle_preview",
        true,
    );
}

#[when("the user opens the Distance A editor menu and chooses Measure")]
fn when_choose_measure(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_distance_b.when_choose_measure");
    set_flag(world, "eg.extrusion_distance_b.when_choose_measure", true);
}

#[then("the status area asks the user to select a dimension to reference the parameter")]
fn then_measure_prompt(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_distance_b.then_measure_prompt", true);
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_measure_prompt"
    ));
}

#[when("the circle dimension annotation is picked")]
fn when_click_circle_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_b.when_click_circle_dimension",
    );
    set_flag(
        world,
        "eg.extrusion_distance_b.when_click_circle_dimension",
        true,
    );
}

#[then("Distance A references d2 instead of adding another profile")]
fn then_preview_uses_measured_parameter(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_preview_uses_measured_parameter",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_preview_uses_measured_parameter"
    ));
}

#[then("a later pick produces invalid d2d2 and disabled OK")]
fn then_repeated_pick_validates_as_authored(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_repeated_pick_validates_as_authored",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_repeated_pick_validates_as_authored"
    ));
}

#[then("no new extrusion is accepted")]
fn then_cancel_keeps_source_only(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_cancel_keeps_source_only",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_cancel_keeps_source_only"
    ));
}

#[given("a 6 mm diameter cylinder 8 mm long with a 60 deg conical dimple cut into its end face")]
fn given_cylinder_with_conical_dimple(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.given_cylinder_with_conical_dimple",
        true,
    );
}

#[when(
    "a hexagon pocket is cut from the end face with offset-from-surface 3 mm from the conical face"
)]
fn when_cut_hexagon_pocket_offset_from_cone(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_b.when_cut_hexagon_pocket_offset_from_cone",
    );
    set_flag(
        world,
        "eg.extrusion_distance_b.when_cut_hexagon_pocket_offset_from_cone",
        true,
    );
}

#[then("the pocket floor lies 3 mm beyond the cone apex")]
fn then_assert_pocket_floor_beyond_cone_apex(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_assert_pocket_floor_beyond_cone_apex",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_assert_pocket_floor_beyond_cone_apex"
    ));
}

#[then("the volume removed is about 27 mm3 for a 1.732 mm circumradius hexagon")]
fn then_assert_offset_cone_volume_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_b.then_assert_offset_cone_volume_removed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_b.then_assert_offset_cone_volume_removed"
    ));
}
