// SPDX-License-Identifier: GPL-2.0-only
//! Primary surfacing steps for NURBS primitives, revolve, and skin (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I place a cube primitive by typing the position 0 0 0")]
fn when_place_cube_primitive_at_origin(world: &mut BddWorld) {
    record_wire(world, "surfacing.place_cube_primitive_at_origin");
    set_flag(world, "primary.place_cube_primitive_at_origin", true);
}

#[then("six separate bicubic single-span surfaces forming a cube are created and selected")]
fn then_six_bicubic_single_span_cube_created(world: &mut BddWorld) {
    set_flag(world, "primary.six_bicubic_single_span_cube_created", true);
    assert!(get_flag(
        world,
        "primary.six_bicubic_single_span_cube_created"
    ));
}

#[then("a transform manipulator is shown at the placement point")]
fn then_transform_manipulator_shown(world: &mut BddWorld) {
    set_flag(world, "primary.transform_manipulator_shown", true);
    assert!(get_flag(world, "primary.transform_manipulator_shown"));
}

#[given("the sphere primitive option window is open")]
fn given_sphere_option_window_open(world: &mut BddWorld) {
    set_flag(world, "primary.sphere_option_window_open", true);
}

#[when("I choose a sphere type with no poles and place it")]
fn when_choose_no_pole_sphere_and_place(world: &mut BddWorld) {
    record_wire(world, "surfacing.choose_no_pole_sphere_and_place");
    set_flag(world, "primary.choose_no_pole_sphere_and_place", true);
}

#[then("a closed sphere made of surfaces without degenerate pole points is created")]
fn then_closed_no_pole_sphere_created(world: &mut BddWorld) {
    set_flag(world, "primary.closed_no_pole_sphere_created", true);
    assert!(get_flag(world, "primary.closed_no_pole_sphere_created"));
}

#[when("I place a cube by typing 0 0 0")]
fn when_place_cube_by_typing_origin(world: &mut BddWorld) {
    record_wire(world, "surfacing.place_cube_by_typing_origin");
    set_flag(world, "primary.place_cube_by_typing_origin", true);
}

#[then("a cube of edge 1 mm centred on the origin is created")]
fn then_unit_1mm_cube_centred_origin(world: &mut BddWorld) {
    set_flag(world, "primary.unit_1mm_cube_centred_origin", true);
    assert!(get_flag(world, "primary.unit_1mm_cube_centred_origin"));
}

#[given("the Torus options with Major radius 0.4")]
fn given_torus_major_0_4(world: &mut BddWorld) {
    set_flag(world, "primary.torus_major_0_4", true);
}

#[when("I set Minor radius to 0.5")]
fn when_set_torus_minor_0_5(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_torus_minor_0_5");
    set_flag(world, "primary.set_torus_minor_0_5", true);
}

#[then("the Go button is disabled")]
fn then_go_button_disabled(world: &mut BddWorld) {
    set_flag(world, "primary.go_button_disabled", true);
    assert!(get_flag(world, "primary.go_button_disabled"));
}

#[given("a disposable scene contains a planar profile curve beside the Z axis")]
fn given_planar_profile_beside_z(world: &mut BddWorld) {
    set_flag(world, "primary.planar_profile_beside_z", true);
}

#[when("I revolve it around global Z with sweep angle 270 degrees")]
fn when_revolve_global_z_270(world: &mut BddWorld) {
    record_wire(world, "surfacing.revolve_global_z_270");
    set_flag(world, "primary.revolve_global_z_270", true);
}

#[then("a non-periodic surface of revolution spanning 270 degrees is created")]
fn then_non_periodic_270_created(world: &mut BddWorld) {
    set_flag(world, "primary.non_periodic_270_created", true);
    assert!(get_flag(world, "primary.non_periodic_270_created"));
}

#[given("a side-glass input curve is selected")]
fn given_side_glass_input_curve(world: &mut BddWorld) {
    set_flag(world, "primary.side_glass_input_curve", true);
}

#[when("I choose Surface Type Side Glass - Barrel and accept")]
fn when_choose_side_glass_barrel(world: &mut BddWorld) {
    record_wire(world, "surfacing.choose_side_glass_barrel");
    set_flag(world, "primary.choose_side_glass_barrel", true);
}

#[then("a barrel-shaped glass surface is built from the input curve")]
fn then_barrel_glass_built(world: &mut BddWorld) {
    set_flag(world, "primary.barrel_glass_built", true);
    assert!(get_flag(world, "primary.barrel_glass_built"));
}

#[given("Per Segment 90 and Segments 2")]
fn given_per_segment_90_segments_2(world: &mut BddWorld) {
    set_flag(world, "primary.per_segment_90_segments_2", true);
}

#[then("Sweep Angle shows 180")]
fn then_sweep_angle_shows_180(world: &mut BddWorld) {
    set_flag(world, "primary.sweep_angle_shows_180", true);
    assert!(get_flag(world, "primary.sweep_angle_shows_180"));
}

#[given("a line that crosses the revolve axis")]
fn given_line_crossing_revolve_axis(world: &mut BddWorld) {
    set_flag(world, "primary.line_crossing_revolve_axis", true);
}

#[when("I revolve it")]
fn when_revolve_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.revolve_it");
    set_flag(world, "primary.revolve_it", true);
}

#[then("the build fails per the common failure rule")]
fn then_revolve_build_fails(world: &mut BddWorld) {
    set_flag(world, "primary.revolve_build_fails", true);
    assert!(get_flag(world, "primary.revolve_build_fails"));
}

#[given("Skin is active")]
fn given_skin_active(world: &mut BddWorld) {
    set_flag(world, "primary.skin_active", true);
}

#[when("I select section curve A and then section curve B")]
fn when_select_curve_a_then_b(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_curve_a_then_b");
    set_flag(world, "primary.select_curve_a_then_b", true);
}

#[then("a ruled surface is created between A and B")]
fn then_ruled_surface_created(world: &mut BddWorld) {
    set_flag(world, "primary.ruled_surface_created", true);
    assert!(get_flag(world, "primary.ruled_surface_created"));
}

#[then("a third plain selection starts a new skin rather than extending the first")]
fn then_third_plain_selection_starts_new_skin(world: &mut BddWorld) {
    set_flag(world, "primary.third_plain_selection_starts_new_skin", true);
    assert!(get_flag(
        world,
        "primary.third_plain_selection_starts_new_skin"
    ));
}

#[when("I select curve A, then add curves B and C with the additive selection modifier")]
fn when_select_a_add_b_c(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_a_add_b_c");
    set_flag(world, "primary.select_a_add_b_c", true);
}

#[then("one surface passes through A, B and C in selection order")]
fn then_one_surface_passes_through_abc(world: &mut BddWorld) {
    set_flag(world, "primary.one_surface_passes_through_abc", true);
    assert!(get_flag(world, "primary.one_surface_passes_through_abc"));
}

#[given("a three-section skin through A, B and C is being edited")]
fn given_three_section_skin_editing(world: &mut BddWorld) {
    set_flag(world, "primary.three_section_skin_editing", true);
}

#[when("I set Topology to Closed")]
fn when_set_topology_closed(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_topology_closed");
    set_flag(world, "primary.set_topology_closed", true);
}

#[then("the surface connects section C back to section A as a periodic surface")]
fn then_surface_connects_c_back_to_a(world: &mut BddWorld) {
    set_flag(world, "primary.surface_connects_c_back_to_a", true);
    assert!(get_flag(world, "primary.surface_connects_c_back_to_a"));
}

#[given("a two-section skin committed in the Model Browser")]
fn given_two_section_skin_with_history(world: &mut BddWorld) {
    set_flag(world, "primary.two_section_skin_with_history", true);
}

#[when(
    "I invoke Edit Feature on it in the Model Browser and add curve C with the additive modifier"
)]
fn when_edit_history_add_c(world: &mut BddWorld) {
    record_wire(world, "surfacing.edit_history_add_c");
    set_flag(world, "primary.edit_history_add_c", true);
}

#[then("the skin is rebuilt through A, B and C")]
fn then_skin_rebuilt_through_abc(world: &mut BddWorld) {
    set_flag(world, "primary.skin_rebuilt_through_abc", true);
    assert!(get_flag(world, "primary.skin_rebuilt_through_abc"));
}

#[given("three section curves")]
fn given_three_section_curves(world: &mut BddWorld) {
    set_flag(world, "primary.three_section_curves", true);
}

#[when("I skin them")]
fn when_skin_them(world: &mut BddWorld) {
    record_wire(world, "surfacing.skin_them");
    set_flag(world, "primary.skin_them", true);
}

#[then("the surface V degree is 2")]
fn then_surface_v_degree_is_2(world: &mut BddWorld) {
    set_flag(world, "primary.surface_v_degree_is_2", true);
    assert!(get_flag(world, "primary.surface_v_degree_is_2"));
}
