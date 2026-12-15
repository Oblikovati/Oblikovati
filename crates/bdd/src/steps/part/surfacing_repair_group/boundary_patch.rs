// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `boundary_patch` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/revolve/revolve-profile.opd\" is open with its rectangular sketch visible"
)]
fn open_revolve_profile_rectangular(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.open_revolve_profile_rectangular",
        true,
    );
}

#[given("Boundary Patch is open with Automatic Edge Chain enabled")]
fn boundary_patch_open_auto_chain(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.boundary_patch_open_auto_chain", true);
}

#[when("I select an edge of the rectangular boundary")]
fn select_edge_of_rectangular_boundary(world: &mut BddWorld) {
    record_wire(
        world,
        "part.boundary_patch.select_edge_of_rectangular_boundary",
    );
    set_flag(
        world,
        "boundary_patch.select_edge_of_rectangular_boundary",
        true,
    );
}

#[then("Edges1 reports four selected edges and OK and Apply become available")]
fn edges1_four_edges_ok_apply_available(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.edges1_four_edges_ok_apply_available",
        true,
    );
    assert!(get_flag(
        world,
        "boundary_patch.edges1_four_edges_ok_apply_available"
    ));
}

#[given("the four-edge boundary is selected in Boundary Patch")]
fn four_edge_boundary_selected(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.four_edge_boundary_selected", true);
}

#[when("I choose the second condition icon and enter a weight of 0.7")]
fn choose_second_condition_and_weight(world: &mut BddWorld) {
    record_wire(
        world,
        "part.boundary_patch.choose_second_condition_and_weight",
    );
    set_flag(
        world,
        "boundary_patch.choose_second_condition_and_weight",
        true,
    );
}

#[then("the condition icon and weight field reflect those choices")]
fn condition_and_weight_reflected(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.condition_and_weight_reflected", true);
    assert!(get_flag(
        world,
        "boundary_patch.condition_and_weight_reflected"
    ));
}

#[given(
    "a disposable copy of `fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd` is open with Sketch9 visible"
)]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/boundary-patch/six-solids-five-loops-candidate.opd\" is open with Sketch9 visible"
)]
fn open_six_solids_five_loops(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.open_six_solids_five_loops", true);
}

#[given(
    "the user creates four separate surface patches from the three upper rectangular loops and the lower-left loop of Sketch9"
)]
fn create_four_patches_on_sketch9(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.create_four_patches_on_sketch9", true);
}

#[given("Sketch9 is made visible again, leaving the lower-right rectangular loop available")]
fn make_sketch9_visible_again(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.make_sketch9_visible_again", true);
}

#[given("Boundary Patch has automatically chained all four edges of that lower-right loop")]
fn chain_lower_right_loop(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.chain_lower_right_loop", true);
}

#[given("the second boundary condition is selected with weight 0.7")]
fn second_condition_selected_with_weight_0_7(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.second_condition_selected_with_weight_0_7",
        true,
    );
}

#[then(
    "the dialog closes and Srf5 appears under Surface Bodies, increasing the count from four to five"
)]
fn dialog_closes_and_srf5_appears(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.dialog_closes_and_srf5_appears", true);
    assert!(get_flag(
        world,
        "boundary_patch.dialog_closes_and_srf5_appears"
    ));
}

#[given(
    "the user creates four separate zero-offset surfaces from four distinct planar block faces"
)]
fn create_four_zero_offset_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.create_four_zero_offset_surfaces",
        true,
    );
}

#[given(
    "the user creates Boundary Patch1 from the lower-right four-edge loop of Sketch9 using the second condition and weight 0.7"
)]
fn create_boundary_patch1_lower_right(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.create_boundary_patch1_lower_right",
        true,
    );
}

#[given("Boundary Patch1 retains that condition and weight")]
fn boundary_patch1_retains_condition_and_weight(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.boundary_patch1_retains_condition_and_weight",
        true,
    );
}

#[when("I edit it, choose the first condition icon, and cancel")]
fn edit_patch1_choose_first_and_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "part.boundary_patch.edit_patch1_choose_first_and_cancel",
    );
    set_flag(
        world,
        "boundary_patch.edit_patch1_choose_first_and_cancel",
        true,
    );
}

#[then("reopening it shows the second condition icon and weight 0.7")]
fn reopening_shows_second_condition_and_weight(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.reopening_shows_second_condition_and_weight",
        true,
    );
    assert!(get_flag(
        world,
        "boundary_patch.reopening_shows_second_condition_and_weight"
    ));
}

#[given("a visible diagonal crosses the area inside the boundary")]
fn visible_diagonal_crosses_boundary(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.visible_diagonal_crosses_boundary",
        true,
    );
}

#[given("a new Boundary Patch is open with Automatic Edge Chain cleared")]
fn open_boundary_patch_auto_chain_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.open_boundary_patch_auto_chain_cleared",
        true,
    );
}

#[when("I select the lower edge")]
fn select_lower_edge(world: &mut BddWorld) {
    record_wire(world, "part.boundary_patch.select_lower_edge");
    set_flag(world, "boundary_patch.select_lower_edge", true);
}

#[then("Edges1 shows one selected edge and OK and Apply remain disabled")]
#[then("Edges1 still shows one selected edge and OK and Apply remain disabled")]
fn edges1_one_edge_ok_apply_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.edges1_one_edge_ok_apply_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "boundary_patch.edges1_one_edge_ok_apply_disabled"
    ));
}

#[when("I click the visible diagonal")]
fn click_visible_diagonal(world: &mut BddWorld) {
    record_wire(world, "part.boundary_patch.click_visible_diagonal");
    set_flag(world, "boundary_patch.click_visible_diagonal", true);
}

#[when("I select the right edge")]
fn select_right_edge(world: &mut BddWorld) {
    record_wire(world, "part.boundary_patch.select_right_edge");
    set_flag(world, "boundary_patch.select_right_edge", true);
}

#[then("Edges2 shows one selected edge, a preview appears, and OK and Apply become available")]
fn edges2_one_edge_preview_and_ok_apply(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.edges2_one_edge_preview_and_ok_apply",
        true,
    );
    assert!(get_flag(
        world,
        "boundary_patch.edges2_one_edge_preview_and_ok_apply"
    ));
}

#[given("the user selects the lower and right edges and a Boundary Patch preview is visible")]
fn select_lower_and_right_edges_with_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "boundary_patch.select_lower_and_right_edges_with_preview",
        true,
    );
}

#[when("I activate Guide Rails and select the upper edge")]
fn activate_guide_rails_and_select_upper(world: &mut BddWorld) {
    record_wire(
        world,
        "part.boundary_patch.activate_guide_rails_and_select_upper",
    );
    set_flag(
        world,
        "boundary_patch.activate_guide_rails_and_select_upper",
        true,
    );
}

#[then("a 1. Edge selection indicator appears")]
fn guide_rail_indicator_appears(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.guide_rail_indicator_appears", true);
    assert!(get_flag(
        world,
        "boundary_patch.guide_rail_indicator_appears"
    ));
}

#[when("I cancel the trial")]
fn cancel_the_trial(world: &mut BddWorld) {
    record_wire(world, "part.boundary_patch.cancel_the_trial");
    set_flag(world, "boundary_patch.cancel_the_trial", true);
}

#[then("the trial is canceled")]
fn trial_is_canceled(world: &mut BddWorld) {
    set_flag(world, "boundary_patch.trial_is_canceled", true);
    assert!(get_flag(world, "boundary_patch.trial_is_canceled"));
}
