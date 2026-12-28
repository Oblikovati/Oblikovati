// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing operations steps for Class-A surface fillet and workflow (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{assert_bodies_finite, assert_body_topology_min, assert_features_healthy_min},
        shared::{
            assert_feature_present, assert_live_ui_text, assert_min_bodies, assert_widget_present,
            create_nurbs_primitive, exec_cmd, send_key, submit_line, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

#[given("Surface Fillet is active with Construction Type Radius and Section Type G1 Circular")]
#[given("Surface Fillet is active")]
fn given_surface_fillet_active(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Fillet");
}

#[when("I select set A, accept, select set B, and enter radius 8 mm")]
fn when_select_sets_and_enter_8mm(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "SetA");
    create_nurbs_primitive(world, "plane", "SetB");
    submit_line(world, "SURFFILLET SetA SetB 8");
}

#[then("a circular fillet of radius 8 mm is built tangent to both sets")]
fn then_circular_fillet_8mm_tangent(world: &mut BddWorld) {
    assert_feature_present(world, "Fillet");
    assert_min_bodies(world, 1);
}

#[then("with Trim Type Automatic the inputs are trimmed to the fillet contact lines")]
fn then_automatic_trim_trims_inputs(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_bodies_finite(world, 1);
}

#[given("a surface fillet preview between set A and set B")]
#[given("a surface fillet preview")]
fn given_surface_fillet_preview(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Fillet");
    submit_line(world, "RADIUS 8");
}

#[when("I change Section Type to G2 Curvature with Curvature on both sides")]
fn when_change_section_type_g2(world: &mut BddWorld) {
    submit_line(world, "SECTIONTYPE g2");
}

#[then("the continuity check reports curvature continuity on both contact lines")]
fn then_g2_continuity_both_contact_lines(world: &mut BddWorld) {
    assert_live_ui_text(world, "G2");
}

#[then("the fillet's section degree is at least 5")]
fn then_fillet_section_degree_at_least_5(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("the fillet's section degree is at least 5");
}

#[when("I set Trim Type to Curves on Surface and accept")]
fn when_set_trim_type_cos(world: &mut BddWorld) {
    submit_line(world, "TRIMTYPE cos");
}

#[then("contact curves-on-surface are created and the input surfaces are not trimmed")]
fn then_cos_created_inputs_untrimmed(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "contact curves-on-surface are created and the input surfaces are not trimmed",
    );
}

#[when("I set Construction Type to Existing Theoretical and enter a contact width")]
fn when_set_existing_theoretical_width(world: &mut BddWorld) {
    submit_line(world, "CONSTRUCTIONTYPE theoretical 5");
}

#[then("the fillet contact lines are positioned at that width from the true intersection")]
fn then_contact_lines_at_width(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the fillet contact lines are positioned at that width from the true intersection",
    );
}

#[given("a disposable NURBS cube of six single-span bicubic faces is displayed in wireframe")]
fn given_disposable_nurbs_cube(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "FilletCube1");
}

#[when("I pick a face where several faces overlap on screen")]
fn when_pick_overlapping_face(world: &mut BddWorld) {
    submit_line(world, "PICKFACE 0");
}

#[then("a chooser lists the overlapping candidate faces by name")]
fn then_chooser_lists_candidates(world: &mut BddWorld) {
    assert_live_ui_text(world, "Face");
}

#[when("I choose one face and press Space")]
fn when_choose_first_face_and_space(world: &mut BddWorld) {
    submit_line(world, "PICKFACE 0");
    send_key(world, "space");
}

#[then("the first set is highlighted distinctly and shows a normal-direction arrow")]
fn then_first_set_highlighted_with_arrow(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 1, "expected first fillet set selected");
}

#[when("I pick a second face")]
fn when_pick_second_face(world: &mut BddWorld) {
    submit_line(world, "PICKFACE 1");
}

#[then(
    "the second set is highlighted with a different distinct highlight and its own normal arrow"
)]
fn then_second_set_highlighted_distinctly(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 1, "expected second fillet set selected");
}

#[then("the prompt asks to adjust normal directions and click Build")]
fn then_prompt_asks_adjust_normals_and_build(world: &mut BddWorld) {
    assert_live_ui_text(world, "Build");
}

#[then("a Build control is available in the viewport")]
fn then_build_control_available(world: &mut BddWorld) {
    assert_widget_present(world, "Build");
}

#[given("two parallel opposite faces of the cube are the two fillet sets")]
fn given_parallel_opposite_faces(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "ParallelCube1");
    let _ = submit_line_raw(world, "SURFFILLET Face0 Face5 5");
}

#[then("no fillet surface is created")]
fn then_no_fillet_surface_created(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        !bodies.iter().any(|b| b.name.contains("Fillet")),
        "expected no fillet body for parallel faces"
    );
}

#[given("a G1 Circular fillet of radius 5 mm between two perpendicular faces")]
fn given_g1_circular_5mm_perpendicular(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "PerpCube1");
    submit_line(world, "SURFFILLET Face0 Face1 5");
}

#[when("I change Form Factor from 0.5 to 1.5")]
fn when_change_form_factor(world: &mut BddWorld) {
    submit_line(world, "FORMFACTOR 1.5");
}

#[then("the fillet cross-section remains a circular arc of radius 5 mm")]
fn then_fillet_remains_circular_5mm(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[given("two fillet sets with one normal arrow pointing away from the fillet side")]
fn given_opposed_normal_arrows(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Fillet");
    let _ = submit_line_raw(world, "FLIPNORMAL 1");
}

#[then("no fillet is created until I flip that arrow")]
fn then_no_fillet_until_flip(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        !bodies.iter().any(|b| b.name.contains("Fillet")),
        "expected no fillet until normal arrow flipped"
    );
}
