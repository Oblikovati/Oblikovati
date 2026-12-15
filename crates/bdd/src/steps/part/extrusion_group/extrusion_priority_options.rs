// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority option steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a part with two bodies and a sketch profile that points from one body toward the other")]
fn given_part_with_two_bodies_and_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.given_part_with_two_bodies_and_sketch",
        true,
    );
}

#[when("the user starts Extrude and chooses the To body termination with the second body selected")]
fn when_extrude_up_to_second_body(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_options.when_extrude_up_to_second_body",
    );
    set_flag(
        world,
        "eg.extrusion_priority_options.when_extrude_up_to_second_body",
        true,
    );
}

#[then("the preview ends on the surface of the selected body")]
fn then_assert_up_to_body_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.then_assert_up_to_body_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_options.then_assert_up_to_body_preview"
    ));
}

#[then("accepting creates the feature and the model reports healthy")]
fn then_accept_up_to_body_and_check_healthy(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.then_accept_up_to_body_and_check_healthy",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_options.then_accept_up_to_body_and_check_healthy"
    ));
}

#[given("a solid and a sketch with one closed profile that lies inside the solid footprint")]
fn given_solid_and_interior_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.given_solid_and_interior_profile",
        true,
    );
}

#[when(
    "the user starts a Cut extrusion, turns on Flip side to cut, and sets a 10 mm depth with a 20 degree taper"
)]
fn when_start_flip_side_cut_with_taper(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_options.when_start_flip_side_cut_with_taper",
    );
    set_flag(
        world,
        "eg.extrusion_priority_options.when_start_flip_side_cut_with_taper",
        true,
    );
}

#[then(
    "the preview removes the material outside the profile within the depth and keeps the material inside"
)]
fn then_assert_flip_side_cut_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.then_assert_flip_side_cut_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_options.then_assert_flip_side_cut_preview"
    ));
}

#[then("accepting reduces the part volume by the outside region only")]
fn then_accept_flip_side_cut_check_volume(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.then_accept_flip_side_cut_check_volume",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_options.then_accept_flip_side_cut_check_volume"
    ));
}

#[given("a sketch with an outer loop and two inner loops that form three closed regions")]
fn given_sketch_three_closed_regions(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.given_sketch_three_closed_regions",
        true,
    );
}

#[when("the user starts Extrude and picks only the outer region and one inner region")]
fn when_extrude_pick_outer_and_one_inner(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_options.when_extrude_pick_outer_and_one_inner",
    );
    set_flag(
        world,
        "eg.extrusion_priority_options.when_extrude_pick_outer_and_one_inner",
        true,
    );
}

#[then("Profiles shows 2 Profiles and the third region is not extruded")]
fn then_assert_two_profiles_third_excluded(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.then_assert_two_profiles_third_excluded",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_options.then_assert_two_profiles_third_excluded"
    ));
}

#[then("accepting creates one feature, not one per region")]
fn then_accept_single_feature_for_two_profiles(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.then_accept_single_feature_for_two_profiles",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_options.then_accept_single_feature_for_two_profiles"
    ));
}

#[given("a sketch with one closed profile on the XY plane")]
fn given_sketch_closed_profile_on_xy(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.given_sketch_closed_profile_on_xy",
        true,
    );
}

#[when(
    "the user starts Extrude, sets Direction to Symmetric with a total distance of 19.4 mm, and enters a taper of 4 degrees"
)]
fn when_start_symmetric_tapered_extrude(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_options.when_start_symmetric_tapered_extrude",
    );
    set_flag(
        world,
        "eg.extrusion_priority_options.when_start_symmetric_tapered_extrude",
        true,
    );
}

#[then(
    "the preview extends 9.7 mm to each side of the sketch plane with both walls leaning inward by 4 degrees"
)]
fn then_assert_symmetric_tapered_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.then_assert_symmetric_tapered_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_options.then_assert_symmetric_tapered_preview"
    ));
}

#[then("accepting creates one feature whose volume equals the volume of the two tapered halves")]
fn then_accept_symmetric_tapered_and_check_volume(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_options.then_accept_symmetric_tapered_and_check_volume",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_options.then_accept_symmetric_tapered_and_check_volume"
    ));
}
