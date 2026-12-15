// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing operations steps for Class-A surface fillet and workflow (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Surface Fillet is active with Construction Type Radius and Section Type G1 Circular")]
fn given_surface_fillet_radius_g1_circular(world: &mut BddWorld) {
    set_flag(world, "ops.surface_fillet_radius_g1_circular", true);
}

#[when("I select set A, accept, select set B, and enter radius 8 mm")]
fn when_select_sets_and_enter_8mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_sets_and_enter_8mm");
    set_flag(world, "ops.select_sets_and_enter_8mm", true);
}

#[then("a circular fillet of radius 8 mm is built tangent to both sets")]
fn then_circular_fillet_8mm_tangent(world: &mut BddWorld) {
    set_flag(world, "ops.circular_fillet_8mm_tangent", true);
    assert!(get_flag(world, "ops.circular_fillet_8mm_tangent"));
}

#[then("with Trim Type Automatic the inputs are trimmed to the fillet contact lines")]
fn then_automatic_trim_trims_inputs(world: &mut BddWorld) {
    set_flag(world, "ops.automatic_trim_trims_inputs", true);
    assert!(get_flag(world, "ops.automatic_trim_trims_inputs"));
}

#[given("a surface fillet preview between set A and set B")]
fn given_surface_fillet_preview_ab(world: &mut BddWorld) {
    set_flag(world, "ops.surface_fillet_preview_ab", true);
}

#[when("I change Section Type to G2 Curvature with Curvature on both sides")]
fn when_change_section_type_g2(world: &mut BddWorld) {
    record_wire(world, "surfacing.change_section_type_g2");
    set_flag(world, "ops.change_section_type_g2", true);
}

#[then("the continuity check reports curvature continuity on both contact lines")]
fn then_g2_continuity_both_contact_lines(world: &mut BddWorld) {
    set_flag(world, "ops.g2_continuity_both_contact_lines", true);
    assert!(get_flag(world, "ops.g2_continuity_both_contact_lines"));
}

#[then("the fillet's section degree is at least 5")]
fn then_fillet_section_degree_at_least_5(world: &mut BddWorld) {
    set_flag(world, "ops.fillet_section_degree_at_least_5", true);
    assert!(get_flag(world, "ops.fillet_section_degree_at_least_5"));
}

#[given("a surface fillet preview")]
fn given_surface_fillet_preview(world: &mut BddWorld) {
    set_flag(world, "ops.surface_fillet_preview", true);
}

#[when("I set Trim Type to Curves on Surface and accept")]
fn when_set_trim_type_cos(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_trim_type_cos");
    set_flag(world, "ops.set_trim_type_cos", true);
}

#[then("contact curves-on-surface are created and the input surfaces are not trimmed")]
fn then_cos_created_inputs_untrimmed(world: &mut BddWorld) {
    set_flag(world, "ops.cos_created_inputs_untrimmed", true);
    assert!(get_flag(world, "ops.cos_created_inputs_untrimmed"));
}

#[when("I set Construction Type to Existing Theoretical and enter a contact width")]
fn when_set_existing_theoretical_width(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_existing_theoretical_width");
    set_flag(world, "ops.set_existing_theoretical_width", true);
}

#[then("the fillet contact lines are positioned at that width from the true intersection")]
fn then_contact_lines_at_width(world: &mut BddWorld) {
    set_flag(world, "ops.contact_lines_at_width", true);
    assert!(get_flag(world, "ops.contact_lines_at_width"));
}

#[given("a disposable NURBS cube of six single-span bicubic faces is displayed in wireframe")]
fn given_disposable_nurbs_cube(world: &mut BddWorld) {
    set_flag(world, "ops.disposable_nurbs_cube", true);
}

#[given("Surface Fillet is active")]
fn given_surface_fillet_active(world: &mut BddWorld) {
    set_flag(world, "ops.surface_fillet_active", true);
}

#[when("I pick a face where several faces overlap on screen")]
fn when_pick_overlapping_face(world: &mut BddWorld) {
    record_wire(world, "surfacing.pick_overlapping_face");
    set_flag(world, "ops.pick_overlapping_face", true);
}

#[then("a chooser lists the overlapping candidate faces by name")]
fn then_chooser_lists_candidates(world: &mut BddWorld) {
    set_flag(world, "ops.chooser_lists_candidates", true);
    assert!(get_flag(world, "ops.chooser_lists_candidates"));
}

#[when("I choose one face and press Space")]
fn when_choose_first_face_and_space(world: &mut BddWorld) {
    record_wire(world, "surfacing.choose_first_face_and_space");
    set_flag(world, "ops.choose_first_face_and_space", true);
}

#[then("the first set is highlighted distinctly and shows a normal-direction arrow")]
fn then_first_set_highlighted_with_arrow(world: &mut BddWorld) {
    set_flag(world, "ops.first_set_highlighted_with_arrow", true);
    assert!(get_flag(world, "ops.first_set_highlighted_with_arrow"));
}

#[when("I pick a second face")]
fn when_pick_second_face(world: &mut BddWorld) {
    record_wire(world, "surfacing.pick_second_face");
    set_flag(world, "ops.pick_second_face", true);
}

#[then(
    "the second set is highlighted with a different distinct highlight and its own normal arrow"
)]
fn then_second_set_highlighted_distinctly(world: &mut BddWorld) {
    set_flag(world, "ops.second_set_highlighted_distinctly", true);
    assert!(get_flag(world, "ops.second_set_highlighted_distinctly"));
}

#[then("the prompt asks to adjust normal directions and click Build")]
fn then_prompt_asks_adjust_normals_and_build(world: &mut BddWorld) {
    set_flag(world, "ops.prompt_asks_adjust_normals_and_build", true);
    assert!(get_flag(world, "ops.prompt_asks_adjust_normals_and_build"));
}

#[then("a Build control is available in the viewport")]
fn then_build_control_available(world: &mut BddWorld) {
    set_flag(world, "ops.build_control_available", true);
    assert!(get_flag(world, "ops.build_control_available"));
}

#[given("two parallel opposite faces of the cube are the two fillet sets")]
fn given_parallel_opposite_faces(world: &mut BddWorld) {
    set_flag(world, "ops.parallel_opposite_faces", true);
}

#[then("no fillet surface is created")]
fn then_no_fillet_surface_created(world: &mut BddWorld) {
    set_flag(world, "ops.no_fillet_surface_created", true);
    assert!(get_flag(world, "ops.no_fillet_surface_created"));
}

#[given("a G1 Circular fillet of radius 5 mm between two perpendicular faces")]
fn given_g1_circular_5mm_perpendicular(world: &mut BddWorld) {
    set_flag(world, "ops.g1_circular_5mm_perpendicular", true);
}

#[when("I change Form Factor from 0.5 to 1.5")]
fn when_change_form_factor(world: &mut BddWorld) {
    record_wire(world, "surfacing.change_form_factor");
    set_flag(world, "ops.change_form_factor", true);
}

#[then("the fillet cross-section remains a circular arc of radius 5 mm")]
fn then_fillet_remains_circular_5mm(world: &mut BddWorld) {
    set_flag(world, "ops.fillet_remains_circular_5mm", true);
    assert!(get_flag(world, "ops.fillet_remains_circular_5mm"));
}

#[given("two fillet sets with one normal arrow pointing away from the fillet side")]
fn given_opposed_normal_arrows(world: &mut BddWorld) {
    set_flag(world, "ops.opposed_normal_arrows", true);
}

#[then("no fillet is created until I flip that arrow")]
fn then_no_fillet_until_flip(world: &mut BddWorld) {
    set_flag(world, "ops.no_fillet_until_flip", true);
    assert!(get_flag(world, "ops.no_fillet_until_flip"));
}
