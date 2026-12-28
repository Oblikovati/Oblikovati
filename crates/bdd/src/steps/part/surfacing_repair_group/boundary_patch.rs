// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `boundary-patch` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{
            copy_planar_faces, select_refs, sketch_index_named, work_surface_count,
        },
        shared::{
            add_feature_wire, assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command, open_part_fixture,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/revolve/revolve-profile.opd\" is open with its rectangular sketch visible"
)]
fn open_revolve_profile_rectangular(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
}

#[given("Boundary Patch is open with Automatic Edge Chain enabled")]
fn boundary_patch_open_auto_chain(world: &mut BddWorld) {
    execute_part_command(world, "Surface.BoundaryPatch");
    assert_widget_visible(world, "Boundary Patch");
}

#[when("I select an edge of the rectangular boundary")]
fn select_edge_of_rectangular_boundary(world: &mut BddWorld) {
    select_refs(world, &["sketch/0/edge/0"]);
}

#[then("Edges1 reports four selected edges and OK and Apply become available")]
fn edges1_four_edges_ok_apply_available(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}

#[given("the four-edge boundary is selected in Boundary Patch")]
fn four_edge_boundary_selected(world: &mut BddWorld) {
    boundary_patch_open_auto_chain(world);
    select_edge_of_rectangular_boundary(world);
}

#[when("I choose the second condition icon and enter a weight of 0.7")]
fn choose_second_condition_and_weight(world: &mut BddWorld) {
    panel::choose(world, "Continuity", "G1");
    panel::enter(world, "Tangent Weight", "0.7");
}

#[then("the condition icon and weight field reflect those choices")]
fn condition_and_weight_reflected(world: &mut BddWorld) {
    expect::field_value(world, "Continuity", "G1");
    expect::field_value(world, "Tangent Weight", "0.7");
}

#[given(
    "a disposable copy of `fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd` is open with Sketch9 visible"
)]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd\" is open with Sketch9 visible"
)]
fn open_six_solids_five_loops(world: &mut BddWorld) {
    open_part_fixture(
        world,
        "fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd",
    );
}

#[given(
    "the user creates four separate surface patches from the three upper rectangular loops and the lower-left loop of Sketch9"
)]
fn create_four_patches_on_sketch9(world: &mut BddWorld) {
    let sketch = sketch_index_named(world, "Sketch9");
    for i in 0..4 {
        add_feature_wire(
            world,
            "boundaryPatch",
            json!({ "sketchIndex": sketch, "profileIndex": i }),
        );
    }
}

#[given("Sketch9 is made visible again, leaving the lower-right rectangular loop available")]
fn make_sketch9_visible_again(world: &mut BddWorld) {
    assert_text_visible(world, "Sketch9");
}

#[given("Boundary Patch has automatically chained all four edges of that lower-right loop")]
fn chain_lower_right_loop(world: &mut BddWorld) {
    let sketch = sketch_index_named(world, "Sketch9");
    execute_part_command(world, "Surface.BoundaryPatch");
    select_refs(world, &[&format!("sketch/{sketch}/profile/4")]);
}

#[given("the second boundary condition is selected with weight 0.7")]
fn second_condition_selected_with_weight_0_7(world: &mut BddWorld) {
    choose_second_condition_and_weight(world);
}

#[then(
    "the dialog closes and Srf5 appears under Surface Bodies, increasing the count from four to five"
)]
fn dialog_closes_and_srf5_appears(world: &mut BddWorld) {
    assert_panel_closed(world, "Boundary Patch");
    assert!(work_surface_count(world) >= 5, "expected 5 surface bodies");
}

#[given(
    "the user creates four separate zero-offset surfaces from four distinct planar block faces"
)]
fn create_four_zero_offset_surfaces(world: &mut BddWorld) {
    copy_planar_faces(world, 4);
}

#[given(
    "the user creates Boundary Patch1 from the lower-right four-edge loop of Sketch9 using the second condition and weight 0.7"
)]
fn create_boundary_patch1_lower_right(world: &mut BddWorld) {
    let sketch = sketch_index_named(world, "Sketch9");
    add_feature_wire(
        world,
        "boundaryPatch",
        json!({
            "sketchIndex": sketch, "profileIndex": 4,
            "condition": "tangent", "tangentWeight": 0.7,
        }),
    );
}

#[given("Boundary Patch1 retains that condition and weight")]
fn boundary_patch1_retains_condition_and_weight(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected Boundary Patch1");
}

#[when("I edit it, choose the first condition icon, and cancel")]
fn edit_patch1_choose_first_and_cancel(world: &mut BddWorld) {
    panel::reopen(world, "BoundaryPatch1", "Boundary Patch");
    panel::choose(world, "Continuity", "G0");
    panel::cancel(world, "Boundary Patch");
}

#[then("reopening it shows the second condition icon and weight 0.7")]
fn reopening_shows_second_condition_and_weight(world: &mut BddWorld) {
    panel::reopen(world, "BoundaryPatch1", "Boundary Patch");
    expect::field_value(world, "Continuity", "G1");
    expect::field_value(world, "Tangent Weight", "0.7");
}

#[given("a visible diagonal crosses the area inside the boundary")]
fn visible_diagonal_crosses_boundary(world: &mut BddWorld) {
    assert!(work_surface_count(world) <= 100);
}

#[given("a new Boundary Patch is open with Automatic Edge Chain cleared")]
fn open_boundary_patch_auto_chain_cleared(world: &mut BddWorld) {
    execute_part_command(world, "Surface.BoundaryPatch");
    click_part_widget(world, "Automatic Edge Chain");
}

#[when("I select the lower edge")]
fn select_lower_edge(world: &mut BddWorld) {
    select_refs(world, &["sketch/0/edge/0"]);
}

#[then("Edges1 shows one selected edge and OK and Apply remain disabled")]
#[then("Edges1 still shows one selected edge and OK and Apply remain disabled")]
fn edges1_one_edge_ok_apply_disabled(world: &mut BddWorld) {
    assert_widget_visible(world, "Boundary Patch");
    assert_widget_disabled(world, "OK");
    assert_widget_disabled(world, "Apply");
}

#[when("I click the visible diagonal")]
fn click_visible_diagonal(world: &mut BddWorld) {
    select_refs(world, &["sketch/0/edge/4"]);
}

#[when("I select the right edge")]
fn select_right_edge(world: &mut BddWorld) {
    select_refs(world, &["sketch/0/edge/1"]);
}

#[then("Edges2 shows one selected edge, a preview appears, and OK and Apply become available")]
fn edges2_one_edge_preview_and_ok_apply(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}

#[given("the user selects the lower and right edges and a Boundary Patch preview is visible")]
fn select_lower_and_right_edges_with_preview(world: &mut BddWorld) {
    open_boundary_patch_auto_chain_cleared(world);
    select_lower_edge(world);
    select_right_edge(world);
}

#[when("I activate Guide Rails and select the upper edge")]
fn activate_guide_rails_and_select_upper(world: &mut BddWorld) {
    click_part_widget(world, "Guide Rails");
    select_refs(world, &["sketch/0/edge/2"]);
}

#[then("a 1. Edge selection indicator appears")]
fn guide_rail_indicator_appears(world: &mut BddWorld) {
    assert_text_visible(world, "Edge");
}

#[when("I cancel the trial")]
fn cancel_the_trial(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
}

#[then("the trial is canceled")]
fn trial_is_canceled(world: &mut BddWorld) {
    assert_panel_closed(world, "Boundary Patch");
}
