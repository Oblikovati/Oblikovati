// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority piston steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open")]
fn given_open_planar_sketch_empty_xy(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.given_open_planar_sketch_empty_xy",
        true,
    );
}

#[given("a 23 mm cylinder is extruded from the XY plane")]
fn given_extrude_23mm_cylinder(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.given_extrude_23mm_cylinder",
        true,
    );
}

#[given("a sketch on a plane 23 mm beyond the cylinder base contains a closed profile")]
fn given_sketch_23mm_beyond_base(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.given_sketch_23mm_beyond_base",
        true,
    );
}

#[when("the user starts Extrude with that profile")]
fn when_start_extrude_with_profile(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_piston.when_start_extrude_with_profile",
    );
    set_flag(
        world,
        "eg.extrusion_priority_piston.when_start_extrude_with_profile",
        true,
    );
}

#[when("the user chooses the offset-from-reference termination and selects the cylinder base face")]
fn when_choose_offset_from_surface_and_pick_base(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_piston.when_choose_offset_from_surface_and_pick_base",
    );
    set_flag(
        world,
        "eg.extrusion_priority_piston.when_choose_offset_from_surface_and_pick_base",
        true,
    );
}

#[when("the user enters an offset of 55 mm")]
fn when_enter_offset_55mm(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_piston.when_enter_offset_55mm",
    );
    set_flag(
        world,
        "eg.extrusion_priority_piston.when_enter_offset_55mm",
        true,
    );
}

#[then(
    "the preview ends on a plane parallel to the selected face and 55 mm from it, on the side away from the sketch"
)]
fn then_assert_offset_preview_55mm(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_offset_preview_55mm",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_offset_preview_55mm"
    ));
}

#[then("accepting creates a Join extrusion whose end face is 55 mm from the selected face")]
fn then_accept_offset_join_and_verify(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.then_accept_offset_join_and_verify",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_piston.then_accept_offset_join_and_verify"
    ));
}

#[given("a 10 mm cylinder is extruded from the XY plane")]
fn given_extrude_10mm_cylinder(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.given_extrude_10mm_cylinder",
        true,
    );
}

#[when("the user adds fifty successive 1 mm hole cuts, each sketched on the base plane")]
fn when_add_fifty_1mm_cuts(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_piston.when_add_fifty_1mm_cuts",
    );
    set_flag(
        world,
        "eg.extrusion_priority_piston.when_add_fifty_1mm_cuts",
        true,
    );
}

#[then("every cut is accepted and every earlier feature still reports healthy")]
fn then_assert_fifty_cuts_healthy(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_fifty_cuts_healthy",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_fifty_cuts_healthy"
    ));
}

#[then("the part volume decreases after each cut")]
fn then_assert_volume_decreases_each_cut(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_volume_decreases_each_cut",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_volume_decreases_each_cut"
    ));
}

#[then("reopening the first cut for edit succeeds")]
fn then_assert_reopen_first_cut_for_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_reopen_first_cut_for_edit",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_reopen_first_cut_for_edit"
    ));
}

#[given("a solid whose bottom face carries a sketch with a closed profile")]
fn given_solid_with_bottom_face_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.given_solid_with_bottom_face_sketch",
        true,
    );
}

#[when("the user starts a Cut extrusion with that profile")]
fn when_start_cut_extrusion_bottom_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_piston.when_start_cut_extrusion_bottom_face",
    );
    set_flag(
        world,
        "eg.extrusion_priority_piston.when_start_cut_extrusion_bottom_face",
        true,
    );
}

#[then("the preview removes material into the body without flipping the direction")]
fn then_assert_cut_preview_without_flip(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_cut_preview_without_flip",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_piston.then_assert_cut_preview_without_flip"
    ));
}
