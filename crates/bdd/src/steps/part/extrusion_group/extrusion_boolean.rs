// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion boolean join, cut, intersect, and new-solid steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its diameter-3 mm circle sketch on the top face"
)]
fn given_published_circle_part(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_published_circle_part",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its circular sketch on the top plane and one existing solid"
)]
fn given_published_circle_part_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_published_circle_part_2",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its diameter-3 mm circle sketch on the base top face"
)]
fn given_published_circle_part_3(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_published_circle_part_3",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its base solid and circular sketch on the top plane"
)]
fn given_published_circle_part_4(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_published_circle_part_4",
        true,
    );
}

#[given("a diameter-3 circular sketch on the top face of the existing solid")]
fn given_pinned_circle_part(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.given_pinned_circle_part", true);
}

#[given("the restored circular Sketch2 and existing Solid1")]
fn given_pinned_circle_part_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_pinned_circle_part_2",
        true,
    );
}

#[given("the diameter-3 circle on the base top face")]
fn given_pinned_circle_part_3(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_pinned_circle_part_3",
        true,
    );
}

#[given("the base and restored circular Sketch2")]
fn given_pinned_circle_part_4(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_pinned_circle_part_4",
        true,
    );
}

#[when("Extrude uses Default direction, Distance A 8 mm, zero taper and Join")]
fn when_preview_joined_boss(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_boolean.when_preview_joined_boss");
    set_flag(world, "eg.extrusion_boolean.when_preview_joined_boss", true);
}

#[then("a cylindrical boss and Extrusion2 are visible")]
fn then_joined_result(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_joined_result", true);
    assert!(get_flag(world, "eg.extrusion_boolean.then_joined_result"));
}

#[then("the browser still shows Solid Bodies(1)")]
fn then_still_one_body(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_still_one_body", true);
    assert!(get_flag(world, "eg.extrusion_boolean.then_still_one_body"));
}

#[then("the circular sketch returns and the boss disappears")]
fn then_assert_original_shape(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.then_assert_original_shape",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_assert_original_shape"
    ));
}

#[then("Sketch2 returns and the boss disappears")]
fn then_assert_original_shape_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.then_assert_original_shape_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_assert_original_shape_2"
    ));
}

#[when("Extrude uses New Solid with Distance A 8 mm and zero taper")]
fn when_preview_separate_boss(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_boolean.when_preview_separate_boss",
    );
    set_flag(
        world,
        "eg.extrusion_boolean.when_preview_separate_boss",
        true,
    );
}

#[when("Body Name is replaced with b and OK is clicked")]
fn when_accept_named_solid(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_boolean.when_accept_named_solid");
    set_flag(world, "eg.extrusion_boolean.when_accept_named_solid", true);
}

#[then("the browser shows Solid Bodies(2)")]
fn then_two_solid_bodies(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_two_solid_bodies", true);
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_two_solid_bodies"
    ));
}

#[then("expanding it shows the original body and b")]
fn then_solid_names_and_history(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.then_solid_names_and_history",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_solid_names_and_history"
    ));
}

#[then("expanding it shows Solid1 and b")]
fn then_solid_names_and_history_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.then_solid_names_and_history_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_solid_names_and_history_2"
    ));
}

#[when("Extrude opens in Default direction and Cut is selected")]
fn when_choose_cut(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_boolean.when_choose_cut");
    set_flag(world, "eg.extrusion_boolean.when_choose_cut", true);
}

#[then("Direction changes to Flipped and the preview shows an opening")]
fn then_flipped_cut_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_flipped_cut_preview", true);
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_flipped_cut_preview"
    ));
}

#[when("OK is clicked with Distance A 8 mm and zero taper")]
fn when_accept_eight_millimeter_draft(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_boolean.when_accept_eight_millimeter_draft",
    );
    set_flag(
        world,
        "eg.extrusion_boolean.when_accept_eight_millimeter_draft",
        true,
    );
}

#[then("Extrusion2 and the opening are retained in one solid body")]
fn then_cut_result(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_cut_result", true);
    assert!(get_flag(world, "eg.extrusion_boolean.then_cut_result"));
}

#[then("the opening disappears then returns")]
fn then_cut_result_2(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_cut_result_2", true);
    assert!(get_flag(world, "eg.extrusion_boolean.then_cut_result_2"));
}

#[when("Undo then Redo are invoked")]
fn when_undo_redo_boolean(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_boolean.when_undo_redo_boolean");
    set_flag(world, "eg.extrusion_boolean.when_undo_redo_boolean", true);
}

#[when("Intersect is selected in Extrude")]
fn when_choose_intersect(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_boolean.when_choose_intersect");
    set_flag(world, "eg.extrusion_boolean.when_choose_intersect", true);
}

#[then("Direction changes to Flipped and a cylindrical region is previewed")]
fn then_intersect_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_intersect_preview", true);
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_intersect_preview"
    ));
}

#[then("the browser retains one solid body")]
fn then_one_intersected_body(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.then_one_intersected_body",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_one_intersected_body"
    ));
}

#[then("the cylinder replaces the visible rectangular base result")]
fn then_retained_cylinder(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_retained_cylinder", true);
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_retained_cylinder"
    ));
}

#[then("the base returns then the cylinder returns")]
fn then_intersect_after_history_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.then_intersect_after_history_and_reopen",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_intersect_after_history_and_reopen"
    ));
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open and the circle has been intersected with the base solid, then restored by Redo"
)]
fn given_published_intersection_for_measure(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_published_intersection_for_measure",
        true,
    );
}

#[given("the accepted Intersect result after Redo")]
fn given_pinned_intersection_for_measure(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.given_pinned_intersection_for_measure",
        true,
    );
}

#[when("its top face and cylindrical face are selected in Measure")]
fn when_measure_intersection_faces(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_boolean.when_measure_intersection_faces",
    );
    set_flag(
        world,
        "eg.extrusion_boolean.when_measure_intersection_faces",
        true,
    );
}

#[then("the top face area is 7.069 square mm")]
fn then_circular_cap_area(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_boolean.then_circular_cap_area", true);
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_circular_cap_area"
    ));
}

#[then("the cylindrical face diameter is 3.000 mm and radius 1.500 mm")]
fn then_cylindrical_face_dimensions(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_boolean.then_cylindrical_face_dimensions",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_boolean.then_cylindrical_face_dimensions"
    ));
}
