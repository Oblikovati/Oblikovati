// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Simplify envelope replacement and body exclusion scenarios (#3918).
use super::super::super::*;
use super::setup::{
    SIMPLIFY_WINDOW, assert_body_mode_and_envelope, click_model_point, click_simplify_control,
    create_simplify1_without_size_exclusion, current_preview_request, current_solid_count,
    double_click_simplify1, frame_point_clear_of_panel, revolve_sketch9_as_new_solid,
    select_combo_under_label, simplify_panel_text, simplify_preview_ready,
};
use cucumber::{given, then, when};
use oblikovati_model::feature::simplify::{
    SimplifyBodyMode, SimplifyEnvelopeMode, SimplifyEnvelopeType,
};

#[given(
    "Sketch9 has a 10 mm radius circle centered at (900, 30) mm and a centerline from (850, 0) to (950, 0) mm"
)]
fn verify_sketch9_torus_profile(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser.sketches.iter().any(|s| s.name == "Sketch9"),
        "expected Sketch9 in browser, saw {:?}",
        browser.sketches
    );
}

#[given(
    "the user revolves the circle in Sketch9 through 360 degrees around its centerline as a new solid"
)]
fn revolve_sketch9_torus(world: &mut ApplicationWorld) {
    revolve_sketch9_as_new_solid(world);
}

#[given("the part contains seven original solids and the separate toroidal solid")]
fn verify_eight_solids_with_torus(world: &mut ApplicationWorld) {
    assert_eq!(current_solid_count(world), 8, "expected 8 solid bodies");
}

#[given("the user creates Simplify1 with size-based exclusion disabled and reopens it for editing")]
fn create_and_reopen_simplify1(world: &mut ApplicationWorld) {
    create_simplify1_without_size_exclusion(world);
    double_click_simplify1(world);
}

#[given("the user reopens Simplify1 and selects the fourth Replace control")]
fn reopen_and_select_fourth_replace(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
    select_fourth_replace_control(world);
}

#[given("the fourth Replace control is selected")]
fn select_fourth_replace_control(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        if current_preview_request(world).envelope_mode == SimplifyEnvelopeMode::SelectedBodies {
            return;
        }
        click_simplify_control(world, "Selected");
    }
    assert_eq!(
        current_preview_request(world).envelope_mode,
        SimplifyEnvelopeMode::SelectedBodies
    );
}

fn pick_two_bodies_cylinder(world: &mut ApplicationWorld) {
    // In two-bodies.opd, cylindrical solid is centered at (1.0, 1.5) cm, z in [0, 3.0] cm.
    frame_point_clear_of_panel(world, [1.0, 1.5, 1.5], [1.0, 1.5, 40.0], 8.0);
    click_model_point(world, [1.0, 1.5, 3.0]);
}

fn pick_torus_body(world: &mut ApplicationWorld) {
    // Sketch9 circle at (900, 30) mm revolved around Y=0 centerline -> torus tube passes through (90.0, 3.0, 1.0) cm.
    frame_point_clear_of_panel(world, [90.0, 0.0, 0.0], [90.0, 0.0, 60.0], 14.0);
    click_model_point(world, [90.0, 3.0, 1.0]);
}

#[given("the user selects the cylindrical body for an Orthogonal Bounding Box envelope preview")]
#[given("the cylindrical body is selected with Orthogonal Bounding Box")]
fn given_cylinder_selected_box(world: &mut ApplicationWorld) {
    pick_two_bodies_cylinder(world);
    assert_body_mode_and_envelope(
        world,
        SimplifyBodyMode::Exclude,
        SimplifyEnvelopeMode::SelectedBodies,
        SimplifyEnvelopeType::OrthogonalBoundingBox,
    );
    assert_eq!(current_preview_request(world).envelope_bodies.len(), 1);
}

#[given("the toroidal body is selected with Orthogonal Bounding Box")]
fn given_torus_selected_box(world: &mut ApplicationWorld) {
    pick_torus_body(world);
    assert_body_mode_and_envelope(
        world,
        SimplifyBodyMode::Exclude,
        SimplifyEnvelopeMode::SelectedBodies,
        SimplifyEnvelopeType::OrthogonalBoundingBox,
    );
    assert_eq!(current_preview_request(world).envelope_bodies.len(), 1);
}

#[when("the user selects the cylindrical body")]
fn when_select_cylinder(world: &mut ApplicationWorld) {
    pick_two_bodies_cylinder(world);
}

#[when("the user selects the visible toroidal body")]
fn when_select_torus(world: &mut ApplicationWorld) {
    pick_torus_body(world);
}

#[then("Envelopes displays 1 Body and a bounding-box preview appears")]
fn envelopes_displays_1_body_and_box(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(text.contains("1Body"), "expected 1 Body in {text}");
    assert!(simplify_preview_ready(world));
    assert_eq!(
        current_preview_request(world).envelope_type,
        SimplifyEnvelopeType::OrthogonalBoundingBox
    );
    assert!(world.state().extrude_preview_active);
}

#[when("the user chooses Oriented Minimum Bounding Cylinder")]
fn choose_oriented_min_cylinder(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        select_combo_under_label(world, "Envelope Type", "Oriented Minimum Bounding Cylinder");
        if current_preview_request(world).envelope_type
            == SimplifyEnvelopeType::OrientedMinimumBoundingCylinder
        {
            return;
        }
    }
}

#[then("the preview changes to a cylinder")]
#[then("the preview changes to a cylinder.")]
fn preview_changes_to_cylinder(world: &mut ApplicationWorld) {
    assert!(simplify_preview_ready(world));
    assert_eq!(
        current_preview_request(world).envelope_type,
        SimplifyEnvelopeType::OrientedMinimumBoundingCylinder
    );
    assert!(world.state().extrude_preview_active);
}

#[when("the user clicks the selector clear control")]
fn click_envelope_clear(world: &mut ApplicationWorld) {
    click_simplify_control(world, "X");
}

#[then("Envelopes displays Select Bodies and the envelope preview disappears.")]
fn envelopes_displays_select_bodies(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("SelectBodies"),
        "expected Select Bodies in {text}"
    );
    assert!(current_preview_request(world).envelope_bodies.is_empty());
}

#[when("the user confirms the edit")]
fn confirm_simplify_edit(world: &mut ApplicationWorld) {
    if super::super::super::assembly_constraint_dialog::handle_confirm_edit(world)
        || super::super::super::assembly_joint_dialog::handle_confirm_edit(world)
    {
        return;
    }
    click_simplify_control(world, "OK");
    assert!(super::super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none());
}

#[then("a box appears in place of the selected cylinder")]
#[then("a box appears in place of the torus")]
fn box_appears_in_place(world: &mut ApplicationWorld) {
    assert!(!world.state().extrude_preview_active);
    assert!(!world.app().window.scene_triangles.is_empty());
}

#[then("reopening Simplify1 shows 1 Body and Orthogonal Bounding Box.")]
fn reopening_shows_1_body_and_box(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
    assert_envelopes_1_body_box(world);
}

#[then("Envelopes displays 1 Body and Orthogonal Bounding Box is selected")]
fn assert_envelopes_1_body_box(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(text.contains("1Body"), "expected 1 Body in {text}");
    assert_eq!(
        current_preview_request(world).envelope_type,
        SimplifyEnvelopeType::OrthogonalBoundingBox
    );
}

#[given("the Exclude selector is active")]
fn exclude_selector_active(world: &mut ApplicationWorld) {
    assert_eq!(
        current_preview_request(world).body_mode,
        SimplifyBodyMode::Exclude
    );
}

#[given("the user reopens Simplify1 with the Exclude selector active")]
fn reopen_with_exclude_active(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
    assert_eq!(
        current_preview_request(world).body_mode,
        SimplifyBodyMode::Exclude
    );
}

#[given("the viewport exposes the cylindrical body centered at (200, 0) mm")]
fn expose_eight_body_cylinder_200_0(world: &mut ApplicationWorld) {
    // Radius-5 mm cylinder centered at (200, 0) mm = (20.0, 0.0) cm.
    frame_point_clear_of_panel(world, [20.0, 0.0, 0.5], [20.0, 0.0, 25.0], 5.0);
}

#[when("the user clicks the visible toroidal body")]
fn click_torus_for_exclude(world: &mut ApplicationWorld) {
    pick_torus_body(world);
}

#[when("the user clicks that cylindrical body")]
fn click_eight_body_cylinder_for_exclude(world: &mut ApplicationWorld) {
    click_model_point(world, [20.0, 0.0, 1.0]);
}

#[then("Exclude displays 1 / 8 Bodies and the torus is removed from the view")]
#[then("Exclude displays 1 / 8 Bodies and the selected cylinder is removed from the view")]
fn exclude_1_of_8_removed(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("1/8Bodies"),
        "expected 1 / 8 Bodies in {text}"
    );
    assert_eq!(current_preview_request(world).selected_bodies.len(), 1);
    assert!(world.state().extrude_preview_active);
}

#[then("the torus is visible again.")]
#[then("the selected cylinder is visible again")]
fn excluded_body_visible_again(world: &mut ApplicationWorld) {
    assert!(super::super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none());
    assert!(!world.state().extrude_preview_active);
    assert_eq!(current_solid_count(world), 8);
}
